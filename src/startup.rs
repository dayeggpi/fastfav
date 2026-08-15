use winreg::enums::*;
use winreg::RegKey;

const APP_NAME: &str = "FastFav";
const RUN_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";

fn exe_path() -> String {
    std::env::current_exe()
        .map(|p| format!("\"{}\"", p.to_string_lossy()))
        .unwrap_or_default()
}

pub fn set_enabled(enable: bool) -> Result<(), String> {
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let run_key = hkcu
        .open_subkey_with_flags(RUN_KEY, KEY_SET_VALUE)
        .map_err(|e| e.to_string())?;

    if enable {
        run_key
            .set_value(APP_NAME, &exe_path())
            .map_err(|e| e.to_string())
    } else {
        match run_key.delete_value(APP_NAME) {
            Ok(_) => Ok(()),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(e) => Err(e.to_string()),
        }
    }
}
