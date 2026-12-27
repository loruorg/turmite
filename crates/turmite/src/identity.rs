//! The hot-wallet identity of the worker: an age key in a file, encrypted with the passphrase. The API process
//! needs only its public part (the recipient), which the worker publishes in the database.

use std::{io::Write, path::Path};

use crate::{
    crypto::{self, HotIdentity, Sealer},
    db::PgStore,
    error::{Error, Result},
};

/// Shortest hot-wallet passphrase, in characters.
pub const MIN_PASSPHRASE: usize = 12;

/// Setting with the recipient of the worker's identity. Sealed, so that a write to the database alone cannot
/// put another recipient in its place.
const HOT_RECIPIENT: &str = "hot_recipient";

pub async fn published_recipient(store: &PgStore, sealer: &Sealer) -> Result<Option<String>> {
    let Some(sealed) = store.setting::<String>(HOT_RECIPIENT).await? else { return Ok(None) };
    let sealed = hex::decode(sealed).map_err(|e| Error::Internal(format!("hot_recipient: {e}")))?;
    Ok(Some(sealer.open_str(HOT_RECIPIENT, &sealed)?.to_string()))
}

/// Unlock the worker's identity. On the first start of an install the file does not exist: make it. The recipient
/// goes to the database, where the API process reads it.
pub async fn open(store: &PgStore, sealer: &Sealer, path: &str, passphrase: &str) -> Result<HotIdentity> {
    let published = published_recipient(store, sealer).await?;
    if !Path::new(path).exists() {
        if published.is_some() || store.has_hot_keys().await? {
            return Err(Error::BadRequest(format!(
                "{path} is missing, and the database has keys that only this identity can read. Restore the file from your backup."
            )));
        }
        check_passphrase(passphrase)?;
        let (_, file) = crypto::new_hot_identity(passphrase)?;
        if write_new(Path::new(path), &file)? {
            tracing::info!("made a new hot-wallet identity in {path}. Back up this file and the passphrase.");
        }
    }
    let identity = HotIdentity::load(path, passphrase)?;
    let recipient = identity.recipient();
    match published {
        Some(p) if p != recipient => {
            Err(Error::BadRequest(format!("{path} is not the identity of this database. Restore the right file.")))
        }
        Some(_) => Ok(identity),
        None => {
            store.init_setting(HOT_RECIPIENT, &hex::encode(sealer.seal_str(HOT_RECIPIENT, &recipient))).await?;
            Ok(identity)
        }
    }
}

pub fn check_passphrase(passphrase: &str) -> Result<()> {
    if passphrase.chars().count() < MIN_PASSPHRASE {
        return Err(Error::BadRequest(format!("use a hot-wallet passphrase of at least {MIN_PASSPHRASE} characters")));
    }
    Ok(())
}

/// Write a private file that must not exist yet. False when another worker made it first.
fn write_new(path: &Path, data: &[u8]) -> Result<bool> {
    let mut opts = std::fs::OpenOptions::new();
    opts.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        opts.mode(0o600);
    }
    match opts.open(path) {
        Ok(mut f) => {
            f.write_all(data).and_then(|()| f.sync_all()).map_err(|e| Error::Internal(format!("{}: {e}", path.display())))?;
            Ok(true)
        }
        Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => Ok(false),
        Err(e) => Err(Error::Internal(format!("{}: {e}", path.display()))),
    }
}
