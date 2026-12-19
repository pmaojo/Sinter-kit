#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PortDirection {
    Input,
    Output,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SignalKind {
    Audio,
    Midi,
    Control,
    Modulation,
    DomainEvent,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PortDescriptor {
    pub id: &'static str,
    pub label: &'static str,
    pub direction: PortDirection,
    pub signal: SignalKind,
    pub channels: u8,
}
