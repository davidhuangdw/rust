use crossbeam_epoch::{self as epoch, Atomic, Guard, Owned, Shared};
use std::{
    cell::UnsafeCell,
    hint::spin_loop,
    sync::atomic::Ordering::{Acquire, Relaxed, Release},
};

const EMPTY: usize = 0;
const WAITING: usize = 1;
const BUSY: usize = 2;

const SPINS: usize = 64;

struct Slot<T> {
    is_push: bool,
    val: UnsafeCell<Option<T>>,
}
unsafe impl<T: Send> Sync for Slot<T> {}

fn take_slot<T>(ptr: Shared<'_, Slot<T>>, g: &Guard) -> Option<T> {
    let v = unsafe { (*ptr.deref().val.get()).take() };
    unsafe { g.defer_destroy(ptr) };
    v
}

pub struct Exchanger<T> {
    st: Atomic<Slot<T>>,
}

impl<T> Exchanger<T> {
    pub fn new() -> Self {
        Self { st: Atomic::null() }
    }

    pub fn exchange(&self, v: Option<T>) -> Result<Option<T>, Option<T>> {
        let g = epoch::pin();
        let is_push = v.is_some();
        let mut me = Owned::new(Slot {
            is_push,
            val: UnsafeCell::new(v),
        });

        for _ in 0..SPINS {
            let cur = self.st.load(Acquire, &g);
            match cur.tag() {
                EMPTY => {
                    me = me.with_tag(WAITING);
                    match self.st.compare_exchange(cur, me, Release, Relaxed, &g) {
                        Err(e) => me = e.new,
                        Ok(cur) => {
                            let mut busy = None;
                            for _ in 0..SPINS {
                                let now = self.st.load(Acquire, &g);
                                if now.tag() != WAITING {
                                    busy = Some(now);
                                    break;
                                }
                                spin_loop();
                            }
                            if busy.is_none() {
                                match self.st.compare_exchange(
                                    cur,
                                    Shared::null(),
                                    Relaxed,
                                    Acquire,
                                    &g,
                                ) {
                                    Ok(_) => return Err(take_slot(cur, &g)),
                                    Err(e) => busy = Some(e.current),
                                }
                            }
                            self.st.store(Shared::null(), Release);
                            return Ok(take_slot(busy.unwrap(), &g));
                        }
                    }
                }
                WAITING => {
                    if unsafe { cur.deref() }.is_push == is_push {
                        break;
                    }
                    me = me.with_tag(BUSY);
                    match self.st.compare_exchange(cur, me, Release, Acquire, &g) {
                        Err(e) => me = e.new,
                        Ok(_) => return Ok(take_slot(cur, &g)),
                    }
                }
                BUSY => continue,
                _ => unreachable!(),
            }
            spin_loop();
        }
        Err(me.into_box().val.into_inner())
    }
}

impl<T> Drop for Exchanger<T> {
    fn drop(&mut self) {
        let g = epoch::pin();
        let p = self.st.load(Relaxed, &g);
        if !p.is_null() {
            unsafe { drop(p.into_owned()) };
        }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicUsize, Ordering};

    use super::*;

    #[test]
    fn timeout_returns_original() {
        let ex = Exchanger::new();
        assert_eq!(ex.exchange(Some(42)), Err(Some(42)));
        assert_eq!(ex.exchange(None), Err(None));
    }

    #[test]
    fn concurrent_exchange_conservation() {
        const P: usize = 4;
        const M: usize = 200;
        let ex = Exchanger::new();
        let sum = AtomicUsize::new(0);
        let want: usize = (0..P * M).sum();

        std::thread::scope(|sc| {
            for t in 0..P {
                let ex = &ex;
                sc.spawn(move || {
                    for i in 0..M {
                        let mut v = Some(t * M + i);
                        while let Err(ret) = ex.exchange(v) {
                            v = ret;
                        }
                    }
                });
                let sum = &sum;
                sc.spawn(move || {
                    for _ in 0..M {
                        loop {
                            if let Ok(Some(v)) = ex.exchange(None) {
                                sum.fetch_add(v, Ordering::Relaxed);
                                break;
                            }
                        }
                    }
                });
            }
        });
        assert_eq!(sum.load(Ordering::Relaxed), want);
    }
}
