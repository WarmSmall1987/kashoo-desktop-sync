//! Windows registry read helpers for Kashoo Desktop Sync.

pub const APP_KEY: &str = "Software\\Kashoo\\Kashoo Desktop Sync";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Kashoo Desktop Sync";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Kashoo Desktop Sync") },
        RegValue { name: "Version",     value: String::from("v4.7.22") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Kashoo Desktop Sync") },
        RegValue { name: "Publisher",       value: String::from("Kashoo") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Kashoo Desktop Sync\\uninstall.exe\"") },
    ]
}
