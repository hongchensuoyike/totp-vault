//! Desktop keystore: the platform credential store through `keyring`'s native backend
//! (Secret Service on Linux, Keychain on macOS, Credential Manager on Windows).

use super::*;

impl OsKeyStore {
    fn entry(vault_id: &str) -> Result<keyring::Entry, String> {
        keyring::Entry::new(SERVICE, vault_id).map_err(|e| format!("keystore: {e}"))
    }
}

impl KeyStore for OsKeyStore {
    fn load(&self, vault_id: &str) -> Result<Option<Zeroizing<[u8; 32]>>, String> {
        match Self::entry(vault_id)?.get_password() {
            Ok(value) => decode(&value).map(Some),
            Err(keyring::Error::NoEntry) => Ok(None),
            Err(e) => Err(format!("keystore read: {e}")),
        }
    }

    fn save(&self, vault_id: &str, key: &[u8; 32]) -> Result<(), String> {
        Self::entry(vault_id)?
            .set_password(&encode(key))
            .map_err(|e| format!("keystore write: {e}"))
    }

    fn delete(&self, vault_id: &str) -> Result<(), String> {
        match Self::entry(vault_id)?.delete_credential() {
            Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
            Err(e) => Err(format!("keystore delete: {e}")),
        }
    }
}
