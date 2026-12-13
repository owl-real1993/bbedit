//! Windows registry read helpers for Bbedit.

pub const APP_KEY: &str = "Software\\Bbedit\\Bbedit";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Bbedit";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Bbedit") },
        RegValue { name: "Version",     value: String::from("v3.0.3") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Bbedit") },
        RegValue { name: "Publisher",       value: String::from("Bbedit") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Bbedit\\uninstall.exe\"") },
    ]
}
