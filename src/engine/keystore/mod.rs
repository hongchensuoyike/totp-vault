//! Platform keystore for the vault data key.
//!
//! The data key is generated randomly when the vault is created and never appears
//! in the vault file or in any app-owned plaintext file. This module only hands it to
//! the OS credential store: Secret Service on Linux, Keychain on Apple platforms,
//! Windows Credential Manager on Windows, Android Keystore on Android.
//! The UI gate (see `gate.rs`) decides when the key may be read.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use base64::Engine;
use zeroize::Zeroizing;

/// One vault's data key, addressed by `vault_id`.
pub trait KeyStore: Send + Sync {
    fn load(&self, vault_id: &str) -> Result<Option<Zeroizing<[u8; 32]>>, String>;
    fn save(&self, vault_id: &str, key: &[u8; 32]) -> Result<(), String>;
    /// Remove the data key for this vault. Used by Settings' "clear local data";
    /// a missing entry is already clear and is not an error.
    fn delete(&self, vault_id: &str) -> Result<(), String>;
}

const SERVICE: &str = "totp-vault/data-key";

/// The real, OS-backed store. No file of ours holds this key in the clear.
#[derive(Default)]
pub struct OsKeyStore;

/// The key lives in the platform store as base64; both backends agree on that format so a
/// vault created on one platform keeps the same encoding when read on another.
fn encode(key: &[u8; 32]) -> String {
    base64::engine::general_purpose::STANDARD.encode(key)
}

fn decode(value: &str) -> Result<Zeroizing<[u8; 32]>, String> {
    let raw = base64::engine::general_purpose::STANDARD
        .decode(value.as_bytes())
        .map_err(|_| "keystore: damaged key".to_string())?;
    if raw.len() != 32 {
        return Err("keystore: damaged key length".to_string());
    }
    let mut key = Zeroizing::new([0u8; 32]);
    key.copy_from_slice(&raw);
    Ok(key)
}

#[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos"))]
mod desktop;
#[cfg(any(target_os = "android", target_os = "ios"))]
mod direct;

/// In-memory store used by headless tests and scenes. It must never be installed in
/// a running app: it has none of the OS protections this module exists for.
#[derive(Clone, Default)]
pub struct MemoryKeyStore {
    keys: Arc<Mutex<HashMap<String, Zeroizing<[u8; 32]>>>>,
}

impl KeyStore for MemoryKeyStore {
    fn load(&self, vault_id: &str) -> Result<Option<Zeroizing<[u8; 32]>>, String> {
        Ok(self
            .keys
            .lock()
            .map_err(|e| e.to_string())?
            .get(vault_id)
            .map(|k| Zeroizing::new(**k)))
    }

    fn save(&self, vault_id: &str, key: &[u8; 32]) -> Result<(), String> {
        self.keys
            .lock()
            .map_err(|e| e.to_string())?
            .insert(vault_id.to_string(), Zeroizing::new(*key));
        Ok(())
    }

    fn delete(&self, vault_id: &str) -> Result<(), String> {
        self.keys
            .lock()
            .map_err(|e| e.to_string())?
            .remove(vault_id);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn memory_store_is_scoped_to_vault_id() {
        let store = MemoryKeyStore::default();
        let a = [7u8; 32];
        let b = [9u8; 32];
        store.save("a", &a).unwrap();
        store.save("b", &b).unwrap();
        assert_eq!(&store.load("a").unwrap().unwrap()[..], &a[..]);
        assert_eq!(&store.load("b").unwrap().unwrap()[..], &b[..]);
        assert!(store.load("c").unwrap().is_none());
    }
}
