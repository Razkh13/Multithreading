#pragma once
#include <string>
#include <mutex>
#include "locks.h"

extern const int THREADS;
extern const int CHARS_PER_THREAD;

template <typename Locker>
double benchmarkLocked(const std::string& name, Locker& locker);

double benchmarkBarrier();