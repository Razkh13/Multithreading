#include "domino.h"
#include <chrono>
#include <iostream>
#include <thread>
#include <vector>

using Clock = std::chrono::steady_clock;

void process_single_thread(const std::vector<Domino>& data, std::vector<std::atomic<bool>>& found, int max_pip) {
    for (const auto& d : data) {
        found[get_domino_index(d.a, d.b, max_pip)].store(true, std::memory_order_relaxed);
    }
}

void process_multi_thread(const std::vector<Domino>& data, std::vector<std::atomic<bool>>& found, int num_threads, int max_pip) {
    std::vector<std::thread> threads;
    size_t chunk_size = data.size() / num_threads;

    for (int t = 0; t < num_threads; ++t) {
        size_t start = t * chunk_size;
        size_t end = (t == num_threads - 1) ? data.size() : start + chunk_size;
        
        threads.emplace_back([&, start, end]() {
            for (size_t i = start; i < end; ++i) {
                found[get_domino_index(data[i].a, data[i].b, max_pip)].store(true, std::memory_order_relaxed);
            }
        });
    }
    for (auto& th : threads) th.join();
}

int main() {
    long long array_size_ll;
    int num_threads, max_pip;
    int m1_a, m1_b, m2_a, m2_b;
    std::cout << "Размер массива (до 500000000): ";
    std::cin >> array_size_ll;

    if (array_size_ll > 500'000'000 || array_size_ll <= 0) {
        std::cerr << "Ошибка: размер массива должен быть от 1 до 500 000 000.\n";
        return 1;
    }
    int array_size = (int)array_size_ll;

    std::cout << "Количество потоков (до 64): ";
    std::cin >> num_threads;
    if (num_threads <= 0 || num_threads > 64) {
        std::cerr << "Ошибка: некорректное число потоков.\n";
        return 1;
    }

    std::cout << "Максимальное значение на грани (от 0 до 9): ";
    std::cin >> max_pip;
    if (max_pip < 0 || max_pip > 9) {
        std::cerr << "Ошибка: максимальное значение от 0 до 9.\n";
        return 1;
    }

    std::cout << "Потерянная кость 1 (два числа через пробел): ";
    std::cin >> m1_a >> m1_b;
    std::cout << "Потерянная кость 2 (два числа через пробел): ";
    std::cin >> m2_a >> m2_b;

    std::cout << "\nГенерация данных.\n";
    std::vector<Domino> data = generate_data(array_size, max_pip, m1_a, m1_b, m2_a, m2_b);

    int total_dominoes = (max_pip + 1) * (max_pip + 1);
    
    std::vector<std::atomic<bool>> found1(total_dominoes);
    for (auto& f : found1) f.store(false);

    auto start1 = Clock::now();
    process_single_thread(data, found1, max_pip);
    auto end1 = Clock::now();
    double time1 = std::chrono::duration<double, std::milli>(end1 - start1).count();

    std::vector<std::atomic<bool>> found2(total_dominoes);
    for (auto& f : found2) f.store(false);

    auto start2 = Clock::now();
    process_multi_thread(data, found2, num_threads, max_pip);
    auto end2 = Clock::now();
    double time2 = std::chrono::duration<double, std::milli>(end2 - start2).count();

    std::cout << "\nВремя (1 поток):        " << time1 << " ms\n";
    std::cout << "Время (" << num_threads << " потоков): " << time2 << " ms\n";
    std::cout << "Ускорение:              " << (time1 / time2) << "x\n\n";

    print_missing(found2, max_pip);
    return 0;
}