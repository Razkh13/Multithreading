#include "locks.h"
#include <thread>

void SpinLock::lock() {
    while (flag_.test_and_set(std::memory_order_acquire)) {}
}
void SpinLock::unlock() {
    flag_.clear(std::memory_order_release);
}

void SpinWaitLock::lock() {
    bool expected = false;
    while (!locked_.compare_exchange_weak(expected, true, std::memory_order_acquire, std::memory_order_relaxed)) {
        expected = false;
        std::this_thread::yield();
    }
}
void SpinWaitLock::unlock() {
    locked_.store(false, std::memory_order_release);
}

void Monitor::lock() {
    std::unique_lock lk(m_);
    cv_.wait(lk, [&] { return !busy_; });
    busy_ = true;
}
void Monitor::unlock() {
    {
        std::lock_guard lk(m_);
        busy_ = false;
    }
    cv_.notify_one();
}

void SemaphoreLock::lock() {
    std::unique_lock lk(m_);
    cv_.wait(lk, [&] { return count_ > 0; });
    count_--;
}
void SemaphoreLock::unlock() {
    std::lock_guard lk(m_);
    count_++;
    cv_.notify_one();
}