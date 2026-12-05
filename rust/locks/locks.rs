use std::cell::UnsafeCell;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Condvar, Mutex};
use std::time::Instant;

pub struct Stopwatch {
    start: Instant,
}

impl Stopwatch {
    pub fn new() -> Self {
        Self { start: Instant::now() }
    }
    pub fn elapsed_ms(&self) -> f64 {
        self.start.elapsed().as_secs_f64() * 1000.0
    }
}

pub trait Lock {
    fn lock(&self);
    fn unlock(&self);
}

pub trait MutexLike<T> {
    fn with<R, F: FnOnce(&mut T) -> R>(&self, f: F) -> R;
}

impl<T> MutexLike<T> for Mutex<T> {
    fn with<R, F: FnOnce(&mut T) -> R>(&self, f: F) -> R {
        let mut g = self.lock().unwrap();
        f(&mut *g)
    }
}

pub struct Locked<T, L: Lock> {
    lock: L,
    data: UnsafeCell<T>,
}

unsafe impl<T: Send, L: Lock + Send> Send for Locked<T, L> {}
unsafe impl<T: Send, L: Lock + Send + Sync> Sync for Locked<T, L> {}

impl<T, L: Lock> Locked<T, L> {
    pub fn new(data: T, lock: L) -> Self {
        Self { lock, data: UnsafeCell::new(data) }
    }
}

struct UnlockOnDrop<'a, L: Lock>(&'a L);
impl<'a, L: Lock> Drop for UnlockOnDrop<'a, L> {
    fn drop(&mut self) {
        self.0.unlock();
    }
}

impl<T, L: Lock> MutexLike<T> for Locked<T, L> {
    fn with<R, F: FnOnce(&mut T) -> R>(&self, f: F) -> R {
        self.lock.lock();
        let _guard = UnlockOnDrop(&self.lock);
        f(unsafe { &mut *self.data.get() })
    }
}

pub struct SpinLock {
    flag: AtomicBool,
}
impl SpinLock {
    pub const fn new() -> Self {
        Self { flag: AtomicBool::new(false) }
    }
}
impl Lock for SpinLock {
    fn lock(&self) {
        while self
            .flag
            .compare_exchange_weak(false, true, Ordering::Acquire, Ordering::Relaxed)
            .is_err()
        {
            std::hint::spin_loop();
        }
    }
    fn unlock(&self) {
        self.flag.store(false, Ordering::Release);
    }
}

pub struct SpinWaitLock {
    flag: AtomicBool,
}
impl SpinWaitLock {
    pub const fn new() -> Self {
        Self { flag: AtomicBool::new(false) }
    }
}
impl Lock for SpinWaitLock {
    fn lock(&self) {
        loop {
            if !self.flag.swap(true, Ordering::Acquire) {
                return;
            }
            while self.flag.load(Ordering::Relaxed) {
                std::thread::yield_now();
            }
        }
    }
    fn unlock(&self) {
        self.flag.store(false, Ordering::Release);
    }
}

pub struct Monitor {
    busy: Mutex<bool>,
    cv: Condvar,
}
impl Monitor {
    pub fn new() -> Self {
        Self { busy: Mutex::new(false), cv: Condvar::new() }
    }
}
impl Lock for Monitor {
    fn lock(&self) {
        let mut b = self.busy.lock().unwrap();
        while *b {
            b = self.cv.wait(b).unwrap();
        }
        *b = true;
    }
    fn unlock(&self) {
        let mut b = self.busy.lock().unwrap();
        *b = false;
        drop(b);
        self.cv.notify_one();
    }
}

pub struct Semaphore {
    count: Mutex<usize>,
    cv: Condvar,
}
impl Semaphore {
    pub fn binary() -> Self {
        Self { count: Mutex::new(1), cv: Condvar::new() }
    }
}
impl Lock for Semaphore {
    fn lock(&self) {
        let mut c = self.count.lock().unwrap();
        while *c == 0 {
            c = self.cv.wait(c).unwrap();
        }
        *c -= 1;
    }
    fn unlock(&self) {
        let mut c = self.count.lock().unwrap();
        *c += 1;
        drop(c);
        self.cv.notify_one();
    }
}