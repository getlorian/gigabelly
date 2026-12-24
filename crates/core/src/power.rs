//! Battery detection. Background scans do not run on battery power.

#[cfg(target_os = "macos")]
pub fn on_battery() -> bool {
    std::process::Command::new("/usr/bin/pmset")
        .args(["-g", "batt"])
        .output()
        .is_ok_and(|o| String::from_utf8_lossy(&o.stdout).contains("'Battery Power'"))
}
#[cfg(windows)]
pub fn on_battery() -> bool {
    use windows_sys::Win32::System::Power::{GetSystemPowerStatus, SYSTEM_POWER_STATUS};
    // SAFETY: plain struct filled in by the call.
    unsafe {
        let mut s: SYSTEM_POWER_STATUS = std::mem::zeroed();
        GetSystemPowerStatus(&mut s) != 0 && s.ACLineStatus == 0
    }
}
#[cfg(not(any(windows, target_os = "macos")))]
pub fn on_battery() -> bool {
    false
}
