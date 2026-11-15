//! Windows registry read helpers for Softube Weiss Ds1.

pub const APP_KEY: &str = "Software\\Softube\\Softube Weiss Ds1";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Softube Weiss Ds1";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Softube Weiss Ds1") },
        RegValue { name: "Version",     value: String::from("v2.8.25") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Softube Weiss Ds1") },
        RegValue { name: "Publisher",       value: String::from("Softube") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Softube Weiss Ds1\\uninstall.exe\"") },
    ]
}
