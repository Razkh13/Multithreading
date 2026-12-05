#include "bench.h"
#include "stopwatch.h"
#include <iostream>
#include <iomanip>
#include <random>
#include <thread>
#include <vector>
#include <atomic>

const int THREADS = 8;
const int CHARS_PER_THREAD = 20000;

template <typename Locker>
double benchmarkLocked(const std::string& name, Locker& locker) {
    std::string shared;
    shared.reserve(THREADS * CHARS_PER_THREAD);
    std::atomic<int> ready{0};

    auto worker = [&](int id) {
        std::mt19937 rng(12345u + id);
        std::uniform_int_distribution<int> dist(32, 126);
        
        ready.fetch_add(1);
        while(ready.load() < THREADS) std::this_thread::yield(); 

        for (int i = 0; i < CHARS_PER_THREAD; ++i) {
            char c = static_cast<char>(dist(rng));
            locker.lock();
            shared.push_back(c);
            locker.unlock();
        }
    };

    Stopwatch sw;
    {
        std::vector<std::thread> threads;
        threads.reserve(THREADS);
        for (int i = 0; i < THREADS; ++i) threads.emplace_back(worker, i);
        for (auto& t : threads) t.join();
    }
    double ms = sw.elapsedMs();

    std::cout << std::left << std::setw(14) << name
              << " size = " << shared.size()
              << "  time = " << ms << " ms\n";
    return ms;
}

template double benchmarkLocked<std::mutex>(const std::string&, std::mutex&);
template double benchmarkLocked<SemaphoreLock>(const std::string&, SemaphoreLock&);
template double benchmarkLocked<SpinLock>(const std::string&, SpinLock&);
template double benchmarkLocked<SpinWaitLock>(const std::string&, SpinWaitLock&);
template double benchmarkLocked<Monitor>(const std::string&, Monitor&);

double benchmarkBarrier() {
    const int STEP = 100;
    std::atomic<int> sync_count{0};
    std::atomic<long long> sum{0};

    auto worker = [&](int id) {
        std::mt19937 rng(12345u + id);
        std::uniform_int_distribution<int> dist(32, 126);

        for (int i = 0; i < CHARS_PER_THREAD; ++i) {
            char c = static_cast<char>(dist(rng));
            sum.fetch_add(static_cast<unsigned char>(c), std::memory_order_relaxed);
            
            if ((i + 1) % STEP == 0) {
                sync_count.fetch_add(1);
                while (sync_count.load() < (i + 1) / STEP * THREADS) {
                    std::this_thread::yield();
                }
            }
        }
    };

    Stopwatch sw;
    {
        std::vector<std::thread> threads;
        threads.reserve(THREADS);
        for (int i = 0; i < THREADS; ++i) threads.emplace_back(worker, i);
        for (auto& t : threads) t.join();
    }
    double ms = sw.elapsedMs();

    std::cout << std::left << std::setw(14) << "Barrier(Sim)"
              << " sum  = " << sum.load()
              << "  time = " << ms << " ms\n";
    return ms;
}