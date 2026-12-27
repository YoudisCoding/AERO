#include <chrono>
#include <cstdint>
#include <cstdio>
#include <vector>

static int64_t fib_rec(int64_t n) {
    if (n <= 1) return n;
    return fib_rec(n - 1) + fib_rec(n - 2);
}

static int64_t bench_loop_math(int64_t n) {
    int64_t acc = 0;
    for (int64_t i = 0; i < n; ++i) {
        int64_t v = (i * 3 + 7) ^ (i >> 2);
        acc += (v & 255);
    }
    return acc;
}

static int64_t bench_array_sum(int64_t len, int64_t rounds) {
    std::vector<int64_t> arr(static_cast<size_t>(len), 0);
    for (int64_t i = 0; i < len; ++i) {
        arr[static_cast<size_t>(i)] = (i * 7 + 13) & 1023;
    }
    int64_t total = 0;
    for (int64_t r = 0; r < rounds; ++r) {
        for (int64_t j = 0; j < len; ++j) {
            total += arr[static_cast<size_t>(j)];
        }
    }
    return total;
}

static int64_t bench_mandelbrot(int64_t size) {
    int64_t count = 0;
    double inv = 1.0 / static_cast<double>(size);
    for (int64_t py = 0; py < size; ++py) {
        double cy = static_cast<double>(py) * inv * 2.4 - 1.2;
        for (int64_t px = 0; px < size; ++px) {
            double cx = static_cast<double>(px) * inv * 3.0 - 2.0;
            double zx = 0.0, zy = 0.0;
            int64_t iter = 0;
            while (iter < 100) {
                double zx2 = zx * zx;
                double zy2 = zy * zy;
                if (zx2 + zy2 > 4.0) break;
                zy = 2.0 * zx * zy + cy;
                zx = zx2 - zy2 + cx;
                ++iter;
            }
            count += iter;
        }
    }
    return count;
}

int main() {
    using clk = std::chrono::steady_clock;
    auto ms = [](auto a, auto b) {
        return std::chrono::duration<double, std::milli>(b - a).count();
    };

    auto t0 = clk::now();
    volatile int64_t r1 = bench_loop_math(200000000);
    auto t1 = clk::now();
    std::printf("C++  loop_math(200M): %lld ms: %.3f\n", (long long)r1, ms(t0, t1));

    auto t2 = clk::now();
    volatile int64_t r2 = fib_rec(40);
    auto t3 = clk::now();
    std::printf("C++  fib_rec(40): %lld ms: %.3f\n", (long long)r2, ms(t2, t3));

    auto t4 = clk::now();
    volatile int64_t r3 = bench_array_sum(5000000, 10);
    auto t5 = clk::now();
    std::printf("C++  array_sum(5M x 10): %lld ms: %.3f\n", (long long)r3, ms(t4, t5));

    auto t6 = clk::now();
    volatile int64_t r4 = bench_mandelbrot(800);
    auto t7 = clk::now();
    std::printf("C++  mandelbrot(800x800): %lld ms: %.3f\n", (long long)r4, ms(t6, t7));
    return 0;
}
