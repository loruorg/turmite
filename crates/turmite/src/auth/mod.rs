//! Dashboard authentication: passwords, TOTP, rate limits.

pub mod jwt;
pub mod limits;
pub mod totp;

use std::sync::{Arc, LazyLock};

use argon2::{Algorithm, Argon2, Params, PasswordHash, PasswordHasher, PasswordVerifier, Version};
use tokio::sync::Semaphore;

use crate::{
    app::App,
    config::Config,
    crypto::Sealer,
    db::UserRow,
    error::{Error, Result},
};

/// At most four hashes at once, so a login flood cannot exhaust memory.
static HASH_SLOTS: LazyLock<Arc<Semaphore>> = LazyLock::new(|| Arc::new(Semaphore::new(4)));

fn argon2() -> Argon2<'static> {
    // 64 MiB, 3 passes, 1 lane.
    Argon2::new(Algorithm::Argon2id, Version::V0x13, Params::new(64 * 1024, 3, 1, None).expect("valid params"))
}

pub const MIN_PASSWORD_LEN: usize = 12;

pub fn check_password_policy(password: &str) -> Result<()> {
    if password.chars().count() < MIN_PASSWORD_LEN {
        return Err(Error::BadRequest(format!("Use a password of at least {MIN_PASSWORD_LEN} characters.")));
    }
    if password.len() > 1024 {
        return Err(Error::BadRequest("Password is too long.".into()));
    }
    Ok(())
}

pub async fn hash_password(password: &str) -> Result<String> {
    let _slot = HASH_SLOTS.clone().acquire_owned().await.map_err(|e| Error::Internal(e.to_string()))?;
    let password = password.to_owned();
    tokio::task::spawn_blocking(move || {
        argon2().hash_password(password.as_bytes()).map(|h| h.to_string()).map_err(|e| Error::Internal(format!("hash password: {e}")))
    })
    .await
    .map_err(|e| Error::Internal(e.to_string()))?
}

pub async fn verify_password(password: &str, hash: &str) -> bool {
    let Ok(_slot) = HASH_SLOTS.clone().acquire_owned().await else {
        return false;
    };
    let password = password.to_owned();
    let hash = hash.to_owned();
    tokio::task::spawn_blocking(move || {
        PasswordHash::new(&hash).is_ok_and(|parsed| argon2().verify_password(password.as_bytes(), &parsed).is_ok())
    })
    .await
    .unwrap_or(false)
}

/// The code that opens the setup page while no user exists: `TURMITE_SETUP_CODE`, else a code from
/// `TURMITE_SECRET`. The server and `turmite setup-link` agree on it and nothing is stored.
pub fn setup_code(config: &Config) -> String {
    match &config.setup_code {
        Some(code) => code.clone(),
        None => Sealer::new(&config.secret).mac("setup-code", b"")[..32].to_string(),
    }
}

/// The page that creates the root account, with its code.
pub fn setup_link(config: &Config, site_url: &str) -> String {
    let code: String = url::form_urlencoded::byte_serialize(setup_code(config).as_bytes()).collect();
    format!("{site_url}/dashboard/setup?code={code}")
}

/// How to create the first account, for the log. It shows only a code that the operator did not choose.
pub fn setup_steps(config: &Config, site_url: Option<&str>) -> String {
    let page = site_url.map_or("the dashboard".to_string(), |u| format!("{u}/dashboard/setup"));
    match (&config.setup_code, site_url) {
        (Some(_), _) => format!("open {page} and enter the value of TURMITE_SETUP_CODE"),
        (None, Some(url)) => format!("open {}", setup_link(config, url)),
        (None, None) => format!("open {page} and enter the setup code {}", setup_code(config)),
    }
}

/// Check a two-factor code of a user who has two-factor on. A code works once. Five wrong codes lock
/// the check for 15 minutes.
pub async fn check_totp(app: &App, user: &UserRow, code: &str) -> Result<()> {
    if !totp::is_code(code) {
        return Err(Error::BadRequest("Enter the 6-digit code from your authenticator app.".into()));
    }
    let Some(sealed) = &user.totp_secret else {
        return Err(Error::Internal("two-factor secret missing".into()));
    };
    let secret = app.sealer.open("totp", sealed)?;
    let key = format!("totp:{}", user.user_id);
    // Counted before the check: parallel requests cannot all pass an old count.
    if !app.limits.totp.hit(&key) {
        return Err(Error::Locked("Too many wrong codes. Wait 15 minutes, then try again.".into()));
    }
    let now = chrono::Utc::now().timestamp().max(0) as u64;
    match totp::verify(&secret, code, now, user.totp_last_step.max(0) as u64) {
        Some(step) if app.store.consume_totp_step(user.user_id, step as i64).await? => {
            app.limits.totp.reset(&key);
            Ok(())
        }
        _ => Err(Error::BadRequest("The two-factor code is wrong or was already used.".into())),
    }
}

/// A hash to verify against when the email is unknown, so timing does not reveal accounts.
pub static DUMMY_HASH: LazyLock<String> =
    LazyLock::new(|| argon2().hash_password(b"turmite-dummy-password").map(|h| h.to_string()).unwrap_or_default());

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn password_round_trip() {
        let h = hash_password("a long enough password").await.unwrap();
        assert!(verify_password("a long enough password", &h).await);
        assert!(!verify_password("wrong password here", &h).await);
        assert!(check_password_policy("short").is_err());
    }
}
