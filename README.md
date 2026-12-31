<p align="center">
  <img src="assets/branding/logo.png" width="170" alt="AERO Official Logo">
</p>

# AERO — Advanced Engineering Runtime Environment (`v0.6.0`)

**Less Code. More Possibilities.**

AERO, Rust ile geliştirilmiş ve **LLVM** (`x86_64-pc-windows-msvc` / `x86_64-unknown-linux-gnu`) tarafından güçlendirilen, **sıfır yorumlayıcılı (zero-interpreter), statik tipli, doğrudan yerel (native) makine kodu üreten** modern bir programlama dilidir.

`.ar`, `.arl`, `.arh` ve `.arc` dosyalarını özel Lexer, Parser, AST, Generic Monomorphizer, Statik Tip Denetleyici, SSA AERO IR, Optimizer, LLVM Native Backend ve `lld-link` üzerinden doğrudan gerçek **Windows PE32+ x64** / **Linux ELF** ikili dosyalarına (`.exe`, `.dll`, `.sys`, `.obj`, bootable `.iso`) ve **ESP32 `.ino`** donanım koduna derler.

> **v0.6.0 Yenilikleri:**
> - **Resmi AERO Logosu & Dosya İkonları:** `.ar`, `.arl`, `.arh` ve `.arc` dosyaları Windows Gezgini, VS Code ve AERO Studio IDE'de resmi yusufçuk ikonuyla görünür.
> - **`.arl` (Açık Kaynak & İzin Kilitli Kütüphaneler):** `aero build-lib` ile SHA-256 mühürlü açık kaynak kütüphaneler `C:\AERO\Libraries` içine kurulur; gizli ağ/dosya erişimleri derleme zamanında (`E392`/`E394`) engellenir.
> - **`.arh` (AERO Hardware Dili):** Tek syntax ile **ESP32** (`pin`, `when`, `aero hw export-esp32`), **GPU Compute** (`gpu loop`) ve **OS Bare-Metal** (`port`, `mmio`).
> - **`aero fix` (Auto-Fix):** Eksik `fn`, `set`, `:`, `use`, `int(input(...))`, Luau/Python/JS alışkanlıklarını otomatik düzeltir.
> - **`use antivirus`:** Yerleşik SHA-256, Shannon entropi, tehdit imzası tarama ve XOR karantina kütüphanesi.
> - **[AERO Studio IDE](https://github.com/YoudisCoding/Aero-Studio):** AERO için özel kod editörü (`aero studio`) — canlı kırmızı/turuncu hata çizgileri, satır içi `Tab` kod tahmini, sürükle-bırak klasör açma, dahili terminal, `.arl` güvenlik kalkanı ve sanal ESP32 simülatörü!

---

## Kurulum (Windows x64)

### Seçenek 1: Hazır Kurulum (Önerilen)
[Releases](../../releases) sayfasından indirin:
1. **`AERO-0.6.0-Setup-x64.exe`** — Tek tıkla `aero.exe v0.6.0`, `aero_runtime.lib`, **AERO Studio IDE**, `PATH` ayarı, `.ar/.arl/.arh/.arc` dosya ikonları ve VS Code eklentisini kurar.
2. **`aero-studio-0.6.0.vsix`** — En güncel **AERO Studio v0.6.0** VS Code eklentisi (`.ar/.arl/.arh/.arc` resmi yusufçuk dosya ikonları + akıllı tamamlama). Kurmak için:
   ```powershell
   code --install-extension aero-studio-0.6.0.vsix --force
   ```

> **Gereksinim (Native Derleme için):** Sisteminizde **LLVM** (`clang.exe` + `lld-link.exe`) kurulu olmalıdır (`winget install LLVM.LLVM`).

### Seçenek 2: Kaynak Koddan Derleme
Gereksinimler: **Rust (Cargo)** ve **LLVM (x86_64 Windows)**.

```powershell
git clone https://github.com/YoudisCoding/AERO.git
cd AERO
cargo build --release --workspace

# Kurulumu ve LLVM backend bağlantısını doğrula
.\target\release\aero.exe version
```

---

## Hızlı Başlangıç (AERO v0.5.0 Sözdizimi)

AERO v0.5.0 ile gereksiz süslü parantezler kaldırılmış (girintili `:` bloklar) ve metin içine değişken eklemek için temiz `!"..."` (`!degisken`) sözdizimi getirilmiştir. *(İsteğe bağlı olarak `{ }` blokları da geriye dönük uyumluluk için desteklenir.)*

### 1. Merhaba Dünya & Kullanıcı Girişi
`hello.ar`:
```aero
fn main():
    set isim = input("Adinizi giriniz: ")
    print(!"Merhaba !isim! AERO'ya hos geldin.")
```

Çalıştırma (geçici native PE EXE üretip doğrudan makine kodunda çalıştırır):
```powershell
aero hello.ar
# veya:
aero run hello.ar
```

### 2. Koşullar (`if` / `else` / `is`) ve Döngüler (`loop` / `for` / `while`)
```aero
use memory

fn main():
    set yas = 20

    if yas >= 18:
        print("Yetiskin")
    else:
        print("Cocuk")

    // Belirli sayıda tekrar
    loop (5) as tur:
        print(!"Tur !tur")

    // Aralık döngüsü
    for i in 1..=3:
        print(!"Sayi: !i")

    // Akıllı sorgu (`is`)
    if is "chrome.exe" alive:
        print("Chrome su an acik!")
```

### 3. Fonksiyonlar (`fn` / `function` ve Tek Satırlık `=>`)
```aero
fn topla(a: int, b: int) -> int:
    return a + b

fn kare(x: int) -> int => x * x

fn main():
    set sonuc = topla(15, 27)
    print(!"Toplam: !sonuc, 7'nin karesi: {kare(7)}")
```

### 4. Yapılar (`struct`), `enum` ve `match`
```aero
struct Oyuncu:
    ad: string
    can: int32

fn main():
    set p = Oyuncu { ad: "Alex", can: 100 }
    print(!"Oyuncu: !p.ad (Can: !p.can)")
```

### 5. Native Windows GUI Penceresi (`use ui`)
```aero
use ui

fn main():
    ui.window("AERO Uygulamam"):
        ui.size(640, 420)
        ui.background("#0F172A")
        ui.heading("Merhaba AERO Native UI!")
        ui.button("Tikla"):
            print("Butona tiklandi!")
```

---

## ARC Build Sistemi (`.arc`)

AERO projelerini gerçek Windows **Console EXE**, **konsolsuz GUI EXE** veya **C-ABI DLL** olarak derlemek için `build.arc` dosyası oluşturun:

```arc
source = "src/main.ar"
output = "build/Uygulamam.exe"
file_type = "exe"
mode = "console"
optimization = "release"
target = "x86_64-pc-windows-msvc"
```

Derlemek için:
```powershell
aero build.arc
```

Desteklenen `file_type` değerleri: `"exe"`, `"dll"`, `"sys"`, `"obj"`, `"iso"`.

---

## AERO CLI Komutları

| Komut | Açıklama |
|---|---|
| `aero dosya.ar` | Dosyayı native EXE'ye derleyip anında çalıştırır |
| `aero run dosya.ar` | Dosyayı derleyip çalıştırır (yorumlayıcı kullanmaz) |
| `aero build.arc` | `.arc` yapılandırmasına göre EXE / DLL / ISO üretir |
| `aero check dosya.ar` | Hızlı sözdizimi ve tip denetimi yapar |
| `aero clean` | Derleme çıktılarını ve önbelleği temizler |
| `aero version` | Derleyici, LLVM ve Linker bilgilerini gösterir |
| `aero help` | Yardım menüsünü gösterir |

---

## Standart Kütüphane (29 Namespace)

`use <kutuphane>` ile eklenir:

| Kategori | Namespace'ler |
|---|---|
| **Temel & Matematik** | `math`, `string`, `time`, `random`, `collections`, `json`, `crypto`, `debug` |
| **Sistem & Dosya** | `filesystem`, `system`, `hardware`, `process`, `memory`, `thread`, `network`, `database` |
| **Arayüz & Medya** | `ui` (Dark-mode Win32), `graphics` (Canlı 2D pencere), `audio`, `keyboard`, `mouse` |
| **Modlama & Analiz** | `memedit` (11 tip tarayıcı, `apply_all`, Freeze, Who Writes), `modding`, `pe` (PE32+ analiz) |
| **Yapay Zeka** | `ai` (MLP, Canlı Beyin Görselleştirme, Evrimsel Ağ, Mini-GPT, Chatbot, Q-Learning) |
| **Çekirdek / OS Geliştirme** | `cpu`, `vga`, `serial`, `ps2` |

---

## AERO Studio — Resmî VS Code Eklentisi (`v0.5.1`)

`aero-studio/` klasöründe bulunur ve `.ar` / `.arc` / `.arh` dosyaları için eksiksiz geliştirme deneyimi sunar:
- **Akıllı Otomatik Girinti:** `if:`, `else:`, `loop:`, `for:`, `while:`, `fn:`, `struct:`, `match:` sonrası `Enter` ile otomatik 4 boşluk girinti; `return` / `break` / `continue` sonrası otomatik çıkış.
- **Derleyici Doğrulamalı Kod Tahmini:** Sadece gerçek AERO v0.5.0 sözdizimini ve 29 kütüphaneyi öneren hayalet metin (`Tab` ile tamamlama).
- **Tek Tıkla Çalıştır (`Run`):** Editör üstü ve alt durum çubuğundan anında terminalde `aero <dosya.ar>` çalıştırma.
- **Canlı Hata İşaretleme:** Yazarken gerçek zamanlı kırmızı hata alt çizgileri (`AERO ERROR E001–E107`).

---

## Derleme Hattı (Architecture Pipeline)

```text
AERO Source (.ar)
  -> Lexer (compiler/lexer)
  -> Parser (compiler/parser)
  -> AST (compiler/ast)
  -> Generic Monomorphizer + Semantic & Type Checker (compiler/semantic, compiler/types)
  -> AERO IR (compiler/ir)
  -> Optimizer (compiler/optimizer: constant/branch folding, strength reduction, DCE)
  -> LLVM IR (.ll) (compiler/codegen)
  -> LLVM Backend -> Native x86_64 Machine Code (.obj, optional ThinLTO)
  -> Native Linker (compiler/linker: lld-link / rust-lld / link.exe) + aero_runtime.lib
  -> Verified Windows PE32+ x64 Binary (.exe / .dll)
```

---

## Ölçülmüş Performans (Windows x64)

Aynı algoritmalar **AERO (`-O3`, LLVM 23.1.7)**, **Clang++ (`-O3`)** ve **MSVC (`/O2`)** ile ölçülmüştür (`tests/benchmarks/`):

| Benchmark | AERO (`-O3`) | Clang++ (`-O3`) | MSVC (`/O2`) | Sonuç Doğrulama |
|---|---:|---:|---:|---:|
| `loop_math(200M)` (1 thread) | 101.95 ms | 91.27 ms | 84.94 ms | `25500000000` |
| `fib_rec(40)` (1 thread) | 332.26 ms | 311.40 ms | 523.94 ms | `102334155` |
| `array_sum(5M x 10)` (1 thread) | **29.00 ms** | 32.09 ms | 34.65 ms | `25574847680` |
| `mandelbrot(800x800)` (1 thread) | 50.19 ms | 47.43 ms | 50.70 ms | `16487481` |
| `mt_bench(200M, 4 OS threads)` | **27.82 ms** | 30.94 ms | — | `25500000000` |

---

## Dokümantasyon

- [YENILIKLER.md](YENILIKLER.md) — Sürüm Değişiklik Günlüğü
- [AERO_LANGUAGE_SPEC.md](docs/AERO_LANGUAGE_SPEC.md) — Dil Spesifikasyonu
- [AERO_SYNTAX_DICTIONARY.md](docs/AERO_SYNTAX_DICTIONARY.md) — Tam Sözdizimi Sözlüğü
- [AERO_STANDARD_LIBRARY.md](docs/AERO_STANDARD_LIBRARY.md) — Standart Kütüphane Referansı
- [AERO_COMPILER_SPEC.md](docs/AERO_COMPILER_SPEC.md) — Derleyici Mimarisi
- [AERO_ARC_SPEC.md](docs/AERO_ARC_SPEC.md) — ARC Build Sistemi
- [AERO_UI_SPEC.md](docs/AERO_UI_SPEC.md) — Native UI Kütüphanesi
- [AERO_ERROR_REFERENCE.md](docs/AERO_ERROR_REFERENCE.md) — Hata Kodları Referansı
- [AERO_STUDIO_SPEC.md](docs/AERO_STUDIO_SPEC.md) — AERO Studio VS Code Eklentisi

## Lisans

[MIT License](LICENSE)
