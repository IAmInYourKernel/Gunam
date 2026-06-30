use std::fs;
use std::io;

#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub struct MemoryReading {
    pub total_kb: u64,
    pub free_kb: u64,
    pub available_kb: u64,
    pub swap_total_kb: u64,
    pub swap_free_kb: u64,
}

impl MemoryReading {
    pub fn used_kb(&self) -> u64 {
        self.total_kb.saturating_sub(self.available_kb)
    }

    pub fn swap_used_kb(&self) -> u64 {
        self.swap_total_kb.saturating_sub(self.swap_free_kb)
    }

    pub fn used_percent(&self) -> f64 {
        if self.total_kb == 0 {
            return 0.0;
        }
        (self.used_kb() as f64 / self.total_kb as f64) * 100.0
    }
}

pub fn read_memory() -> Result<MemoryReading, io::Error> {
    let contents = fs::read_to_string("/proc/meminfo")?;
    parse_meminfo(&contents)
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "could not parse /proc/meminfo"))
}

pub fn parse_meminfo(contents: &str) -> Option<MemoryReading> {
    let mut total_kb = None;
    let mut free_kb = None;
    let mut available_kb = None;
    let mut swap_total_kb = None;
    let mut swap_free_kb = None;

    for line in contents.lines() {
        let mut parts = line.split_whitespace();
        let key = parts.next()?;
        let value: u64 = match parts.next() {
            Some(v) => v.parse().ok()?,
            None => continue,
        };

        match key {
            "MemTotal:" => total_kb = Some(value),
            "MemFree:" => free_kb = Some(value),
            "MemAvailable:" => available_kb = Some(value),
            "SwapTotal:" => swap_total_kb = Some(value),
            "SwapFree:" => swap_free_kb = Some(value),
            _ => {}
        }
    }

    Some(MemoryReading {
        total_kb: total_kb?,
        free_kb: free_kb?,
        // Fall back to free_kb if MemAvailable isn't present (older kernels)
        available_kb: available_kb.unwrap_or(free_kb?),
        swap_total_kb: swap_total_kb.unwrap_or(0),
        swap_free_kb: swap_free_kb.unwrap_or(0),
    })
}



#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = "\
MemTotal:       16384000 kB
MemFree:         2048000 kB
MemAvailable:    8192000 kB
SwapTotal:       2097152 kB
SwapFree:        1048576 kB
Cached:          3000000 kB
";

    #[test]
    fn parses_well_formed_meminfo() {
        println!("Input meminfo:\n{}", SAMPLE);

        let parsed = parse_meminfo(SAMPLE).expect("should parse");
        println!("Parsed: {:?}", parsed);

        assert_eq!(parsed.total_kb, 16384000);
        assert_eq!(parsed.available_kb, 8192000);
        assert_eq!(parsed.swap_total_kb, 2097152);
        assert_eq!(parsed.swap_free_kb, 1048576);

        println!("All field checks passed");
    }

    #[test]
    fn computes_used_and_swap_used_correctly() {
        let parsed = parse_meminfo(SAMPLE).expect("should parse");
        println!("Parsed: {:?}", parsed);

        let expected_used = 16384000 - 8192000;
        let expected_swap_used = 2097152 - 1048576;

        println!("used_kb() = {}, expected = {}", parsed.used_kb(), expected_used);
        println!("swap_used_kb() = {}, expected = {}", parsed.swap_used_kb(), expected_swap_used);
        println!("used_percent() = {:.2}%", parsed.used_percent());

        assert_eq!(parsed.used_kb(), expected_used);
        assert_eq!(parsed.swap_used_kb(), expected_swap_used);
    }

    #[test]
    fn falls_back_to_memfree_when_memavailable_missing() {
        let line = "MemTotal:       16384000 kB\nMemFree:         2048000 kB\n";
        println!("Input meminfo (no MemAvailable line):\n{}", line);

        let parsed = parse_meminfo(line).expect("should parse");
        println!("Parsed: {:?}", parsed);
        println!("available_kb fell back to MemFree value: {}", parsed.available_kb);

        assert_eq!(parsed.available_kb, 2048000);
    }

    #[test]
    fn rejects_garbage() {
        let input = "not meminfo at all";
        println!("Input: {:?}", input);

        let result = parse_meminfo(input);
        println!("Parse result: {:?}", result);

        assert!(result.is_none());
        println!("Correctly rejected garbage input");
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn reads_real_meminfo_on_this_machine() {
        println!("Reading real /proc/meminfo from this machine...");

        let reading = read_memory().expect("should read /proc/meminfo");
        println!("Reading: {:?}", reading);
        println!("Used: {} kB ({:.2}%)", reading.used_kb(), reading.used_percent());
        println!("Swap used: {} kB", reading.swap_used_kb());

        assert!(reading.total_kb > 0, "a real machine should report nonzero total memory");
        println!("Confirmed: real machine has nonzero total memory");
    }
}