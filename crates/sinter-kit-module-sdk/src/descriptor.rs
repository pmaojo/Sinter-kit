use crate::params::ParamDescriptor;
use crate::ports::PortDescriptor;
use crate::resources::ResourceFootprint;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModuleRole {
    EventProcessor,
    AudioGenerator,
    AudioEffect,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ModuleDescriptor {
    pub id: &'static str,
    pub name: &'static str,
    pub version: &'static str,
    pub role: ModuleRole,
    pub ports: &'static [PortDescriptor],
    pub params: &'static [ParamDescriptor],
    pub footprint: ResourceFootprint,
}
