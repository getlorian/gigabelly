//! Condition of the system disk and the battery, and whether backups are set up. Only
//! reads what the system reports without admin rights. What it does not tell stays
//! `Unknown` or `None`.

use serde::Serialize;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum State {
    Good,
    /// Still works, but is worn.
    Worn,
    /// The disk expects to fail, or the battery needs service.
    Failing,
    #[default]
    Unknown,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct Drive {
    pub state: State,
    /// Share of the expected lifetime that is used up, in percent. Can exceed 100.
    pub wear: Option<u64>,
    /// Hours in operation.
    pub hours: Option<u64>,
    /// Errors the disk could not correct.
    pub errors: Option<u64>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Battery {
    pub state: State,
    /// Capacity compared to a new battery.
    pub percent: Option<u64>,
    pub cycles: Option<u64>,
}

/// Time Machine on macOS, File History on Windows.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
pub struct Backup {
    /// `None` if it could not be found out.
    pub on: Option<bool>,
    /// Unix seconds.
    pub last: Option<u64>,
}
impl Backup {
    /// Backups are on, but the last one was made more than 30 days ago.
    pub fn is_old(&self, now: u64) -> bool {
        self.on == Some(true) && self.last.is_some_and(|t| now.saturating_sub(t) > 30 * 86_400)
    }
}

#[derive(Clone, Debug, Default, Serialize)]
pub struct Health {
    pub drive: Drive,
    /// `None` on computers without a battery.
    pub battery: Option<Battery>,
    pub backup: Backup,
}

/// Below this capacity, in percent, Apple recommends a new battery.
#[cfg(any(target_os = "macos", windows, test))]
const WORN_BATTERY: u64 = 80;
#[cfg(any(target_os = "macos", windows, test))]
const WORN_DISK: u64 = 90;

#[cfg(any(target_os = "macos", windows, test))]
fn drive(state: State, wear: Option<u64>, hours: Option<u64>, errors: Option<u64>) -> Drive {
    let worn = wear.is_some_and(|w| w >= WORN_DISK) || errors.is_some_and(|e| e > 0);
    let state = if state == State::Good && worn { State::Worn } else { state };
    Drive { state, wear, hours, errors }
}

/// Runs a tool of the system and returns its output. It is ended if it takes too long.
#[cfg(any(target_os = "macos", windows))]
fn ask(mut tool: std::process::Command) -> Option<Vec<u8>> {
    use std::io::Read;
    use std::process::Stdio;
    use std::time::{Duration, Instant};
    #[cfg(windows)]
    {
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        std::os::windows::process::CommandExt::creation_flags(&mut tool, CREATE_NO_WINDOW);
    }
    let mut child = tool.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn().ok()?;
    let mut pipe = child.stdout.take()?;
    // Read on its own thread, because a full pipe would block the tool.
    let reader = std::thread::spawn(move || {
        let mut out = Vec::new();
        pipe.read_to_end(&mut out).map(|_| out)
    });
    let end = Instant::now() + Duration::from_secs(20);
    loop {
        match child.try_wait() {
            Ok(Some(status)) => return reader.join().ok()?.ok().filter(|_| status.success()),
            Ok(None) if Instant::now() < end => std::thread::sleep(Duration::from_millis(20)),
            _ => {
                let _ = child.kill();
                let _ = child.wait();
                return None;
            }
        }
    }
}

#[cfg(target_os = "macos")]
mod system {
    use super::*;
    use plist::Value;
    use std::process::Command;

    /// Output of `diskutil info -plist`.
    pub fn parse_drive(out: &[u8]) -> Option<Drive> {
        let v: Value = plist::from_bytes(out).ok()?;
        let d = v.as_dictionary()?;
        let state = match d.get("SMARTStatus").and_then(Value::as_string) {
            Some("Verified") => State::Good,
            Some("Failing") => State::Failing,
            _ => State::Unknown,
        };
        let more = d.get("SMARTDeviceSpecificKeysMayVaryNotGuaranteed").and_then(Value::as_dictionary);
        let number = |k: &str| more?.get(k)?.as_unsigned_integer();
        // Counters of 128 bits come in two halves, of which the upper one is never needed.
        Some(drive(state, number("PERCENTAGE_USED"), number("POWER_ON_HOURS_0"), number("MEDIA_ERRORS_0")))
    }

    /// Output of `system_profiler -json SPPowerDataType`. Without a battery there is no
    /// health section.
    pub fn parse_battery(out: &[u8]) -> Option<Battery> {
        let v: serde_json::Value = serde_json::from_slice(out).ok()?;
        let h = v["SPPowerDataType"].as_array()?.iter().find_map(|x| x.get("sppower_battery_health_info"))?;
        // Written in the format of the region, such as "94%" or "%94".
        let digits: String = h["sppower_battery_health_maximum_capacity"].as_str().unwrap_or("").chars().filter(char::is_ascii_digit).collect();
        let percent = digits.parse().ok().filter(|p| (1..=100).contains(p));
        let state = match h["sppower_battery_health"].as_str() {
            Some("Good") if percent.is_some_and(|p| p < WORN_BATTERY) => State::Worn,
            Some("Good") => State::Good,
            Some("Fair") => State::Worn,
            Some("Poor" | "Check Battery") => State::Failing,
            _ => State::Unknown,
        };
        Some(Battery { state, percent, cycles: h["sppower_battery_cycle_count"].as_u64() })
    }

    /// `destinations` is the output of `tmutil destinationinfo -X`, `settings` the
    /// settings file of Time Machine, which may be unreadable.
    pub fn parse_backup(destinations: &[u8], settings: Option<&[u8]>) -> Backup {
        let list = |v: &[u8]| Some(plist::from_bytes::<Value>(v).ok()?.as_dictionary()?.get("Destinations").and_then(Value::as_array).cloned().unwrap_or_default());
        let on = list(destinations).map(|l| !l.is_empty());
        let dates = settings.and_then(list).into_iter().flatten().filter_map(|d| d.as_dictionary()?.get("SnapshotDates")?.as_array().cloned()).flatten();
        let secs = |d: &Value| std::time::SystemTime::from(d.as_date()?).duration_since(std::time::UNIX_EPOCH).ok().map(|d| d.as_secs());
        Backup { on, last: dates.filter_map(|d| secs(&d)).max().filter(|_| on == Some(true)) }
    }

    fn run(tool: &str, args: &[&str]) -> Option<Vec<u8>> {
        let mut c = Command::new(tool);
        c.args(args);
        ask(c)
    }
    pub fn read_drive() -> Option<Drive> {
        parse_drive(&run("/usr/sbin/diskutil", &["info", "-plist", "/"])?)
    }
    pub fn read_battery() -> Option<Battery> {
        parse_battery(&run("/usr/sbin/system_profiler", &["-json", "SPPowerDataType"])?)
    }
    pub fn read_backup() -> Option<Backup> {
        let settings = std::fs::read("/Library/Preferences/com.apple.TimeMachine.plist").ok();
        Some(parse_backup(&run("/usr/bin/tmutil", &["destinationinfo", "-X"])?, settings.as_deref()))
    }
}

/// Output of `SCRIPT`: health, wear, hours and errors, separated by `|`. The last three
/// are empty without admin rights.
#[cfg(any(windows, test))]
fn parse_windows_drive(out: &str) -> Option<Drive> {
    let mut parts = out.trim().split('|').map(str::trim);
    let state = match parts.next()? {
        "0" | "Healthy" => State::Good,
        "1" | "2" | "Warning" | "Unhealthy" => State::Failing,
        _ => State::Unknown,
    };
    let mut number = || parts.next().and_then(|p| p.parse::<u64>().ok());
    let (wear, hours, errors) = (number(), number().filter(|&h| h > 0), number());
    // A disk that does not count its hours reports zero wear as well.
    Some(drive(state, wear.filter(|&w| w > 0 || hours.is_some()), hours, errors))
}

/// The report of `powercfg /batteryreport /xml`. Several batteries are added up.
#[cfg(any(windows, test))]
fn parse_windows_battery(xml: &str) -> Battery {
    let list = xml.split_once("<Batteries>").and_then(|(_, r)| r.split_once("</Batteries>")).map_or("", |(l, _)| l);
    let all = |tag: &str| -> Vec<u64> {
        list.split(&format!("<{tag}>")).skip(1).filter_map(|r| r.split_once('<')?.0.trim().parse().ok()).collect()
    };
    let (new, now): (u64, u64) = (all("DesignCapacity").iter().sum(), all("FullChargeCapacity").iter().sum());
    let percent = (new > 0 && now > 0).then(|| (now * 100 / new).min(100));
    let state = match percent {
        Some(p) if p < WORN_BATTERY => State::Worn,
        Some(_) => State::Good,
        None => State::Unknown,
    };
    Battery { state, percent, cycles: all("CycleCount").into_iter().max().filter(|&c| c > 0) }
}

/// Unix seconds of a Windows file time, which counts 100 ns steps since 1601.
#[cfg(any(windows, test))]
fn unix_secs(filetime: u64) -> Option<u64> {
    (filetime / 10_000_000).checked_sub(11_644_473_600).filter(|&s| s > 0)
}

#[cfg(windows)]
mod system {
    use super::*;
    use std::path::PathBuf;
    use std::process::Command;
    use windows_sys::Win32::System::Power::{GetSystemPowerStatus, SYSTEM_POWER_STATUS};
    use windows_sys::Win32::System::Registry::{RegGetValueW, HKEY_CURRENT_USER, RRF_RT_ANY};

    const SCRIPT: &str = "$s = 'root/Microsoft/Windows/Storage'; \
        $n = (Get-CimInstance -Namespace $s -ClassName MSFT_Partition | Where-Object { $_.DriveLetter -eq $env:SystemDrive[0] }).DiskNumber; \
        $d = Get-CimInstance -Namespace $s -ClassName MSFT_PhysicalDisk | Where-Object { $_.DeviceId -eq [string]$n }; \
        $c = $d | Get-CimAssociatedInstance -ResultClassName MSFT_StorageReliabilityCounter -ErrorAction SilentlyContinue; \
        '{0}|{1}|{2}|{3}' -f $d.HealthStatus, $c.Wear, $c.PowerOnHours, $c.ReadErrorsUncorrected";

    fn tool(path: &str) -> Option<Command> {
        Some(Command::new(PathBuf::from(std::env::var_os("SystemRoot")?).join("System32").join(path)))
    }
    pub fn read_drive() -> Option<Drive> {
        let mut c = tool("WindowsPowerShell\\v1.0\\powershell.exe")?;
        c.args(["-NoProfile", "-NonInteractive", "-Command", SCRIPT]);
        parse_windows_drive(&String::from_utf8_lossy(&ask(c)?))
    }
    pub fn read_battery() -> Option<Battery> {
        const NO_BATTERY: u8 = 128;
        const NOT_KNOWN: u8 = 255;
        // SAFETY: plain struct filled in by the call.
        let flag = unsafe {
            let mut s: SYSTEM_POWER_STATUS = std::mem::zeroed();
            if GetSystemPowerStatus(&mut s) == 0 { NOT_KNOWN } else { s.BatteryFlag }
        };
        if flag == NOT_KNOWN || flag & NO_BATTERY != 0 {
            return None;
        }
        let file = std::env::temp_dir().join(format!("gigabelly-battery-{}.xml", std::process::id()));
        let report = tool("powercfg.exe").and_then(|mut c| {
            c.args(["/batteryreport", "/xml", "/output"]).arg(&file);
            ask(c)?;
            std::fs::read_to_string(&file).ok()
        });
        let _ = std::fs::remove_file(&file);
        Some(parse_windows_battery(&report.unwrap_or_default()))
    }
    pub fn read_backup() -> Option<Backup> {
        let folder = PathBuf::from(std::env::var_os("LOCALAPPDATA")?).join("Microsoft\\Windows\\FileHistory\\Configuration");
        if !folder.join("Config1.xml").exists() && !folder.join("Config2.xml").exists() {
            return Some(Backup { on: Some(false), last: None });
        }
        let wide = |s: &str| s.encode_utf16().chain([0]).collect::<Vec<u16>>();
        let (mut time, mut bytes) = (0u64, size_of::<u64>() as u32);
        // SAFETY: the names end in zero, and the size passed is that of `time`.
        let e = unsafe {
            RegGetValueW(
                HKEY_CURRENT_USER, wide("Software\\Microsoft\\Windows\\CurrentVersion\\FileHistory").as_ptr(), wide("ProtectedUpToTime").as_ptr(),
                RRF_RT_ANY, std::ptr::null_mut(), (&raw mut time).cast(), &mut bytes,
            )
        };
        let last = if e == 0 { unix_secs(time) } else { None };
        // The settings remain after File History is turned off, so they alone prove nothing.
        Some(Backup { on: last.map(|_| true), last })
    }
}

#[cfg(not(any(target_os = "macos", windows)))]
mod system {
    use super::*;
    pub fn read_drive() -> Option<Drive> {
        None
    }
    pub fn read_battery() -> Option<Battery> {
        None
    }
    pub fn read_backup() -> Option<Backup> {
        None
    }
}

pub fn read() -> Health {
    std::thread::scope(|s| {
        let drive = s.spawn(system::read_drive);
        let battery = s.spawn(system::read_battery);
        let backup = system::read_backup().unwrap_or_default();
        Health { drive: drive.join().ok().flatten().unwrap_or_default(), battery: battery.join().ok().flatten(), backup }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn windows_reports_are_read() {
        let d = |s| parse_windows_drive(s).unwrap();
        assert_eq!(d("0|3|1200|0\r\n"), Drive { state: State::Good, wear: Some(3), hours: Some(1200), errors: Some(0) });
        assert_eq!(d("0|||"), Drive { state: State::Good, ..Default::default() }, "without admin rights");
        assert_eq!(d("Healthy|0|0|"), Drive { state: State::Good, ..Default::default() });
        assert_eq!((d("0|95|9000|").state, d("0|3|9000|2").state), (State::Worn, State::Worn));
        assert_eq!((d("1|||").state, d("2|||").state), (State::Failing, State::Failing));
        assert_eq!((d("|||").state, d("5|||").state, d("").state), (State::Unknown, State::Unknown, State::Unknown));

        let report = |new, now| format!("<X><DesignCapacity>1</DesignCapacity><Batteries><Battery><DesignCapacity>{new}</DesignCapacity><FullChargeCapacity>{now}</FullChargeCapacity><CycleCount>210</CycleCount></Battery></Batteries></X>");
        assert_eq!(parse_windows_battery(&report(50_000, 45_500)), Battery { state: State::Good, percent: Some(91), cycles: Some(210) });
        assert_eq!(parse_windows_battery(&report(50_000, 30_000)).state, State::Worn);
        assert_eq!(parse_windows_battery(&report(50_000, 52_000)).percent, Some(100));
        assert_eq!(parse_windows_battery(&report(0, 0)).state, State::Unknown);
        assert_eq!(parse_windows_battery(""), Battery { state: State::Unknown, percent: None, cycles: None });

        assert_eq!(unix_secs(133_801_632_000_000_000), Some(1_735_689_600));
        assert_eq!(unix_secs(0), None);
    }

    #[test]
    fn only_a_known_date_makes_a_backup_old() {
        let old = |on, last| Backup { on, last }.is_old(100 * 86_400);
        assert!(old(Some(true), Some(60 * 86_400)));
        assert!(!old(Some(true), Some(80 * 86_400)) && !old(Some(true), None));
        assert!(!old(Some(false), Some(1)) && !old(None, Some(1)));
        // A date in the future comes from a clock that was set back.
        assert!(!old(Some(true), Some(200 * 86_400)));
    }

    /// Prints what this computer reports: `cargo test -p belly-core this_computer -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn this_computer() {
        println!("{:#?}", read());
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn mac_reports_are_read() {
        use super::system::*;
        let disk = |status: &str, used: u64| {
            format!("<plist version=\"1.0\"><dict><key>SMARTStatus</key><string>{status}</string><key>SMARTDeviceSpecificKeysMayVaryNotGuaranteed</key><dict><key>PERCENTAGE_USED</key><integer>{used}</integer><key>POWER_ON_HOURS_0</key><integer>335</integer><key>MEDIA_ERRORS_0</key><integer>0</integer></dict></dict></plist>")
        };
        let d = |status, used| parse_drive(disk(status, used).as_bytes()).unwrap();
        assert_eq!(d("Verified", 1), Drive { state: State::Good, wear: Some(1), hours: Some(335), errors: Some(0) });
        assert_eq!((d("Verified", 97).state, d("Failing", 1).state, d("Not Supported", 0).state), (State::Worn, State::Failing, State::Unknown));
        assert_eq!(parse_drive(b"<plist version=\"1.0\"><dict/></plist>"), Some(Drive::default()));

        let battery = |health: &str, left: &str| {
            let json = format!(r#"{{"SPPowerDataType":[{{"a":1}},{{"sppower_battery_health_info":{{"sppower_battery_cycle_count":110,"sppower_battery_health":"{health}","sppower_battery_health_maximum_capacity":"{left}"}}}}]}}"#);
            parse_battery(json.as_bytes()).unwrap()
        };
        assert_eq!(battery("Good", "%94"), Battery { state: State::Good, percent: Some(94), cycles: Some(110) });
        assert_eq!((battery("Good", "78 %").state, battery("Poor", "60%").state, battery("Good", "").state), (State::Worn, State::Failing, State::Good));
        assert_eq!(parse_battery(br#"{"SPPowerDataType":[{"sppower_ups_installed":"FALSE"}]}"#), None, "no battery");

        let none = b"<plist version=\"1.0\"><dict/></plist>";
        let set = b"<plist version=\"1.0\"><dict><key>Destinations</key><array><dict><key>SnapshotDates</key><array><date>2026-12-01T10:00:00Z</date><date>2026-12-20T10:00:00Z</date></array></dict></array></dict></plist>";
        assert_eq!(parse_backup(none, Some(none)), Backup { on: Some(false), last: None });
        assert_eq!(parse_backup(set, Some(set)), Backup { on: Some(true), last: Some(1_797_760_800) });
        assert_eq!(parse_backup(set, None), Backup { on: Some(true), last: None });
        assert_eq!(parse_backup(b"", None), Backup::default());
    }
}
