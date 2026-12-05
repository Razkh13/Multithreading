#include "stopwatch.h"

Stopwatch::Stopwatch() : start_(Clock::now()) {}

void Stopwatch::reset() {
    start_ = Clock::now();
}

double Stopwatch::elapsedMs() const {
    return std::chrono::duration<double, std::milli>(
               Clock::now() - start_).count();
}