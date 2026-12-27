//! The worker makes its hot-wallet identity on the first start and gives the public part to the API process.

mod common;

use turmite::{App, Config, Options, chains::DriverRegistry, config::Role, rates::FixedRateProvider};

const PASSPHRASE: &str = "correct horse battery";

fn config(db: &str, file: &std::path::Path) -> Config {
    let mut c = Config::for_tests(db, "http://localhost:8080");
    c.hot_identity_file = Some(file.to_str().unwrap().into());
    c.hot_passphrase = Some(PASSPHRASE.into());
    c
}

async fn start(config: Config, role: Role) -> turmite::Result<App> {
    let opts = Options {
        role: Some(role),
        drivers: Some(DriverRegistry::all_mock()),
        rates: Some(std::sync::Arc::new(FixedRateProvider::demo())),
        ..Default::default()
    };
    App::start(config, opts).await
}

async fn error_of(config: Config) -> String {
    match start(config, Role::Worker).await {
        Ok(_) => panic!("the worker started"),
        Err(e) => e.to_string(),
    }
}

fn scratch() -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("turmite-identity-{}", uuid::Uuid::new_v4().simple()));
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

#[tokio::test]
async fn first_start_makes_an_identity_that_the_api_can_encrypt_to() {
    let db = common::fresh_database("identity").await;
    let dir = scratch();
    let file = dir.join("hot-identity.age");

    // The API process starts first and has no recipient yet.
    let api = start(Config::for_tests(&db, "http://localhost:8080"), Role::Api).await.unwrap();
    assert_eq!(api.hot_recipient().await.unwrap(), None);

    let worker = start(config(&db, &file), Role::Worker).await.unwrap();
    let recipient = worker.hot_recipient().await.unwrap().unwrap();
    assert_eq!(api.hot_recipient().await.unwrap().as_deref(), Some(recipient.as_str()));
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        assert_eq!(std::fs::metadata(&file).unwrap().permissions().mode() & 0o777, 0o600);
    }

    // A key that the API stores opens in the worker.
    let secret = turmite::hot::generate_secret("evm").unwrap();
    let address = turmite::hot::derive_address("evm", &secret, true).unwrap();
    let id = turmite::hot::store(&api, "evm", "main", &address, &secret, None).await.unwrap();
    assert_eq!(*turmite::hot::key_by_id(&worker, id).await.unwrap().secret, *secret);

    // The next start uses the same identity.
    let again = start(config(&db, &file), Role::Worker).await.unwrap();
    assert_eq!(again.hot_recipient().await.unwrap().unwrap(), recipient);
    std::fs::remove_dir_all(dir).unwrap();
}

#[tokio::test]
async fn a_lost_or_wrong_identity_stops_the_worker() {
    let db = common::fresh_database("identity").await;
    let dir = scratch();
    let file = dir.join("hot-identity.age");
    start(config(&db, &file), Role::Worker).await.unwrap();

    std::fs::remove_file(&file).unwrap();
    assert!(error_of(config(&db, &file)).await.contains("Restore the file from your backup"));
    assert!(!file.exists(), "a new identity must not replace a lost one");

    let (_, other) = turmite::crypto::new_hot_identity(PASSPHRASE).unwrap();
    std::fs::write(&file, other).unwrap();
    assert!(error_of(config(&db, &file)).await.contains("is not the identity of this database"));
    std::fs::remove_dir_all(dir).unwrap();
}

#[tokio::test]
async fn a_short_passphrase_makes_no_identity() {
    let db = common::fresh_database("identity").await;
    let dir = scratch();
    let file = dir.join("hot-identity.age");
    let mut c = config(&db, &file);
    c.hot_passphrase = Some("short".into());
    assert!(error_of(c).await.contains("at least 12 characters"));
    assert!(!file.exists());
    std::fs::remove_dir_all(dir).unwrap();
}

#[tokio::test]
async fn a_recipient_written_to_the_database_alone_is_refused() {
    let db = common::fresh_database("identity").await;
    let api = start(Config::for_tests(&db, "http://localhost:8080"), Role::Api).await.unwrap();
    let (theirs, _) = turmite::crypto::new_hot_identity(PASSPHRASE).unwrap();
    api.store.set_setting("hot_recipient", &hex::encode(theirs)).await.unwrap();
    assert!(api.hot_recipient().await.is_err());
}
