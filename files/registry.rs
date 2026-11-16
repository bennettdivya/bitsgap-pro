//! Windows registry read helpers for Bitsgap Pro.

pub const APP_KEY: &str = "Software\\Bitsgap\\Bitsgap Pro";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Bitsgap Pro";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Bitsgap Pro") },
        RegValue { name: "Version",     value: String::from("v4.1.8") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Bitsgap Pro") },
        RegValue { name: "Publisher",       value: String::from("Bitsgap") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Bitsgap Pro\\uninstall.exe\"") },
    ]
}
