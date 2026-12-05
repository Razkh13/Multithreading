#pragma once
#include <atomic>
#include <condition_variable>
#include <mutex>

class SpinLock {
    std::atomic_flag flag_ = ATOMIC_FLAG_INIT;
public:
    void lock();
    void unlock();
};

class SpinWaitLock {
    std::atomic<bool> locked_{false};
public:
    void lock();
    void unlock();
};

class Monitor {
    std::mutex m_;
    std::condition_variable cv_;
    bool busy_ = false;
public:
    void lock();
    void unlock();
};

class SemaphoreLock {
    std::mutex m_;
    std::condition_variable cv_;
    int count_;
public:
    SemaphoreLock(int count = 1) : count_(count) {}
    void lock();
    void unlock();
};