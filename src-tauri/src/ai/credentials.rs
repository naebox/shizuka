use std::collections::BTreeMap;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};

use crate::config::{AiProvider, AppConfig};
use crate::i18n::tr;

/// Secret key slots managed outside `settings.json` and excluded from diagnostics.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SecretSlot {
    Gemini,
    #[serde(rename = "openai")]
    OpenAi,
    Claude,
    Custom,
    Stt,
}

impl SecretSlot {
    pub const fn as_key_str(self) -> &'static str {
        match self {
            Self::Gemini => "gemini_api_key",
            Self::OpenAi => "openai_api_key",
            Self::Claude => "claude_api_key",
            Self::Custom => "custom_api_key",
            Self::Stt => "stt_api_key",
        }
    }

    pub const fn for_provider(provider: AiProvider) -> Self {
        match provider {
            AiProvider::Gemini => Self::Gemini,
            AiProvider::OpenAi => Self::OpenAi,
            AiProvider::Claude => Self::Claude,
            AiProvider::CustomOpenAi => Self::Custom,
        }
    }

    #[cfg(target_os = "windows")]
    fn win32_target_name(self) -> String {
        format!("Shizuka/ai/{}", self.as_key_str())
    }
}

/// Safe boolean summary returned to the WebView UI so plaintext API keys never cross IPC.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct AiKeyStatus {
    pub gemini: bool,
    pub openai: bool,
    pub claude: bool,
    pub custom: bool,
    pub stt: bool,
}

impl AiKeyStatus {
    pub fn has_key_for_provider(self, provider: AiProvider) -> bool {
        match provider {
            AiProvider::Gemini => self.gemini,
            AiProvider::OpenAi => self.openai,
            AiProvider::Claude => self.claude,
            AiProvider::CustomOpenAi => self.custom,
        }
    }
}

fn secrets_file_path() -> PathBuf {
    AppConfig::config_dir().join("ai_secrets.json")
}

fn read_local_vault_map(path: &Path) -> BTreeMap<String, String> {
    let Ok(raw) = fs::read_to_string(path) else {
        return BTreeMap::new();
    };
    serde_json::from_str::<BTreeMap<String, String>>(&raw).unwrap_or_default()
}

fn write_local_vault_map(path: &Path, map: &BTreeMap<String, String>) -> Result<()> {
    if map.is_empty() {
        let _ = fs::remove_file(path);
        return Ok(());
    }
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).with_context(|| {
            tr(
                "秘密設定フォルダの作成に失敗しました",
                "Failed to create credential directory",
            )
        })?;
    }
    let tmp_path = path.with_extension("json.tmp");
    let serialized = serde_json::to_vec_pretty(map)?;

    #[cfg(unix)]
    {
        use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
        let mut f = fs::OpenOptions::new()
            .create(true)
            .write(true)
            .truncate(true)
            .mode(0o600)
            .open(&tmp_path)
            .with_context(|| {
                tr(
                    "秘密設定ファイルの書き込みに失敗しました",
                    "Failed to open credential vault file",
                )
            })?;
        let _ = f.set_permissions(fs::Permissions::from_mode(0o600));
        f.write_all(&serialized)?;
        f.sync_all()?;
    }

    #[cfg(not(unix))]
    {
        let mut f = fs::File::create(&tmp_path).with_context(|| {
            tr(
                "秘密設定ファイルの書き込みに失敗しました",
                "Failed to create credential vault file",
            )
        })?;
        f.write_all(&serialized)?;
        f.sync_all()?;
    }

    if fs::rename(&tmp_path, path).is_err() {
        let _ = fs::copy(&tmp_path, path);
        let _ = fs::remove_file(&tmp_path);
    }

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = fs::set_permissions(path, fs::Permissions::from_mode(0o600));
    }

    Ok(())
}

#[cfg(target_os = "windows")]
mod win32_cred {
    use std::ffi::OsStr;
    use std::os::windows::ffi::OsStrExt;
    use std::ptr;

    const CRED_TYPE_GENERIC: u32 = 1;
    const CRED_PERSIST_LOCAL_MACHINE: u32 = 2;
    const ERROR_NOT_FOUND: u32 = 1168;

    #[repr(C)]
    struct FileTime {
        dw_low_date_time: u32,
        dw_high_date_time: u32,
    }

    #[repr(C)]
    struct CredentialW {
        flags: u32,
        cred_type: u32,
        target_name: *mut u16,
        comment: *mut u16,
        last_written: FileTime,
        credential_blob_size: u32,
        credential_blob: *mut u8,
        persist: u32,
        attribute_count: u32,
        attributes: *mut core::ffi::c_void,
        target_alias: *mut u16,
        user_name: *mut u16,
    }

    #[link(name = "advapi32")]
    extern "system" {
        fn CredWriteW(credential: *const CredentialW, flags: u32) -> i32;
        fn CredReadW(
            target_name: *const u16,
            cred_type: u32,
            flags: u32,
            credential: *mut *mut CredentialW,
        ) -> i32;
        fn CredDeleteW(target_name: *const u16, cred_type: u32, flags: u32) -> i32;
        fn CredFree(buffer: *mut core::ffi::c_void);
    }

    #[link(name = "kernel32")]
    extern "system" {
        fn GetLastError() -> u32;
    }

    fn to_wide_null(s: &str) -> Vec<u16> {
        OsStr::new(s).encode_wide().chain(std::iter::once(0)).collect()
    }

