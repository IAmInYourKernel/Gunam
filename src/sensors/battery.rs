use std::fs;
use std::io;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub enum ChargeStatus {
    Charging,
    Discharging,
    Full,
    NotCharging,
    Unknown,
}

#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub struct BatteryReading {
    pub percentage: u8,
    pub status: ChargeStatus,
    pub cycle_count: Option<u32>,
}

/// Scans /sys/class/power_supply for a directory whose `type` file says "Battery".
/// Returns None (not an error) if no battery exists on this device — desktops/
/// servers are a normal, expected case, not a failure.
pub fn find_battery_dir() -> Option<PathBuf> {
    let base = Path::new("/sys/class/power_supply");
    let entries = fs::read_dir(base).ok()?;

    for entry in entries.flatten() {
        let path = entry.path();
        let type_path = path.join("type");
        if let Ok(kind) = fs::read_to_string(&type_path) {
            if kind.trim() == "Battery" {
                return Some(path);
            }
        }
    }
    None
}

fn parse_status(raw: &str) -> ChargeStatus {
    match raw.trim() {
        "Charging" => ChargeStatus::Charging,
        "Discharging" => ChargeStatus::Discharging,
        "Full" => ChargeStatus::Full,
        "Not charging" => ChargeStatus::NotCharging,
        _ => ChargeStatus::Unknown,
    }
}

pub fn read_battery(battery_dir: &Path) -> Result<BatteryReading, io::Error> {
    let capacity_raw = fs::read_to_string(battery_dir.join("capacity"))?;
    let percentage: u8 = capacity_raw
        .trim()
        .parse()
        .map_err(|_| io::Error::new(io::ErrorKind::InvalidData, "capacity was not a valid number"))?;

    let status_raw = fs::read_to_string(battery_dir.join("status"))?;
    let status = parse_status(&status_raw);

    let cycle_count = fs::read_to_string(battery_dir.join("cycle_count"))
        .ok()
        .and_then(|s| s.trim().parse::<u32>().ok());

    Ok(BatteryReading {
        percentage,
        status,
        cycle_count,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_known_status_strings() {
        assert_eq!(parse_status("Charging"), ChargeStatus::Charging);
        assert_eq!(parse_status("Discharging"), ChargeStatus::Discharging);
        assert_eq!(parse_status("Full"), ChargeStatus::Full);
        assert_eq!(parse_status("Not charging"), ChargeStatus::NotCharging);
    }

    #[test]
    fn unknown_status_string_is_handled_gracefully() {
        assert_eq!(parse_status("Whatever"), ChargeStatus::Unknown);
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn finds_and_reads_real_battery_if_present_on_this_machine() {
        match find_battery_dir() {
            Some(dir) => {
                println!("Found battery dir: {:?}", dir);
                let reading = read_battery(&dir).expect("should read battery if dir was found");
                println!("Reading: {:?}", reading);
                assert!(reading.percentage <= 100);
            }
            None => {
                println!("No battery present on this machine — treating as Unavailable, not a failure");
            }
        }
    }
}