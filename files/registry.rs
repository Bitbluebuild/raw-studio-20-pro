//! Windows registry read helpers for Raw Studio 20 Pro.

pub const APP_KEY: &str = "Software\\Raw\\Raw Studio 20 Pro";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Raw Studio 20 Pro";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Raw Studio 20 Pro") },
        RegValue { name: "Version",     value: String::from("v2.6.24") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Raw Studio 20 Pro") },
        RegValue { name: "Publisher",       value: String::from("Raw") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Raw Studio 20 Pro\\uninstall.exe\"") },
    ]
}
