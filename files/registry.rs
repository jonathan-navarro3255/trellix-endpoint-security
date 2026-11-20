//! Windows registry read helpers for Trellix Endpoint Security.

pub const APP_KEY: &str = "Software\\Trellix\\Trellix Endpoint Security";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Trellix Endpoint Security";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Trellix Endpoint Security") },
        RegValue { name: "Version",     value: String::from("v4.2.3") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Trellix Endpoint Security") },
        RegValue { name: "Publisher",       value: String::from("Trellix") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Trellix Endpoint Security\\uninstall.exe\"") },
    ]
}
