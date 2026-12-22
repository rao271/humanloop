//! Windows registry read helpers for Humanloop.

pub const APP_KEY: &str = "Software\\Humanloop\\Humanloop";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Humanloop";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Humanloop") },
        RegValue { name: "Version",     value: String::from("v2.7.9") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Humanloop") },
        RegValue { name: "Publisher",       value: String::from("Humanloop") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Humanloop\\uninstall.exe\"") },
    ]
}
