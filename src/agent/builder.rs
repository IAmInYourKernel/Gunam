// src/agent/builder.rs

use crate::agent::config::{PollStrategy, SensorKind, Transport};
use crate::agent::agent::GunamAgent;

pub struct GunamBuilder {
    sensors: Vec<(SensorKind, PollStrategy)>,
    transport: Transport,
}

impl GunamBuilder {
    pub fn new() -> Self {
        Self {
            sensors: Vec::new(),
            transport: Transport::default(),
        }
    }

    pub fn cpu(mut self, strategy: PollStrategy) -> Self {
        self.sensors.push((SensorKind::Cpu, strategy));
        self
    }

    pub fn memory(mut self, strategy: PollStrategy) -> Self {
        self.sensors.push((SensorKind::Memory, strategy));
        self
    }

    pub fn battery(mut self, strategy: PollStrategy) -> Self {
        self.sensors.push((SensorKind::Battery, strategy));
        self
    }

    pub fn disk(mut self, strategy: PollStrategy) -> Self {
        self.sensors.push((SensorKind::Disk, strategy));
        self
    }

    pub fn network(mut self, strategy: PollStrategy) -> Self {
        self.sensors.push((SensorKind::Network, strategy));
        self
    }

    pub fn transport(mut self, transport: Transport) -> Self {
        self.transport = transport;
        self
    }

    pub fn build(self) -> Result<GunamAgent, String> {
        if self.sensors.is_empty() {
            return Err("no sensors configured — add at least one sensor before calling build()".to_string());
        }

        Ok(GunamAgent::new(self.sensors, self.transport))
    }
}



#[cfg(test)]
mod tests {
    use super::*;
    use crate::agent::config::{PollStrategy, Transport};
    use std::time::Duration;

    #[test]
    fn builder_creates_agent_with_single_sensor() {
        let agent = GunamBuilder::new()
            .cpu(PollStrategy::Constant)
            .build();

        println!("Build result: {:?}", agent.is_ok());
        assert!(agent.is_ok(), "should build with at least one sensor");
        println!("Agent built successfully");
    }

    #[test]
    fn builder_rejects_empty_config() {
        let agent = GunamBuilder::new().build();

        println!("Build result with no sensors: {:?}", agent.is_err());
        assert!(agent.is_err(), "should reject empty config");
        println!("Correctly rejected: {}", agent.unwrap_err());
    }

    #[test]
    fn builder_chains_multiple_sensors() {
        let agent = GunamBuilder::new()
            .cpu(PollStrategy::Interval(Duration::from_secs(5)))
            .battery(PollStrategy::OnChange { threshold: 1.0 })
            .memory(PollStrategy::OnDemand)
            .transport(Transport::None)
            .build();

        println!("Build result: {:?}", agent.is_ok());
        assert!(agent.is_ok());
        println!("Agent built with multiple sensors successfully");
    }

    #[test]
    fn agent_poll_runs_without_panic() {
        let  agent = GunamBuilder::new()
            .cpu(PollStrategy::Constant)
            .build()
            .unwrap();

        agent.poll();
        println!("poll() completed without panic");
        assert!(agent.is_running());
    }

    #[test]
    fn agent_shutdown_works() {
        let mut agent = GunamBuilder::new()
            .cpu(PollStrategy::Constant)
            .build()
            .unwrap();

        assert!(agent.is_running());
        agent.shutdown();
        assert!(!agent.is_running());
        println!("shutdown() correctly set running to false");
    }
}