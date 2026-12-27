#include <chrono>
#include <cstdint>
#include <iostream>

struct Accumulator {
    int64_t total;
    void add_step(int64_t x) {
        total += (x * 3 + 7) % 97;
    }
};

static int64_t mix_val(int64_t x, int64_t k = 13) {
    return (x ^ k) + (x & 31);
}

int main() {
    Accumulator acc{0};
    auto t0 = std::chrono::steady_clock::now();
    for (int64_t i = 0; i < 100000000; ++i) {
        acc.add_step(mix_val(i));
    }
    auto t1 = std::chrono::steady_clock::now();
    double ms = std::chrono::duration<double, std::milli>(t1 - t0).count();
    std::cout << "[Clang++ -O3 fn_call+method 100M] sum=" << acc.total << " time=" << ms << " ms\n";
    return 0;
}
