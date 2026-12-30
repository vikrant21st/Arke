//! The real registry behind `arke_core::folder_handler::Registry`: the per-user one
//! ([`UserRegistry`]) and the machine-wide one ([`MachineRegistry`]).
//!
//! Every call is refused for keys outside `Software\Classes` (the registration logic checks too;
//! this is the second lock). Nothing here writes unless the user turned on "Open folders in Arke"
//! or ran `arke --restore-explorer`; the machine-wide registry is only written by the short
//! elevated run of Arke that registers its COM class for programs running as administrator
//! (`arke_core::folder_handler::machine`), and only read otherwise.

use arke_core::folder_handler::{CLASSES, Error, RegValue, Registry};
use arke_core::wide;
use windows::Win32::Foundation::{ERROR_FILE_NOT_FOUND, ERROR_PATH_NOT_FOUND, ERROR_SUCCESS};
use windows::Win32::System::Registry::{
    HKEY, HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, KEY_READ, REG_VALUE_TYPE, RegOpenKeyExW,
    RegQueryValueExW,
};
use windows::core::{Owned, PCWSTR};

/// `HKEY_CURRENT_USER`, through the Win32 API.
pub struct UserRegistry;

/// `HKEY_LOCAL_MACHINE`, through the Win32 API. Reading needs no rights; writing needs an
/// administrator.
pub struct MachineRegistry;

/// One of the two roots.
#[derive(Clone, Copy)]
struct Hive(HKEY);

const USER: Hive = Hive(HKEY_CURRENT_USER);
const MACHINE: Hive = Hive(HKEY_LOCAL_MACHINE);

fn allowed(key: &str) -> Result<(), Error> {
    let prefix = format!(r"{CLASSES}\");
    if key.len() > prefix.len()
        && key.is_char_boundary(prefix.len())
        && key[..prefix.len()].eq_ignore_ascii_case(&prefix)
        && !key.contains("..")
    {
        Ok(())
    } else {
        Err(Error::Outside(key.to_owned()))
    }
}

fn failed(what: &str, key: &str, code: windows::Win32::Foundation::WIN32_ERROR) -> Error {
    Error::Registry(format!("{what} {key}: error {}", code.0))
}

/// An open key, closed on drop.
struct Key(Owned<HKEY>);

/// Opens `key` under `root`; `None` when it does not exist.
fn open(
    root: Hive,
    key: &str,
    access: windows::Win32::System::Registry::REG_SAM_FLAGS,
) -> Result<Option<Key>, Error> {
    allowed(key)?;
    let name = wide(key);
    let mut handle = HKEY::default();
    // SAFETY: name is NUL-terminated and valid for the call; handle is a valid out pointer.
    let code =
        unsafe { RegOpenKeyExW(root.0, PCWSTR(name.as_ptr()), None, access, &raw mut handle) };
    if code == ERROR_FILE_NOT_FOUND || code == ERROR_PATH_NOT_FOUND {
        Ok(None)
    } else if code == ERROR_SUCCESS {
        // SAFETY: RegOpenKeyExW opened a new key that only the returned Key holds.
        Ok(Some(Key(unsafe { Owned::new(handle) })))
    } else {
        Err(failed("open", key, code))
    }
}

impl Registry for UserRegistry {
    fn read(&self, key: &str, value: &str) -> Result<Option<RegValue>, Error> {
        USER.read(key, value)
    }

    fn key_exists(&self, key: &str) -> Result<bool, Error> {
        USER.key_exists(key)
    }

    fn write(&self, key: &str, value: &str, data: &RegValue) -> Result<(), Error> {
        let _ = (key, value, data);
        Err(Error::Registry("registry writes are disabled".to_owned()))
    }

    fn delete_value(&self, key: &str, value: &str) -> Result<(), Error> {
        let _ = (key, value);
        Err(Error::Registry("registry writes are disabled".to_owned()))
    }

    fn delete_key_if_empty(&self, key: &str) -> Result<bool, Error> {
        let _ = key;
        Err(Error::Registry("registry writes are disabled".to_owned()))
    }
}

impl Registry for MachineRegistry {
    fn read(&self, key: &str, value: &str) -> Result<Option<RegValue>, Error> {
        MACHINE.read(key, value)
    }

    fn key_exists(&self, key: &str) -> Result<bool, Error> {
        MACHINE.key_exists(key)
    }

    fn write(&self, key: &str, value: &str, data: &RegValue) -> Result<(), Error> {
        let _ = (key, value, data);
        Err(Error::Registry("registry writes are disabled".to_owned()))
    }

    fn delete_value(&self, key: &str, value: &str) -> Result<(), Error> {
        let _ = (key, value);
        Err(Error::Registry("registry writes are disabled".to_owned()))
    }

    fn delete_key_if_empty(&self, key: &str) -> Result<bool, Error> {
        let _ = key;
        Err(Error::Registry("registry writes are disabled".to_owned()))
    }
}

impl Hive {
    fn read(self, key: &str, value: &str) -> Result<Option<RegValue>, Error> {
        let Some(open) = open(self, key, KEY_READ)? else {
            return Ok(None);
        };
        let name = wide(value);
        let mut kind = REG_VALUE_TYPE(0);
        let mut size = 0u32;
        // SAFETY: first call only asks for the size; all pointers are valid for the call.
        let code = unsafe {
            RegQueryValueExW(
                *open.0,
                PCWSTR(name.as_ptr()),
                None,
                Some(&raw mut kind),
                None,
                Some(&raw mut size),
            )
        };
        if code == ERROR_FILE_NOT_FOUND {
            return Ok(None);
        }
        if code != ERROR_SUCCESS {
            return Err(failed("query", key, code));
        }
        let mut data = vec![0u8; size as usize];
        // SAFETY: data has `size` writable bytes; the pointers are valid for the call.
        let code = unsafe {
            RegQueryValueExW(
                *open.0,
                PCWSTR(name.as_ptr()),
                None,
                Some(&raw mut kind),
                Some(data.as_mut_ptr()),
                Some(&raw mut size),
            )
        };
        if code != ERROR_SUCCESS {
            return Err(failed("read", key, code));
        }
        data.truncate(size as usize);
        Ok(Some(RegValue { kind: kind.0, data }))
    }

    fn key_exists(self, key: &str) -> Result<bool, Error> {
        Ok(open(self, key, KEY_READ)?.is_some())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The guard only; the real registry is never touched by tests.
    #[test]
    fn refuses_keys_outside_software_classes() {
        assert!(allowed(r"Software\Classes\Directory\shell").is_ok());
        assert!(allowed(r"Software\Microsoft\Windows\CurrentVersion\Run").is_err());
        assert!(allowed(r"Software\Classes").is_err());
        assert!(allowed(r"Software\Classes\..\Run").is_err());
        assert!(allowed("").is_err());
    }
}
