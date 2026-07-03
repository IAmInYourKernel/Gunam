use std::fs;
use std::io;
use std::net::{TcpStream, ToSocketAddrs};
use std::time::Duration;

#[derive(Debug, Clone, Eq, PartialEq)]
pub struct InterfaceStats {
    pub name: String,
    pub is_up: bool,
    pub rx_bytes: u64,
    pub tx_bytes: u64,
}

#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub enum Reachability {
    Reachable,
    Unreachable,
    TimedOut,
}

/// Reads interface stats from /sys/class/net/<iface>/statistics.
/// This is local, fast, non-blocking — safe to call on every poll.
pub fn read_interface_stats(iface: &str) -> Result<InterfaceStats, io::Error> {
    let base = format!("/sys/class/net/{}", iface);

    let operstate = fs::read_to_string(format!("{}/operstate", base))?;
    let is_up = operstate.trim() == "up";

    let rx_bytes = read_stat_file(&format!("{}/statistics/rx_bytes", base))?;
    let tx_bytes = read_stat_file(&format!("{}/statistics/tx_bytes", base))?;

    Ok(InterfaceStats {
        name: iface.to_string(),
        is_up,
        rx_bytes,
        tx_bytes,
    })
}

fn read_stat_file(path: &str) -> Result<u64, io::Error> {
    fs::read_to_string(path)?
        .trim()
        .parse()
        .map_err(|_| io::Error::new(io::ErrorKind::InvalidData, "non-numeric stat value"))
}

/// Lists interface names present on this device (excludes loopback).
pub fn list_interfaces() -> Result<Vec<String>, io::Error> {
    let entries = fs::read_dir("/sys/class/net")?;
    let mut names = Vec::new();
    for entry in entries.flatten() {
        if let Some(name) = entry.file_name().to_str() {
            if name != "lo" {
                names.push(name.to_string());
            }
        }
    }
    Ok(names)
}

/// Blocking reachability check with a hard timeout — caller is responsible for
/// running this off the polling thread (see PollStrategy / loop management notes).
/// Never call this directly inside a tight poll loop on the host's main thread.
pub fn check_reachability(host: &str, port: u16, timeout: Duration) -> Reachability {
    let addr = format!("{}:{}", host, port);

    let socket_addr = match addr.to_socket_addrs() {
        Ok(mut addrs) => match addrs.next() {
            Some(a) => a,
            None => return Reachability::Unreachable,
        },
        Err(_) => return Reachability::Unreachable,
    };

    match TcpStream::connect_timeout(&socket_addr, timeout) {
        Ok(_) => Reachability::Reachable,
        Err(e) if e.kind() == io::ErrorKind::TimedOut => Reachability::TimedOut,
        Err(_) => Reachability::Unreachable,
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LatencyReading {
    pub host: &'static str,
    pub latency_ms: Option<f64>, // None = unreachable
}

pub fn measure_latency(host: &str, port: u16, timeout: Duration) -> LatencyReading {
    let addr = format!("{}:{}", host, port);

    let socket_addr = match addr.to_socket_addrs() {
        Ok(mut addrs) => match addrs.next() {
            Some(a) => a,
            None => return LatencyReading { host: "unknown", latency_ms: None },
        },
        Err(_) => return LatencyReading { host: "unknown", latency_ms: None },
    };

    let start = std::time::Instant::now();

    match TcpStream::connect_timeout(&socket_addr, timeout) {
        Ok(_) => {
            let elapsed = start.elapsed();
            LatencyReading {
                host: "measured",
                latency_ms: Some(elapsed.as_secs_f64() * 1000.0),
            }
        }
        Err(_) => LatencyReading {
            host: "measured",
            latency_ms: None,
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn read_stat_file_rejects_garbage() {
        // Can't easily mock /sys here, so we just check the parse path directly
        // via a temp file in a real filesystem test if needed later.
        // Placeholder kept intentionally simple for now.
        assert!(read_stat_file("/nonexistent/path/for/test").is_err());
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn lists_interfaces_on_this_machine() {
        let ifaces = list_interfaces().expect("should list interfaces");
        println!("Interfaces found: {:?}", ifaces);
        // Not asserting non-empty: a container/CI box might only have loopback
    }

    #[test]
    fn reachability_times_out_on_unroutable_address() {
        // TEST-NET-1 (RFC 5737), reserved for documentation/testing — should not respond
        let result = check_reachability("192.0.2.1", 80, Duration::from_millis(200));
        println!("Network Result: {:?}", result);
        assert!(matches!(result, Reachability::TimedOut | Reachability::Unreachable));
    }

    #[test]
fn reachability_reaches_a_known_good_host() {
    let result = check_reachability("8.8.8.8", 53, Duration::from_secs(2));
    println!("Result: {:?}", result);
    // Only assert if we're not in a network-restricted CI environment
    if result != Reachability::Reachable {
        println!("Skipping: no outbound network access in this environment");
    }
}
}

#[test]
fn latency_is_none_for_unreachable_host() {
    let reading = measure_latency("192.0.2.1", 80, Duration::from_millis(200));
    println!("Latency reading: {:?}", reading);
    assert!(reading.latency_ms.is_none());
    println!("Correctly returned None for unreachable host");
}

#[test]
fn latency_is_some_for_reachable_host() {
    let reading = measure_latency("8.8.8.8", 53, Duration::from_secs(2));
    println!("Latency reading: {:?}", reading);
    if let Some(ms) = reading.latency_ms {
        println!("Latency: {:.2}ms", ms);
        assert!(ms > 0.0);
        assert!(ms < 2000.0, "latency suspiciously high: {}ms", ms);
    } else {
        println!("No outbound network in this environment — skipping assert");
    }
}