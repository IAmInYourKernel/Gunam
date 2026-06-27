use std::fo;
use std::io;

#[derive(Debug,Clone,Copy,Eq,PartialEq)]
pub struct CpuTimes{
    pub user: u64,
    pub nice: u64,
    pub system: u64,
    pub idle: u64,
    pub iowait: u64,
    pub softirq: u64,
    pub steal: u64,
}

impl CpyTimes {
    fn total(&self)->u64{
        self.user + self.nice + self.system + self.idle + self.iowait 
        + self.softirq + self.steal
    }

    fn busy(&self)-> u64{
        self.total() -self.idle
    }
}

pub fn read_cpu_times()-> Result<CpuTimes,io::Error>{
    let contents = fs::read_to_string("/proc/stat")?;

    let first_line = contents.
    lines().
    next().
    ok_or_else(||io::Error::new(io::ErrorKind::InvalidData, "/proc/stat was empty"))?;

     parse_cpu_line(first_line)
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "could not parse /proc/stat cpu line"))
}

pub fn parse_cpu_line(line:&str)-> Option<CpuTimes>{
    
}