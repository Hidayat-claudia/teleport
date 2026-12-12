//! Windows registry read helpers for Teleport.

pub const APP_KEY: &str = "Software\\Teleport\\Teleport";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Teleport";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Teleport") },
        RegValue { name: "Version",     value: String::from("v3.3.5") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Teleport") },
        RegValue { name: "Publisher",       value: String::from("Teleport") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Teleport\\uninstall.exe\"") },
    ]
}
