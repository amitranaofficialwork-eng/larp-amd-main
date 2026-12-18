//! Protected by the pieces table mutex. A submission can drain ready copies
//! while another producer is still creating or writing its upload buffer.
use crate::host::CopyUp;

pub(super) struct Pending<R> {
    copies: Vec<CopyUp<R>>,
    preparing: u64,
    queued: u64,
}

impl<R> Default for Pending<R> {
    fn default() -> Self {
        Self {
            copies: Vec::new(),
            preparing: 0,
            queued: 0,
        }
    }
}

impl<R> Pending<R> {
    pub(super) fn bytes(&self) -> u64 {
        self.preparing + self.queued
    }

    pub(super) fn busy(&self, len: u64) -> bool {
        let bytes = self.bytes();
        // A single oversized request may proceed on an empty queue.
        bytes != 0 && len > super::MOST.saturating_sub(bytes)
    }

    pub(super) fn reserve(&mut self, len: u64) {
        self.preparing += len;
    }

    pub(super) fn cancel(&mut self, len: u64) {
        debug_assert!(len <= self.preparing);
        self.preparing -= len;
    }

    pub(super) fn publish(&mut self, copy: CopyUp<R>) {
        self.cancel(copy.len);
        self.queued += copy.len;
        self.copies.push(copy);
    }

    pub(super) fn drain(&mut self) -> Vec<CopyUp<R>> {
        self.queued = 0;
        std::mem::take(&mut self.copies)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::host::CopyClass;
    use crate::pieces::MOST;
    use std::sync::Mutex;

    fn copy(id: u64, len: u64) -> CopyUp<u64> {
        CopyUp {
            class: CopyClass::Pieces,
            from: id,
            to: id,
            at: 0,
            offset: 0,
            len,
        }
    }

    #[test]
    fn drain_keeps_unpublished_reservations_and_cancellation_is_local() {
        let mut pending = Pending::default();
        pending.reserve(32);
        pending.reserve(64);
        pending.publish(copy(1, 64));
        assert_eq!(pending.drain()[0].from, 1);
        assert_eq!(pending.bytes(), 32);
        assert!(pending.drain().is_empty());
        assert!(pending.busy(MOST));
        assert!(!pending.busy(MOST - 32));
        pending.reserve(16);
        pending.publish(copy(2, 16));
        pending.cancel(32);
        assert_eq!(pending.bytes(), 16);
        assert_eq!(pending.drain()[0].from, 2);
        assert!(!pending.busy(MOST + 1));
        pending.reserve(MOST + 1);
        assert!(pending.busy(1));
        pending.cancel(MOST + 1);
        assert_eq!(pending.bytes(), 0);
    }

    #[test]
    fn concurrent_drains_preserve_publication_order_and_bytes() {
        let queue = Mutex::new((Pending::default(), 0u64));
        let mut received = Vec::new();
        std::thread::scope(|scope| {
            let workers: Vec<_> = (0..6)
                .map(|worker| {
                    scope.spawn({
                        let queue = &queue;
                        move || {
                            for i in 0..1024 {
                                let len = 256 * (worker + 1);
                                queue.lock().unwrap().0.reserve(len);
                                std::thread::yield_now();
                                let mut state = queue.lock().unwrap();
                                if i % 4 == 0 {
                                    state.0.cancel(len);
                                } else {
                                    let id = state.1;
                                    state.0.publish(copy(id, len));
                                    state.1 += 1;
                                }
                            }
                        }
                    })
                })
                .collect();
            while workers.iter().any(|w| !w.is_finished()) {
                let copies = queue.lock().unwrap().0.drain();
                received.extend(copies);
                std::thread::yield_now();
            }
        });
        let (mut pending, published) = queue.into_inner().unwrap();
        received.extend(pending.drain());
        assert_eq!(published, 6 * 768);
        assert_eq!(received.len() as u64, published);
        assert!(received.iter().enumerate().all(|(i, c)| c.from == i as u64));
        assert_eq!(pending.bytes(), 0);
    }
}
