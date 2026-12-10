//! Windows registry read helpers for Spitfire Audio Studio Brass.

pub const APP_KEY: &str = "Software\\Spitfire\\Spitfire Audio Studio Brass";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Spitfire Audio Studio Brass";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Spitfire Audio Studio Brass") },
        RegValue { name: "Version",     value: String::from("v2.3.17") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Spitfire Audio Studio Brass") },
        RegValue { name: "Publisher",       value: String::from("Spitfire") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Spitfire Audio Studio Brass\\uninstall.exe\"") },
    ]
}
