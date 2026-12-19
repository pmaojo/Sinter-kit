/// Static memory footprint and estimated resource cost of a module implementation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ResourceFootprint {
    /// Exact state size computed via `core::mem::size_of::<State>()`.
    pub state_bytes: usize,
    /// Exact state alignment computed via `core::mem::align_of::<State>()`.
    pub state_align: usize,
    /// Estimated Flash footprint in bytes (informative until measured on target).
    pub estimated_flash_bytes: u32,
    /// Estimated CPU cost in microseconds per 128-frame block (informative, not a hard guarantee).
    pub estimated_cpu_us: u32,
}

impl ResourceFootprint {
    /// Computes `state_bytes` and `state_align` directly from `T` at compile time.
    #[must_use]
    pub const fn for_state<T>(estimated_flash_bytes: u32, estimated_cpu_us: u32) -> Self {
        Self {
            state_bytes: core::mem::size_of::<T>(),
            state_align: core::mem::align_of::<T>(),
            estimated_flash_bytes,
            estimated_cpu_us,
        }
    }
}
