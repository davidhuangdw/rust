use crate::stack::{exchanger::Exchanger, lock_free_stack::LockFreeStack};
use crossbeam_epoch as epoch;
use rand::{RngExt, rng};

const DEFAULT_CAPACITY: usize = 8;

pub struct EliminationArray<T> {
    exchangers: Vec<Exchanger<T>>,
}

impl<T> EliminationArray<T> {
    pub fn new(capacity: usize) -> Self {
        assert!(capacity >= 1);
        Self {
            exchangers: (0..capacity).map(|_| Exchanger::new()).collect(),
        }
    }

    pub fn visit(&self, v: Option<T>) -> Result<Option<T>, Option<T>> {
        let idx = rng().random_range(0..self.exchangers.len());
        self.exchangers[idx].exchange(v)
    }
}

pub struct EliminationStack<T> {
    stack: LockFreeStack<T>,
    elim: EliminationArray<T>,
}

impl<T> EliminationStack<T> {
    pub fn new() -> Self {
        Self::with_capacity(DEFAULT_CAPACITY)
    }

    pub fn with_capacity(capacity: usize) -> Self {
        Self {
            stack: LockFreeStack::new(),
            elim: EliminationArray::new(capacity),
        }
    }

    pub fn push(&self, mut val: T) {
        let g = epoch::pin();
        loop {
            match self.stack.try_push(val, &g) {
                Ok(()) => return,
                Err(v) => val = v,
            }
            match self.elim.visit(Some(val)) {
                Ok(None) => return,
                Ok(Some(v)) | Err(Some(v)) => val = v,
                Err(None) => unreachable!(),
            }
        }
    }

    pub fn pop(&self) -> Option<T> {
        let g = epoch::pin();
        loop {
            if let Ok(res) = self.stack.try_pop(&g) {
                return res;
            }
            if let Ok(res) = self.elim.visit(None) {
                return res;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicUsize, Ordering};

    use super::*;

    #[test]
    fn lifo() {
        let s = EliminationStack::new();
        assert_eq!(s.pop(), None);
        for i in 0..5 {
            s.push(i);
        }
        for i in [4, 3, 2, 1, 0] {
            assert_eq!(s.pop(), Some(i));
        }
        assert_eq!(s.pop(), None);
    }

    #[test]
    fn concurrent_push_pop() {
        const P: usize = 4;
        const M: usize = 2000;
        let s = EliminationStack::with_capacity(4);
        let popped = AtomicUsize::new(0);
        std::thread::scope(|sc| {
            for t in 0..P {
                let s = &s;
                let popped = &popped;
                sc.spawn(move || {
                    for i in 0..M {
                        s.push(t * M + i);
                        if s.pop().is_some() {
                            popped.fetch_add(1, Ordering::Relaxed);
                        }
                    }
                });
            }
        });
        while s.pop().is_some() {
            popped.fetch_add(1, Ordering::Relaxed);
        }
        assert_eq!(popped.load(Ordering::Relaxed), P * M);
    }
}
