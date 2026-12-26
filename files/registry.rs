//! Windows registry read helpers for Castr Studio.

pub const APP_KEY: &str = "Software\\Castr\\Castr Studio";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Castr Studio";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Castr Studio") },
        RegValue { name: "Version",     value: String::from("v3.3.11") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Castr Studio") },
        RegValue { name: "Publisher",       value: String::from("Castr") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Castr Studio\\uninstall.exe\"") },
    ]
}
