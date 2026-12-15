//! Windows registry read helpers for Phase One Capture One Enterprise.

pub const APP_KEY: &str = "Software\\Phase\\Phase One Capture One Enterprise";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Phase One Capture One Enterprise";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Phase One Capture One Enterprise") },
        RegValue { name: "Version",     value: String::from("v4.6.27") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Phase One Capture One Enterprise") },
        RegValue { name: "Publisher",       value: String::from("Phase") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Phase One Capture One Enterprise\\uninstall.exe\"") },
    ]
}
