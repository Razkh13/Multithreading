#pragma once
#include <atomic>
#include <vector>

struct Domino {
    int a;
    int b;
};

int get_domino_index(int a, int b, int max_pip);
std::vector<Domino> generate_data(int size, int max_pip, int miss_a1, int miss_b1, int miss_a2, int miss_b2);
void print_missing(const std::vector<std::atomic<bool>>& found, int max_pip);