    pub fn write_secret(target: &str, secret: &str) -> Result<(), u32> {
        let mut target_w = to_wide_null(target);
        let mut user_w = to_wide_null("shizuka");
        let mut blob = secret.as_bytes().to_vec();
        let cred = CredentialW {
            flags: 0,
            cred_type: CRED_TYPE_GENERIC,
            target_name: target_w.as_mut_ptr(),
            comment: ptr::null_mut(),
            last_written: FileTime {
                dw_low_date_time: 0,
                dw_high_date_time: 0,
            },
            credential_blob_size: blob.len() as u32,
            credential_blob: if blob.is_empty() {
                ptr::null_mut()
            } else {
                blob.as_mut_ptr()
            },
            persist: CRED_PERSIST_LOCAL_MACHINE,
            attribute_count: 0,
            attributes: ptr::null_mut(),
            target_alias: ptr::null_mut(),
            user_name: user_w.as_mut_ptr(),
        };
        let ok = unsafe { CredWriteW(&cred, 0) };
        if ok != 0 {
            Ok(())
        } else {
            Err(unsafe { GetLastError() })
        }
    }

    pub fn read_secret(target: &str) -> Result<Option<String>, u32> {
        let target_w = to_wide_null(target);
        let mut cred_ptr: *mut CredentialW = ptr::null_mut();
        let ok = unsafe { CredReadW(target_w.as_ptr(), CRED_TYPE_GENERIC, 0, &mut cred_ptr) };
        if ok == 0 {
            let err = unsafe { GetLastError() };
            return if err == ERROR_NOT_FOUND {
                Ok(None)
            } else {
                Err(err)
            };
        }
        let result = unsafe {
            let cred = &*cred_ptr;
            let val = if cred.credential_blob.is_null() || cred.credential_blob_size == 0 {
                None
            } else {
                let slice = std::slice::from_raw_parts(
                    cred.credential_blob,
                    cred.credential_blob_size as usize,
                );
                String::from_utf8(slice.to_vec())
                    .ok()
                    .map(|s| s.trim().to_string())
                    .filter(|s| !s.is_empty())
            };
            CredFree(cred_ptr as *mut core::ffi::c_void);
            val
        };
        Ok(result)
    }

    pub fn delete_secret(target: &str) -> Result<(), u32> {
        let target_w = to_wide_null(target);
        let ok = unsafe { CredDeleteW(target_w.as_ptr(), CRED_TYPE_GENERIC, 0) };
        if ok != 0 {
            Ok(())
        } else {
            let err = unsafe { GetLastError() };
            if err == ERROR_NOT_FOUND {
                Ok(())
            } else {
                Err(err)
            }
        }
    }
}

/// Stores or clears a secret in the platform vault (Windows Credential Manager on Windows with
/// local vault fallback; `0600` owner-only separate vault file on macOS so ad-hoc signed updates
/// never trigger repeated Keychain password dialogs).
pub fn set_secret(slot: SecretSlot, value: Option<&str>) -> Result<()> {
    let trimmed = value.map(str::trim).filter(|s| !s.is_empty());
    let vault_path = secrets_file_path();

    #[cfg(target_os = "windows")]
    {
        let target = slot.win32_target_name();
        match trimmed {
            Some(secret) => {
                if win32_cred::write_secret(&target, secret).is_ok() {
                    // Clean up any fallback entry if Win32 Credential Manager succeeded
                    let mut map = read_local_vault_map(&vault_path);
                    if map.remove(slot.as_key_str()).is_some() {
                        let _ = write_local_vault_map(&vault_path, &map);
                    }
                    return Ok(());
                }
            }
            None => {
                let _ = win32_cred::delete_secret(&target);
                let mut map = read_local_vault_map(&vault_path);
                if map.remove(slot.as_key_str()).is_some() {
                    write_local_vault_map(&vault_path, &map)?;
                }
                return Ok(());
            }
        }
    }

    let mut map = read_local_vault_map(&vault_path);
    match trimmed {
        Some(secret) => {
            map.insert(slot.as_key_str().to_string(), secret.to_string());
        }
        None => {
            map.remove(slot.as_key_str());
        }
    }
    write_local_vault_map(&vault_path, &map)
}

pub fn get_secret(slot: SecretSlot) -> Option<String> {
    #[cfg(target_os = "windows")]
    {
        if let Ok(Some(val)) = win32_cred::read_secret(&slot.win32_target_name()) {
            return Some(val);
        }
    }

    let map = read_local_vault_map(&secrets_file_path());
    map.get(slot.as_key_str())
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
}

pub fn get_key_status() -> AiKeyStatus {
    AiKeyStatus {
        gemini: get_secret(SecretSlot::Gemini).is_some(),
        openai: get_secret(SecretSlot::OpenAi).is_some(),
        claude: get_secret(SecretSlot::Claude).is_some(),
        custom: get_secret(SecretSlot::Custom).is_some(),
        stt: get_secret(SecretSlot::Stt).is_some(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_local_vault_roundtrip_and_cleanup() {
        let tmp_dir = std::env::temp_dir().join(format!(
            "shizuka_vault_test_{}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&tmp_dir);
        let vault_file = tmp_dir.join("ai_secrets.json");

        let mut map = BTreeMap::new();
        map.insert("gemini_api_key".to_string(), "test-key-123".to_string());
        write_local_vault_map(&vault_file, &map).unwrap();
        assert!(vault_file.exists());

        let loaded = read_local_vault_map(&vault_file);
        assert_eq!(
            loaded.get("gemini_api_key").map(String::as_str),
            Some("test-key-123")
        );

        map.clear();
        write_local_vault_map(&vault_file, &map).unwrap();
        assert!(!vault_file.exists());
        let _ = fs::remove_dir_all(&tmp_dir);
    }
}
