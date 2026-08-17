use parking_lot::Mutex;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use crate::domain::{sanitize, AppError, AppResult};

const SERVICE: &str = "com.musicwallpaper.app";
const ACCOUNT: &str = "netease-session";

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq)]
pub struct SessionCookies {
    cookies: BTreeMap<String, String>,
}

impl SessionCookies {
    pub fn is_empty(&self) -> bool {
        self.cookies.is_empty()
    }

    pub fn insert(&mut self, name: String, value: String) {
        if is_cookie_attribute(&name) {
            return;
        }
        self.cookies.insert(name, value);
    }

    pub fn header_value(&self) -> String {
        self.cookies
            .iter()
            .map(|(k, v)| format!("{k}={v}"))
            .collect::<Vec<_>>()
            .join("; ")
    }

    pub fn merge_set_cookie(&mut self, header: &str) {
        for part in header.split(',') {
            if let Some((name, rest)) = part.trim().split_once('=') {
                let value = rest.split(';').next().unwrap_or("").trim().to_string();
                self.insert(name.trim().to_string(), value);
            }
        }
    }

    pub fn merge_cookie_string(&mut self, raw: &str) {
        for part in raw.split(';') {
            let part = part.trim();
            if part.is_empty() {
                continue;
            }
            if let Some((name, value)) = part.split_once('=') {
                self.insert(name.trim().to_string(), value.trim().to_string());
            }
        }
    }

    pub fn csrf(&self) -> Option<&str> {
        self.cookies.get("__csrf").map(String::as_str)
    }
}

fn is_cookie_attribute(name: &str) -> bool {
    matches!(
        name.to_ascii_lowercase().as_str(),
        "max-age" | "path" | "domain" | "expires" | "secure" | "httponly" | "samesite"
    )
}

pub enum CredentialStore {
    Memory(Mutex<Option<Vec<u8>>>),
    Keyring,
    DpapiFile(PathBuf),
}

impl CredentialStore {
    pub fn memory() -> Self {
        Self::Memory(Mutex::new(None))
    }

    pub fn open(data_dir: &Path) -> Self {
        match keyring::Entry::new(SERVICE, ACCOUNT) {
            Ok(_) => return Self::Keyring,
            Err(err) => {
                tracing::info!(error = %sanitize(&err.to_string()), "keyring unavailable, using fallback");
            }
        }
        #[cfg(windows)]
        {
            let path = data_dir.join("session.bin");
            return Self::DpapiFile(path);
        }
        #[cfg(not(windows))]
        {
            let _ = data_dir;
            Self::memory()
        }
    }

    pub fn save(&self, cookies: &SessionCookies) -> AppResult<()> {
        let bytes = serde_json::to_vec(cookies)?;
        match self {
            Self::Memory(slot) => {
                *slot.lock() = Some(bytes);
                Ok(())
            }
            Self::Keyring => {
                let entry = keyring::Entry::new(SERVICE, ACCOUNT)
                    .map_err(|_| AppError::internal("无法打开系统凭据存储"))?;
                let encoded =
                    String::from_utf8(bytes).map_err(|_| AppError::internal("会话编码失败"))?;
                entry
                    .set_password(&encoded)
                    .map_err(|_| AppError::internal("写入系统凭据失败"))
            }
            Self::DpapiFile(path) => {
                if let Some(parent) = path.parent() {
                    std::fs::create_dir_all(parent)?;
                }
                let protected = protect_bytes(&bytes)?;
                atomic_write(path, &protected)
            }
        }
    }

    pub fn load(&self) -> AppResult<Option<SessionCookies>> {
        let bytes = match self {
            Self::Memory(slot) => slot.lock().clone(),
            Self::Keyring => {
                let entry = keyring::Entry::new(SERVICE, ACCOUNT)
                    .map_err(|_| AppError::internal("无法打开系统凭据存储"))?;
                match entry.get_password() {
                    Ok(text) => Some(text.into_bytes()),
                    Err(_) => None,
                }
            }
            Self::DpapiFile(path) => {
                if !path.exists() {
                    None
                } else {
                    let protected = std::fs::read(path)?;
                    Some(unprotect_bytes(&protected)?)
                }
            }
        };
        match bytes {
            Some(raw) => Ok(Some(serde_json::from_slice(&raw)?)),
            None => Ok(None),
        }
    }

