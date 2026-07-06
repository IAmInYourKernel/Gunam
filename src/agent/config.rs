// src/agent/config.rs

use std::time::Duration;

#[derive(Debug, Clone)]
pub enum PollStrategy {
    Constant,
    Interval(Duration),
    OnChange { threshold: f64 },
    OnDemand,
}

#[derive(Debug, Clone, PartialEq)]
pub enum SensorKind {
    Cpu,
    Memory,
    Disk,
    Battery,
    Network,
}

#[derive(Debug, Clone)]
pub enum Transport {
    None,
    Tcp { endpoint: String },
    Mqtt { broker: String, topic: String },
}

impl Default for Transport {
    fn default() -> Self {
        Transport::None
    }
}