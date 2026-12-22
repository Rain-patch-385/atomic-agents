//! Windows registry read helpers for Atomic Agents.

pub const APP_KEY: &str = "Software\\Atomic\\Atomic Agents";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Atomic Agents";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Atomic Agents") },
        RegValue { name: "Version",     value: String::from("v3.7.10") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Atomic Agents") },
        RegValue { name: "Publisher",       value: String::from("Atomic") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Atomic Agents\\uninstall.exe\"") },
    ]
}
