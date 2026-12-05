mod locks;

use locks::{Locked, Monitor, MutexLike, Semaphore, SpinLock, SpinWaitLock, Stopwatch};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Barrier, Mutex};
use std::thread;

const THREADS: usize = 8;
const CHARS_PER_THREAD: usize = 20_000;
const BARRIER_STEP: usize = 100;

fn fill_ascii(seed: u64, out: &mut Vec<char>) {
    let mut state = seed.wrapping_mul(0x9E37_79B9_7F4A_7C15);
    for _ in 0..CHARS_PER_THREAD {
        state = state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        let c = 32 + ((state >> 33) % 95) as u8;
        out.push(c as char);
    }
}

fn bench_locked<M: MutexLike<String> + Sync>(name: &str, mtx: &M) {
    let start = Barrier::new(THREADS);
    let sw = Stopwatch::new();

    thread::scope(|s| {
        for id in 0..THREADS {
            let start = &start;
            s.spawn(move || {
                let mut chars = Vec::with_capacity(CHARS_PER_THREAD);
                fill_ascii(id as u64 + 1, &mut chars);
                start.wait();

                for c in chars {
                    mtx.with(|s| s.push(c));
                }
            });
        }
    });

    let ms = sw.elapsed_ms();
    let len = mtx.with(|s| s.len());
    println!("{:<12} len  = {:>7}  time = {:>8.3} ms", name, len, ms);
}

fn bench_barrier() {
    let sync = Barrier::new(THREADS);
    let sum = AtomicU64::new(0);
    let sw = Stopwatch::new();

    thread::scope(|s| {
        for id in 0..THREADS {
            let sync = &sync;
            let sum = &sum;
            s.spawn(move || {
                let mut chars = Vec::with_capacity(CHARS_PER_THREAD);
                fill_ascii(id as u64 + 1, &mut chars);
                for (i, c) in chars.iter().enumerate() {
                    sum.fetch_add(*c as u64, Ordering::Relaxed);
                    if (i + 1) % BARRIER_STEP == 0 {
                        sync.wait();
                    }
                }
            });
        }
    });

    let ms = sw.elapsed_ms();
    println!(
        "{:<12} sum  = {:>7}  time = {:>8.3} ms",
        "Barrier",
        sum.load(Ordering::Relaxed),
        ms
    );
}

fn main() {
    println!("Threads: {THREADS}, chars/thread: {CHARS_PER_THREAD}\n");
    let cap = THREADS * CHARS_PER_THREAD;

    bench_locked("std::Mutex", &Mutex::new(String::with_capacity(cap)));
    bench_locked(
        "Semaphore",
        &Locked::new(String::with_capacity(cap), Semaphore::binary()),
    );
    bench_locked(
        "SpinLock",
        &Locked::new(String::with_capacity(cap), SpinLock::new()),
    );
    bench_locked(
        "SpinWait",
        &Locked::new(String::with_capacity(cap), SpinWaitLock::new()),
    );
    bench_locked(
        "Monitor",
        &Locked::new(String::with_capacity(cap), Monitor::new()),
    );
    bench_barrier();
}