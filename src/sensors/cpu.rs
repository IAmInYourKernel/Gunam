use std::fs;
use std::io;

#[derive(Debug, Clone, Copy, Eq, PartialEq)]
pub struct CpuTimes {
    pub user: u64,
    pub nice: u64,
    pub system: u64,
    pub idle: u64,
    pub iowait: u64,
    pub irq: u64,
    pub softirq: u64,
    pub steal: u64,
}

impl CpuTimes {
    fn total(&self) -> u64 {
        self.user + self.nice + self.system + self.idle
            + self.iowait + self.irq + self.softirq + self.steal
    }

  fn busy(&self) -> u64 {
    self.total() - self.idle - self.iowait
}
}

pub fn read_cpu_times() -> Result<CpuTimes, io::Error> {
    let contents = fs::read_to_string("/proc/stat")?;

    let first_line = contents
        .lines()
        .next()
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "/proc/stat was empty"))?;

    parse_cpu_line(first_line)
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "could not parse /proc/stat cpu line"))
}

pub fn parse_cpu_line(line: &str) -> Option<CpuTimes> {
    let mut fields = line.split_whitespace();

    if fields.next()? != "cpu" {
        return None;
    }

    let mut next_u64 = || fields.next()?.parse::<u64>().ok();

    Some(CpuTimes {
        user: next_u64()?,
        nice: next_u64()?,
        system: next_u64()?,
        idle: next_u64()?,
        iowait: next_u64()?,
        irq: next_u64()?,
        softirq: next_u64()?,
        steal: next_u64()?,
    })
}

pub fn cpu_usage_percent(prev: CpuTimes, curr: CpuTimes) -> f64 {
    let total_delta = curr.total().saturating_sub(prev.total());
    if total_delta == 0 {
        return 0.0;
    }

    let busy_delta = curr.busy().saturating_sub(prev.busy());
    (busy_delta as f64 / total_delta as f64) * 100.0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_a_well_formed_cpu_line() {
        let line = "cpu  10132153 290696 3084719 46828483 16683 0 25195 0 0 0";
        println!("Input line: {}", line);

        let parsed = parse_cpu_line(line).expect("should parse");
        println!("Parsed: {:?}", parsed);

        assert_eq!(parsed.user, 10132153);
        assert_eq!(parsed.idle, 46828483);
        assert_eq!(parsed.steal, 0);
        println!("All field checks passed");
    }

    #[test]
    fn rejects_a_per_core_line() {
        let line = "cpu0 1000 200 300 4000 0 0 0 0";
        println!("Input line: {}", line);

        let result = parse_cpu_line(line);
        println!("Parse result: {:?}", result);

        assert!(result.is_none());
        println!("Correctly rejected per-core line");
    }

    #[test]
    fn rejects_garbage() {
        let line = "not a cpu line at all";
        println!("Input line: {}", line);

        let result = parse_cpu_line(line);
        println!("Parse result: {:?}", result);

        assert!(result.is_none());
        println!("Correctly rejected garbage input");
    }

    #[test]
    fn usage_percent_is_zero_when_all_idle() {
        let prev = CpuTimes { user: 0, nice: 0, system: 0, idle: 1000, iowait: 0, irq: 0, softirq: 0, steal: 0 };
        let curr = CpuTimes { user: 0, nice: 0, system: 0, idle: 2000, iowait: 0, irq: 0, softirq: 0, steal: 0 };
        println!("prev: {:?}", prev);
        println!("curr: {:?}", curr);

        let usage = cpu_usage_percent(prev, curr);
        println!("Computed usage: {}%", usage);

        assert_eq!(usage, 0.0);
    }

    #[test]
    fn usage_percent_is_correct_for_known_delta() {
        // total grows by 1000, busy (non-idle) grows by 500 -> 50%
        let prev = CpuTimes { user: 500, nice: 0, system: 0, idle: 500, iowait: 0, irq: 0, softirq: 0, steal: 0 };
        let curr = CpuTimes { user: 1000, nice: 0, system: 0, idle: 1000, iowait: 0, irq: 0, softirq: 0, steal: 0 };
        println!("prev: {:?}", prev);
        println!("curr: {:?}", curr);
        println!("Expected: total grew by 1000, busy grew by 500 -> 50%");

        let usage = cpu_usage_percent(prev, curr);
        println!("Computed usage: {}%", usage);

        assert_eq!(usage, 50.0);
    }

    #[test]
    fn reads_real_proc_stat_on_this_machine() {
        println!("Reading real /proc/stat from this machine...");

        let times = read_cpu_times().expect("should read /proc/stat successfully");
        println!("Read CpuTimes: {:?}", times);
        println!("Total accumulated jiffies: {}", times.total());
        println!("Busy (non-idle) jiffies: {}", times.busy());

        assert!(times.total() > 0, "a real machine should have nonzero accumulated CPU time");
        println!("Confirmed: real machine has nonzero CPU time accumulated");
    }
}