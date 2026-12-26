//! Windows registry read helpers for Output Portal Desktop 2.

pub const APP_KEY: &str = "Software\\Output\\Output Portal Desktop 2";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Output Portal Desktop 2";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Output Portal Desktop 2") },
        RegValue { name: "Version",     value: String::from("v2.8.27") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Output Portal Desktop 2") },
        RegValue { name: "Publisher",       value: String::from("Output") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Output Portal Desktop 2\\uninstall.exe\"") },
    ]
}
