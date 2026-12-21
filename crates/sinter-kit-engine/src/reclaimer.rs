//! Hilo *reclaimer* lock-free: libera objetos retirados del hilo de audio
//! fuera del callback RT para evitar `free()`/destructores en tiempo real.
//!
//! Usa un anillo SPSC de punteros atómicos preasignado al construir el
//! `Reclaimer`. En el hilo de audio, [`ReclaimerHandle::retire`] solo hace
//! una escritura atómica `Release` (sin bloqueos ni asignaciones).

use std::ptr;
use std::sync::atomic::{AtomicBool, AtomicPtr, AtomicUsize, Ordering};
use std::sync::Arc;
use std::thread::{self, JoinHandle};
use std::time::Duration;

struct Ring<T> {
    slots: Box<[AtomicPtr<T>]>,
    head: AtomicUsize,
    tail: AtomicUsize,
    capacity: usize,
    shutdown: AtomicBool,
}

impl<T> Ring<T> {
    fn new(capacity: usize) -> Self {
        let cap = capacity.max(8).next_power_of_two();
        let slots = (0..cap)
            .map(|_| AtomicPtr::new(ptr::null_mut()))
            .collect::<Vec<_>>()
            .into_boxed_slice();
        Self {
            slots,
            head: AtomicUsize::new(0),
            tail: AtomicUsize::new(0),
            capacity: cap,
            shutdown: AtomicBool::new(false),
        }
    }

    fn try_push(&self, value: Box<T>) -> Result<(), Box<T>> {
        let tail = self.tail.load(Ordering::Relaxed);
        let head = self.head.load(Ordering::Acquire);
        if tail.wrapping_sub(head) >= self.capacity {
            return Err(value);
        }
        let idx = tail & (self.capacity - 1);
        let raw = Box::into_raw(value);
        self.slots[idx].store(raw, Ordering::Relaxed);
        self.tail.store(tail.wrapping_add(1), Ordering::Release);
        Ok(())
    }

    #[allow(unsafe_code)]
    fn drain_one(&self) -> bool {
        let head = self.head.load(Ordering::Relaxed);
        let tail = self.tail.load(Ordering::Acquire);
        if head == tail {
            return false;
        }
        let idx = head & (self.capacity - 1);
        let raw = self.slots[idx].swap(ptr::null_mut(), Ordering::Relaxed);
        self.head.store(head.wrapping_add(1), Ordering::Release);
        if !raw.is_null() {
            // SAFETY: `raw` proviene de `Box::into_raw` en `try_push`, se
            // transfiere exactamente una vez vía sincronización Acquire/Release
            // del anillo SPSC y se libera aquí en el hilo reclaimer.
            unsafe {
                drop(Box::from_raw(raw));
            }
        }
        true
    }
}

impl<T> Drop for Ring<T> {
    fn drop(&mut self) {
        while self.drain_one() {}
    }
}

/// Extremo productor usado desde el hilo de audio para retirar valores sin
/// ejecutar su `Drop` en tiempo real.
pub struct ReclaimerHandle<T: Send + 'static> {
    ring: Arc<Ring<T>>,
}

impl<T: Send + 'static> ReclaimerHandle<T> {
    /// Encola `value` para ser liberado en el hilo reclaimer.
    ///
    /// Lock-free y sin asignaciones. Si el anillo está lleno, devuelve `Err(value)`.
    #[inline]
    pub fn retire(&self, value: Box<T>) -> Result<(), Box<T>> {
        self.ring.try_push(value)
    }
}

/// Hilo en segundo plano que libera los valores retirados desde el hilo RT.
pub struct Reclaimer<T: Send + 'static> {
    ring: Arc<Ring<T>>,
    worker: Option<JoinHandle<()>>,
}

impl<T: Send + 'static> Reclaimer<T> {
    /// Arranca el hilo reclaimer con capacidad `capacity` (redondeada a potencia de 2).
    #[must_use]
    pub fn spawn(capacity: usize) -> (Self, ReclaimerHandle<T>) {
        let ring = Arc::new(Ring::new(capacity));
        let worker_ring = Arc::clone(&ring);
        let worker = thread::Builder::new()
            .name("sinter-reclaimer".into())
            .spawn(move || {
                while !worker_ring.shutdown.load(Ordering::Acquire) {
                    if !worker_ring.drain_one() {
                        thread::sleep(Duration::from_millis(2));
                    }
                }
                while worker_ring.drain_one() {}
            })
            .expect("spawn sinter-reclaimer");
        let handle = ReclaimerHandle {
            ring: Arc::clone(&ring),
        };
        (
            Self {
                ring,
                worker: Some(worker),
            },
            handle,
        )
    }
}

impl<T: Send + 'static> Drop for Reclaimer<T> {
    fn drop(&mut self) {
        self.ring.shutdown.store(true, Ordering::Release);
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct DropCounter(Arc<AtomicUsize>);
    impl Drop for DropCounter {
        fn drop(&mut self) {
            self.0.fetch_add(1, Ordering::Relaxed);
        }
    }

    #[test]
    fn retires_and_drops_on_background_thread() {
        let drops = Arc::new(AtomicUsize::new(0));
        let (reclaimer, handle) = Reclaimer::spawn(16);
        for _ in 0..8 {
            assert!(handle
                .retire(Box::new(DropCounter(Arc::clone(&drops))))
                .is_ok());
        }
        drop(reclaimer);
        assert_eq!(drops.load(Ordering::Relaxed), 8);
    }
}
