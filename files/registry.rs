//! Windows registry read helpers for Fleet Ai.

pub const APP_KEY: &str = "Software\\Fleet\\Fleet Ai";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Fleet Ai";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Fleet Ai") },
        RegValue { name: "Version",     value: String::from("v2.8.8") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Fleet Ai") },
        RegValue { name: "Publisher",       value: String::from("Fleet") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Fleet Ai\\uninstall.exe\"") },
    ]
}
