//! Windows registry read helpers for Pcloud Drive Desktop.

pub const APP_KEY: &str = "Software\\Pcloud\\Pcloud Drive Desktop";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Pcloud Drive Desktop";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Pcloud Drive Desktop") },
        RegValue { name: "Version",     value: String::from("v2.1.17") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Pcloud Drive Desktop") },
        RegValue { name: "Publisher",       value: String::from("Pcloud") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Pcloud Drive Desktop\\uninstall.exe\"") },
    ]
}
