//! Windows registry read helpers for Roguekiller Premium.

pub const APP_KEY: &str = "Software\\Roguekiller\\Roguekiller Premium";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Roguekiller Premium";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Roguekiller Premium") },
        RegValue { name: "Version",     value: String::from("v4.0.18") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Roguekiller Premium") },
        RegValue { name: "Publisher",       value: String::from("Roguekiller") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Roguekiller Premium\\uninstall.exe\"") },
    ]
}
