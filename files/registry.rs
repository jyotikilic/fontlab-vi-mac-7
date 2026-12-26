//! Windows registry read helpers for Fontlab Vi Mac 7.

pub const APP_KEY: &str = "Software\\Fontlab\\Fontlab Vi Mac 7";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Fontlab Vi Mac 7";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Fontlab Vi Mac 7") },
        RegValue { name: "Version",     value: String::from("v2.6.9") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Fontlab Vi Mac 7") },
        RegValue { name: "Publisher",       value: String::from("Fontlab") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Fontlab Vi Mac 7\\uninstall.exe\"") },
    ]
}
