//! Android and iOS keystore: talk to the platform store directly because `keyring`'s v1
//! facade has no backend for either platform.
//!
//! Android's `android-native-keyring-store` keeps the AES key in Android Keystore and only
//! ciphertext in SharedPreferences; `ndk-context` is initialized in `android_jni` from the
//! VM ART hands `JNI_OnLoad`. iOS uses the data-protection Keychain through
//! `apple-native-keyring-store::protected`.

use super::*;
use std::sync::OnceLock;

static STORE: OnceLock<Result<Arc<keyring_core::CredentialStore>, String>> = OnceLock::new();

/// The process-wide platform store. Built on first use: on Android the Activity exists by
/// then, so `ActivityThread.currentApplication()` returns the app's `Application`.
pub(super) fn entry(service: &str, account: &str) -> Result<keyring_core::Entry, String> {
    match STORE.get_or_init(|| {
        #[cfg(target_os = "android")]
        let store: Arc<keyring_core::CredentialStore> = {
            crate::android_jni::ensure_ndk_context()?;
            android_native_keyring_store::Store::new().map_err(|e| format!("keystore: {e}"))?
        };
        #[cfg(target_os = "ios")]
        let store: Arc<keyring_core::CredentialStore> =
            apple_native_keyring_store::protected::Store::new()
                .map_err(|e| format!("keystore: {e}"))?;

        keyring_core::set_default_store(store.clone());
        Ok(store)
    }) {
        Ok(_) => keyring_core::Entry::new(service, account).map_err(|e| format!("keystore: {e}")),
        Err(e) => Err(e.clone()),
    }
}

impl KeyStore for OsKeyStore {
    fn load(&self, vault_id: &str) -> Result<Option<Zeroizing<[u8; 32]>>, String> {
        match direct::entry(SERVICE, vault_id)?.get_password() {
            Ok(value) => decode(&value).map(Some),
            Err(keyring_core::Error::NoEntry) => Ok(None),
            Err(e) => Err(format!("keystore read: {e}")),
        }
    }

    fn save(&self, vault_id: &str, key: &[u8; 32]) -> Result<(), String> {
        direct::entry(SERVICE, vault_id)?
            .set_password(&encode(key))
            .map_err(|e| format!("keystore write: {e}"))
    }

    fn delete(&self, vault_id: &str) -> Result<(), String> {
        match direct::entry(SERVICE, vault_id)?.delete_credential() {
            Ok(()) | Err(keyring_core::Error::NoEntry) => Ok(()),
            Err(e) => Err(format!("keystore delete: {e}")),
        }
    }
}
