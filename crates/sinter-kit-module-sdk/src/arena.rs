//! Arena estática alineada a 16 bytes para instanciación `no_std` + `no_alloc`.

use core::cell::{Cell, UnsafeCell};
use core::mem::{align_of, size_of, MaybeUninit};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArenaError {
    OutOfMemory { requested: usize, remaining: usize },
    UnsupportedAlignment(usize),
}

/// Arena bump de capacidad fija (`N` bytes) y alineación de 16 bytes.
///
/// Usa interior mutability (`Cell` + `UnsafeCell`) para prestar múltiples
/// estados disjuntos a la vez; `reset(&mut self)` garantiza en compilación
/// que no quedan préstamos vivos.
#[repr(C, align(16))]
pub struct StaticArena<const N: usize> {
    buf: UnsafeCell<[MaybeUninit<u8>; N]>,
    cursor: Cell<usize>,
}

impl<const N: usize> Default for StaticArena<N> {
    fn default() -> Self {
        Self::new()
    }
}

impl<const N: usize> StaticArena<N> {
    #[must_use]
    pub const fn new() -> Self {
        Self {
            buf: UnsafeCell::new([MaybeUninit::uninit(); N]),
            cursor: Cell::new(0),
        }
    }

    #[must_use]
    pub const fn capacity_bytes(&self) -> usize {
        N
    }

    #[must_use]
    pub fn used_bytes(&self) -> usize {
        self.cursor.get()
    }

    #[must_use]
    pub fn remaining_bytes(&self) -> usize {
        N.saturating_sub(self.cursor.get())
    }

    /// Reinicia el cursor; `&mut self` asegura que no hay préstamos activos.
    pub fn reset(&mut self) {
        self.cursor.set(0);
    }

    /// Reserva un hueco alineado para `T` y lo inicializa in-place con `val`.
    #[allow(clippy::mut_from_ref)]
    pub fn place<T>(&self, val: T) -> Result<&mut T, ArenaError> {
        let align = align_of::<T>();
        let size = size_of::<T>();
        if align > 16 || !align.is_power_of_two() {
            return Err(ArenaError::UnsupportedAlignment(align));
        }

        let cursor = self.cursor.get();
        let base_ptr = self.buf.get().cast::<MaybeUninit<u8>>();
        let cur_addr = (base_ptr as usize) + cursor;
        let aligned_addr = (cur_addr + (align - 1)) & !(align - 1);
        let padding = aligned_addr - cur_addr;
        let total = padding.saturating_add(size);

        if total > self.remaining_bytes() {
            return Err(ArenaError::OutOfMemory {
                requested: total,
                remaining: self.remaining_bytes(),
            });
        }

        let start_offset = cursor + padding;
        self.cursor.set(cursor + total);

        // SAFETY: `start_offset + size <= N`, `aligned_addr` cumple la alineación
        // de `T`, `cursor` avanza monótonamente garantizando rangos disjuntos hasta
        // `reset(&mut self)`, y `val` se escribe antes de devolver `&mut T`.
        unsafe {
            let ptr = base_ptr.add(start_offset).cast::<T>();
            ptr.write(val);
            Ok(&mut *ptr)
        }
    }
}
