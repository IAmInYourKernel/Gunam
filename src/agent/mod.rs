pub mod agent;
pub mod builder;
pub mod config;


pub use agent::GunamAgent;
pub use config::{PollStrategy,Transport,SensorKind};
pub use builder::GunamBuilder;

pub struct Gunam;

impl Gunam {
    pub fn builder() -> GunamBuilder {
        GunamBuilder::new()
    }
}
