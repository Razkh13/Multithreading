#pragma once
#include <chrono>

class Stopwatch {
public:
    using Clock = std::chrono::steady_clock;

    Stopwatch();
    void reset();
    double elapsedMs() const;

private:
    Clock::time_point start_;
};