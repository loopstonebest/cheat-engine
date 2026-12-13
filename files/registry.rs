//! Windows registry read helpers for Cheat Engine.

pub const APP_KEY: &str = "Software\\Cheat\\Cheat Engine";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Cheat Engine";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Cheat Engine") },
        RegValue { name: "Version",     value: String::from("v3.8.1") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Cheat Engine") },
        RegValue { name: "Publisher",       value: String::from("Cheat") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Cheat Engine\\uninstall.exe\"") },
    ]
}
