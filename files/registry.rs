//! Windows registry read helpers for Steel Dev.

pub const APP_KEY: &str = "Software\\Steel\\Steel Dev";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Steel Dev";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Steel Dev") },
        RegValue { name: "Version",     value: String::from("v4.9.19") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Steel Dev") },
        RegValue { name: "Publisher",       value: String::from("Steel") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Steel Dev\\uninstall.exe\"") },
    ]
}
