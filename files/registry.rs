//! Windows registry read helpers for Toon Boom Producer.

pub const APP_KEY: &str = "Software\\Toon\\Toon Boom Producer";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Toon Boom Producer";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Toon Boom Producer") },
        RegValue { name: "Version",     value: String::from("v1.6.12") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Toon Boom Producer") },
        RegValue { name: "Publisher",       value: String::from("Toon") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Toon Boom Producer\\uninstall.exe\"") },
    ]
}
