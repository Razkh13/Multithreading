#include "domino.h"
#include <iostream>
#include <random>

int get_domino_index(int a, int b, int max_pip) {
    if (a > b) std::swap(a, b);
    return a * (max_pip + 1) + b;
}

std::vector<Domino> generate_data(int size, int max_pip, int miss_a1, int miss_b1, int miss_a2, int miss_b2) {
    std::vector<Domino> data;
    data.reserve(size);
    std::mt19937 rng(42);
    std::uniform_int_distribution<int> dist(0, max_pip);

    while (data.size() < static_cast<size_t>(size)) {
        int a = dist(rng);
        int b = dist(rng);
        if ((a == miss_a1 && b == miss_b1) || (a == miss_b1 && b == miss_a1)) continue;
        if ((a == miss_a2 && b == miss_b2) || (a == miss_b2 && b == miss_a2)) continue;
        data.push_back({a, b});
    }
    return data;
}

void print_missing(const std::vector<std::atomic<bool>>& found, int max_pip) {
    std::cout << "Недостающие кости домино: ";
    bool any_missing = false;
    for (int i = 0; i <= max_pip; ++i) {
        for (int j = i; j <= max_pip; ++j) {
            if (!found[i * (max_pip + 1) + j].load()) {
                std::cout << "[" << i << "|" << j << "] ";
                any_missing = true;
            }
        }
    }
    if (!any_missing) std::cout << "Нет, набор полный!";
    std::cout << "\n";
}