use crate::agent::config::{PollStrategy, SensorKind, ThreadPolicy, Transport};

#[derive(Debug)]

pub struct GunamAgent {
sensors:Vec<(SensorKind,PollStrategy)>,
transport:Transport,
running:bool
}

impl GunamAgent {
    pub fn new (sensors:Vec<(SensorKind,PollStrategy)>,transport:Transport,)->Self{
        Self{
            sensors,
            transport,
            running:true
        }
    }
    pub fn poll(&self){

        for(kind,strategy) in &self.sensors{
 println!("Polling {:?} with strategy {:?}",kind,strategy)
        }
    }

    pub fn shutdown(&mut self){
self.running = false;

    }
    pub fn is_running (&self)-> bool{
self.running
    }
}