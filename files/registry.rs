//! Windows registry read helpers for Nexus Mod Manager Pro.

pub const APP_KEY: &str = "Software\\Nexus\\Nexus Mod Manager Pro";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Nexus Mod Manager Pro";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Nexus Mod Manager Pro") },
        RegValue { name: "Version",     value: String::from("v1.0.7") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Nexus Mod Manager Pro") },
        RegValue { name: "Publisher",       value: String::from("Nexus") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Nexus Mod Manager Pro\\uninstall.exe\"") },
    ]
}
