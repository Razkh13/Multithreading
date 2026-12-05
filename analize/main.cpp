#include "bench.h"
#include "locks.h"
#include <iostream>
#include <iomanip>

int main() {
    std::cout << std::fixed << std::setprecision(3);

    std::mutex mutex;
    benchmarkLocked("std::mutex", mutex);

    SemaphoreLock semaphore;
    benchmarkLocked("Semaphore", semaphore);

    SpinLock spinLock;
    benchmarkLocked("SpinLock", spinLock);

    SpinWaitLock spinWait;
    benchmarkLocked("SpinWait", spinWait);

    Monitor monitor;
    benchmarkLocked("Monitor", monitor);

    benchmarkBarrier();

    return 0;
}