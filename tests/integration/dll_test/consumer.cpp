#include <windows.h>
#include <cstdio>
#include <cstdint>

typedef int32_t (*add_fn)(int32_t, int32_t);
typedef int32_t (*fib_fn)(int32_t);

int main() {
    HMODULE h = LoadLibraryA("build\\MyLibrary.dll");
    if (!h) {
        std::printf("FAILED: LoadLibraryA error %lu\n", GetLastError());
        return 1;
    }
    auto add = reinterpret_cast<add_fn>(GetProcAddress(h, "add"));
    auto fib = reinterpret_cast<fib_fn>(GetProcAddress(h, "fib"));
    if (!add || !fib) {
        std::printf("FAILED: GetProcAddress failed (add=%p, fib=%p)\n", (void*)add, (void*)fib);
        return 2;
    }
    int32_t r1 = add(17, 25);
    int32_t r2 = fib(30);
    std::printf("C++ Host called AERO DLL -> add(17, 25) = %d, fib(30) = %d\n", r1, r2);
    FreeLibrary(h);
    if (r1 != 42 || r2 != 832040) {
        std::printf("FAILED: Unexpected return values!\n");
        return 3;
    }
    std::printf("DLL ABI INTEROP PASSED!\n");
    return 0;
}
