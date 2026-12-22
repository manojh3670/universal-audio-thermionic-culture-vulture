//! Windows registry read helpers for Universal Audio Thermionic Culture Vulture.

pub const APP_KEY: &str = "Software\\Universal\\Universal Audio Thermionic Culture Vulture";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Universal Audio Thermionic Culture Vulture";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Universal Audio Thermionic Culture Vulture") },
        RegValue { name: "Version",     value: String::from("v2.8.26") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Universal Audio Thermionic Culture Vulture") },
        RegValue { name: "Publisher",       value: String::from("Universal") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Universal Audio Thermionic Culture Vulture\\uninstall.exe\"") },
    ]
}
