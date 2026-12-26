//! Windows registry read helpers for Cocos Creator Ai Plus.

pub const APP_KEY: &str = "Software\\Cocos\\Cocos Creator Ai Plus";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Cocos Creator Ai Plus";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Cocos Creator Ai Plus") },
        RegValue { name: "Version",     value: String::from("v4.4.11") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Cocos Creator Ai Plus") },
        RegValue { name: "Publisher",       value: String::from("Cocos") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Cocos Creator Ai Plus\\uninstall.exe\"") },
    ]
}
