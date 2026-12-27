#include <atomic>
#include <chrono>
#include <cstdint>
#include <cstdio>
#include <thread>

static std::atomic<int64_t> sink{0};

static void compute_chunk(int64_t start, int64_t count) {
    int64_t acc = 0;
    int64_t end = start + count;
    for (int64_t i = start; i < end; ++i) {
        int64_t v = (i * 3 + 7) ^ (i >> 2);
        acc += (v & 255);
    }
    sink.fetch_add(acc, std::memory_order_relaxed);
}

int main() {
    auto t0 = std::chrono::steady_clock::now();
    std::thread h0(compute_chunk, 0, 50000000);
    std::thread h1(compute_chunk, 50000000, 50000000);
    std::thread h2(compute_chunk, 100000000, 50000000);
    std::thread h3(compute_chunk, 150000000, 50000000);
    h0.join(); h1.join(); h2.join(); h3.join();
    auto t1 = std::chrono::steady_clock::now();
    double ms = std::chrono::duration<double, std::milli>(t1 - t0).count();
    std::printf("C++  4-thread parallel(200M ops) ms: %.3f (sink=%lld)\n", ms, (long long)sink.load());
    return 0;
}
