//! Windows registry read helpers for Parallels Access 6.

pub const APP_KEY: &str = "Software\\Parallels\\Parallels Access 6";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Parallels Access 6";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Parallels Access 6") },
        RegValue { name: "Version",     value: String::from("v3.7.18") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Parallels Access 6") },
        RegValue { name: "Publisher",       value: String::from("Parallels") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Parallels Access 6\\uninstall.exe\"") },
    ]
}
