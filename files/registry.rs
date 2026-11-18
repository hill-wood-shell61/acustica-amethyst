//! Windows registry read helpers for Acustica Amethyst.

pub const APP_KEY: &str = "Software\\Acustica\\Acustica Amethyst";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Acustica Amethyst";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Acustica Amethyst") },
        RegValue { name: "Version",     value: String::from("v1.5.8") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Acustica Amethyst") },
        RegValue { name: "Publisher",       value: String::from("Acustica") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Acustica Amethyst\\uninstall.exe\"") },
    ]
}
