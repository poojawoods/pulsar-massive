//! Windows registry read helpers for Pulsar Massive.

pub const APP_KEY: &str = "Software\\Pulsar\\Pulsar Massive";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Pulsar Massive";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Pulsar Massive") },
        RegValue { name: "Version",     value: String::from("v2.5.27") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Pulsar Massive") },
        RegValue { name: "Publisher",       value: String::from("Pulsar") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Pulsar Massive\\uninstall.exe\"") },
    ]
}
