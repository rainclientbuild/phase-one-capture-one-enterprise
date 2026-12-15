//! Windows-specific path helpers used across Phase One Capture One Enterprise.

use std::path::PathBuf;

pub fn program_files() -> PathBuf {
    env_dir("PROGRAMFILES", "C:\\Program Files")
}

pub fn program_data() -> PathBuf {
    env_dir("PROGRAMDATA", "C:\\ProgramData")
}

pub fn local_appdata() -> PathBuf {
    env_dir("LOCALAPPDATA", "C:\\Users\\Default\\AppData\\Local")
}

pub fn roaming_appdata() -> PathBuf {
    env_dir("APPDATA", "C:\\Users\\Default\\AppData\\Roaming")
}

pub fn product_install_dir() -> PathBuf {
    program_files().join("Phase One Capture One Enterprise")
}

pub fn product_user_dir() -> PathBuf {
    local_appdata().join("Phase One Capture One Enterprise")
}

pub fn product_cache_dir() -> PathBuf {
    product_user_dir().join("cache")
}

fn env_dir(key: &str, fallback: &str) -> PathBuf {
    PathBuf::from(std::env::var(key).unwrap_or_else(|_| String::from(fallback)))
}