    pub fn clear(&self) -> AppResult<()> {
        match self {
            Self::Memory(slot) => {
                *slot.lock() = None;
            }
            Self::Keyring => {
                if let Ok(entry) = keyring::Entry::new(SERVICE, ACCOUNT) {
                    let _ = entry.delete_credential();
                }
            }
            Self::DpapiFile(path) => {
                if path.exists() {
                    std::fs::remove_file(path)?;
                }
            }
        }
        Ok(())
    }
}

fn atomic_write(path: &Path, bytes: &[u8]) -> AppResult<()> {
    let tmp = path.with_extension("tmp");
    std::fs::write(&tmp, bytes)?;
    std::fs::rename(tmp, path)?;
    Ok(())
}

#[cfg(windows)]
fn protect_bytes(plain: &[u8]) -> AppResult<Vec<u8>> {
    dpapi::protect(plain)
}

#[cfg(windows)]
fn unprotect_bytes(cipher: &[u8]) -> AppResult<Vec<u8>> {
    dpapi::unprotect(cipher)
}

#[cfg(not(windows))]
fn protect_bytes(plain: &[u8]) -> AppResult<Vec<u8>> {
    Ok(plain.to_vec())
}

#[cfg(not(windows))]
fn unprotect_bytes(cipher: &[u8]) -> AppResult<Vec<u8>> {
    Ok(cipher.to_vec())
}

#[cfg(windows)]
mod dpapi {
    use windows::Win32::Foundation::{LocalFree, HLOCAL};
    use windows::Win32::Security::Cryptography::{
        CryptProtectData, CryptUnprotectData, CRYPT_INTEGER_BLOB,
    };

    use crate::domain::{AppError, AppResult};

    pub fn protect(plain: &[u8]) -> AppResult<Vec<u8>> {
        crypt_blob(plain, true)
    }

    pub fn unprotect(cipher: &[u8]) -> AppResult<Vec<u8>> {
        crypt_blob(cipher, false)
    }

    fn crypt_blob(input: &[u8], protect: bool) -> AppResult<Vec<u8>> {
        let mut in_blob = CRYPT_INTEGER_BLOB {
            cbData: input.len() as u32,
            pbData: input.as_ptr() as *mut u8,
        };
        let mut out_blob = CRYPT_INTEGER_BLOB::default();
        unsafe {
            let ok = if protect {
                CryptProtectData(
                    &in_blob,
                    windows::core::PCWSTR::null(),
                    None,
                    None,
                    None,
                    0x1,
                    &mut out_blob,
                )
            } else {
                CryptUnprotectData(&mut in_blob, None, None, None, None, 0x1, &mut out_blob)
            };
            if ok.is_err() {
                return Err(AppError::internal("Windows 数据保护失败"));
            }
            let slice = std::slice::from_raw_parts(out_blob.pbData, out_blob.cbData as usize);
            let vec = slice.to_vec();
            let _ = LocalFree(Some(HLOCAL(out_blob.pbData as *mut core::ffi::c_void)));
            Ok(vec)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn memory_store_roundtrip_and_clear() {
        let store = CredentialStore::memory();
        let mut cookies = SessionCookies::default();
        cookies.insert("MUSIC_U".into(), "secret".into());
        store.save(&cookies).unwrap();
        let loaded = store.load().unwrap().unwrap();
        assert_eq!(loaded.cookies.get("MUSIC_U").unwrap(), "secret");
        store.clear().unwrap();
        assert!(store.load().unwrap().is_none());
    }

    #[test]
    fn cookie_parser_skips_attributes() {
        let mut cookies = SessionCookies::default();
        cookies.merge_cookie_string("MUSIC_U=abc; Path=/; HTTPOnly; __csrf=token");
        assert_eq!(cookies.cookies.get("MUSIC_U").unwrap(), "abc");
        assert_eq!(cookies.csrf(), Some("token"));
        assert!(!cookies
            .header_value()
            .to_ascii_lowercase()
            .contains("httponly"));
    }
}
