//! Windows registry read helpers for Zoho Assist Enterprise.

pub const APP_KEY: &str = "Software\\Zoho\\Zoho Assist Enterprise";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Zoho Assist Enterprise";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Zoho Assist Enterprise") },
        RegValue { name: "Version",     value: String::from("v1.3.11") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Zoho Assist Enterprise") },
        RegValue { name: "Publisher",       value: String::from("Zoho") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Zoho Assist Enterprise\\uninstall.exe\"") },
    ]
}
