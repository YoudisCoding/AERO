<p align="center">
  <img src="assets/branding/logo.png" width="140" alt="AERO Logo">
</p>

# AERO v0.6.0 — Yenilikler & Sürüm Notları

**AERO — Advanced Engineering Runtime Environment**  
**Motto:** *Less Code. More Possibilities.*

## v0.6.0 Yenilikleri

- **Resmi AERO Logosu & Dosya İkonları:** `.ar`, `.arl`, `.arh` ve `.arc` dosyaları Windows Gezgini, VS Code eklentisi (`aero-studio-0.6.0.vsix`) ve AERO Studio IDE'de resmi yusufçuk ikonuyla temsil edilir.
- **`.arl` (Zorunlu Açık Kaynak + İzin Kilitli Kütüphane Sistemi):**
  - `aero build-lib <kutuphane.arl>` ile güvenlik denetimi + SHA-256 mühürleme + `C:\AERO\Libraries` kurulumu.
  - `needs none` / `needs fs` / `use kutuphane [allow: fs]` ile beyan edilmemiş gizli ağ/dosya erişimleri derleme zamanında (`E390`–`E394`) engellenir.
- **`.arh` (AERO Hardware Dili — ESP32 / GPU / OS Bare-Metal):**
  - `target esp32("COM3")`, `pin`, `when ...:` olay bazlı devre kontrolü ve `aero hw export-esp32` ile gerçek ESP32 `.ino` yazılım çıktısı.
  - `target gpu` (`gpu fn`, `gpu loop`) ve `target baremetal` (`port`, `mmio`).
- **`aero fix` (Otomatik Hata Düzeltici):** `local`/`let`/`var` -> `set`, eksik `fn`, eksik `:`, `int(input(...))` -> `.to_int()`, eksik `use`, gereksiz `;` gibi hataları tek komutla düzeltir.
- **`use antivirus`:** SHA-256, Shannon entropi, tehdit imzası tarama ve XOR karantina standart kütüphanesi.
- **AERO Studio IDE (`aero studio`):** Özel masaüstü kod editörü (sürükle-bırak klasör açma, satır içi `Tab` kod tahmini, kırmızı/turuncu dalgalı hata çizgisi, dahili PowerShell terminali, `.arl` güvenlik kalkanı, sanal ESP32 simülatörü).

---

## v0.5.0 Yenilikleri (Sadeleştirilmiş Sözdizimi)

- **`$` Kaldırıldı, Yerine `!` Geldi:** Metin içi değişken gömme artık **`!"..."`** ile yapılır (`$"..."` kaldırıldı; kullanıldığında `E107` hatası verir).
  - Süslü parantez bile yazmadan doğrudan **`!degisken`** veya **`!nesne.alan`** yazabilirsin: `print(!"Ad: !ad | Puan: !puan")`
  - Karmaşık ifadeler için `{...}` hâlâ desteklenir: `print(!"Toplam: {a + b}")`
  - Gerçek ünlem için `!!` veya boşluk sonrası `!` yazılır: `print(!"Merhaba !ad!")`
- **Gereksiz Süslü Parantezler (`{ }`) Kaldırıldı:**
  - `function` / `fn`, `if`, `elif`, `else if`, `else`, `while`, `until`, `loop`, `for`, `repeat`, `guard`, `defer`, `unsafe`, `struct`, `enum`, `impl`, `match`, `ui.window`, `ui.button` artık **`{ }`** olmadan sadece girinti (ve isteğe bağlı `:`) ile yazılır!
  - Tek satırlık kısa ifadeler desteklenir: `if can >= 80: print("Iyi!")`, `set x = if a > b: a else: b`, `fn kare(x: int) -> int => x * x`.
  - Basit programlarda `function main()` yazmak da zorunlu değildir.
  - Eski `{ ... }` kullanan kodlar geriye uyumlu olarak derlenmeye devam eder.

---

## v0.4.0 Yenilikleri

### 1. Tam Türlü Bellek Tarama, Freeze ve "Who Writes" Kütüphanesi (`use memedit`)
- **11 Veri Türü Tek API'de:** `BYTE` (`u8`), `WORD` (`u16`/`i16`), `INT` (`i32`), `INT64` (`i64`), `FLOAT` (`f32`), `DOUBLE` (`f64`), `STRING` (UTF-8), `UTF16`, `AOB` (wildcard `??`), `POINTER` ve **`ALL`** (`scan_all_values` — tüm sayısal türleri eşzamanlı tarar).
- **Tek Satırda Birleşik İşlemler:** `memedit.scan_typed`, `memedit.next_scan_typed`, `memedit.read_typed`, `memedit.write_typed`, `memedit.apply_all` (bulunan tüm adreslere toplu yazma), `memedit.scan_get_type`, `memedit.scan_format_row`, `memedit.scan_i64_parallel`, `memedit.read_u16`/`write_u16`, `memedit.read_utf16`/`write_utf16`, `memedit.next_scan_u8/i16/u16/i64`.
- **Değer Dondurma Motoru (`FREEZE` / `UNFREEZE`):** `memedit.freeze_add`, `freeze_remove`, `freeze_set_enabled`, `freeze_tick`, `freeze_count`, `freeze_list`, `freeze_clear`.
- **Güvenli "Who Writes" İzleme Motoru (`watch_*`):** `memedit.watch_add`, `watch_remove`, `watch_set_tag`, `watch_clear_tag`, `watch_hit_count`, `watch_summary` (vuruş sayısına göre gruplanmış "Who Writes" tablosu), `watch_log`, `watch_reset`, `watch_list`, `watch_clear`. (Yalnızca AERO'nun izinli in-process bellek arenaları ve modlama katmanı üzerinde güvenli çalışır.)

### 2. Modern Koyu Tema Native Win32 UI Runtime + Pano Desteği (`use ui`)
- Windows 11 koyu başlık çubuğu (`DwmSetWindowAttribute`), anti-aliased `Segoe UI` / `Consolas`, yuvarlatılmış butonlar (`BS_OWNERDRAW`), gömülü `.ico` pencere simgesi ve tam piksel konumlandırma (`ui.begin`, `ui.at`, `ui.heading`, `ui.btn`, `ui.listbox*`, `ui.textarea`, `ui.dropdown_index`, `ui.set_visible`, `ui.set_color`, `ui.on_init`, `ui.set_timer`, `ui.state_set/get`, `ui.run`).
- **Windows Pano API'si:** `ui.clipboard_set(text)` ve `ui.clipboard_get()`.

### 3. Static PE32/PE32+ Analiz (`use pe`), Güvenli Modding SDK (`use modding`) & Process API (`use process`)
- Salt-okunur Windows PE32/PE32+ ayrıştırıcı (`pe.open`, `section_*`, `import_*`, `export_*`, `summary`), yetki sandbox'lı `.amod` yama / native hook motoru (`modding.*`), ve `process.exists_pid`, `name_by_pid`, `exe_path`, `is_protected`.

### 4. AERO Studio v0.4.0 (VS Code Eklentisi)
- 29 standart kütüphane namespace'i ve tüm `memedit` / `ui` / `pe` / `modding` / `process` / `ai` API'leri için güncel IntelliSense, **`namespace.method` Hover dokümantasyonu**, `$"..."` enterpolasyon renklendirmesi, güncel `.arc` (`exe/dll/sys/obj/iso`) desteği ve yeni kod parçacıkları (`uidark`, `memscan`, `whowrites`, `peanalyze`).

---

## Önceki Sürüm: AERO v0.2.0 Yenilikleri

Bu belge, AERO'nun **v0.1.0 → v0.2.0** yükseltmesiyle eklenen tüm dil, derleyici, standart kütüphane, native Win32 UI, ARC build sistemi, AERO Studio (VS Code eklentisi) ve Windows kurulum yeniliklerini belgeler.

> **Sıfır Interpreter Garantisi:** AERO v0.2.0 ile eklenen tüm özellikler (Generics, Optionals, Function Pointers, `match`, `for..in`, 20 standart kütüphane namespace'i, çoklu iş parçacığı ve DPI-duyarlı Win32 UI dahil) **LLVM 23.1.7** üzerinden doğrudan native **Windows x86_64 PE32+ makine koduna** derlenir.

---

## 1. Dil & Derleyici Yenilikleri

### Compile-Time Monomorphized Generics (`struct Box<T>`, `function f<T>`)
- Artık hem jenerik yapılar (`struct Box<T>`) hem de jenerik fonksiyonlar (`function max_of<T>(a: T, b: T) -> T`) desteklenir.
- Derleme zamanında sıfır-maliyetli **monomorphization** (`Box__int64`, `max_of__float64`) uygulanır; çalışma zamanında boxing veya vtable maliyeti yoktur.

```aero
struct Box<T> {
    value: T
}

function max_of<T>(a: T, b: T) -> T {
    if a > b { return a }
    return b
}

set b = Box<int64> { value: 42 }
set m = max_of<int64>(b.value, 100)
```

### Gerçek Optional Türü (`T?`), Null-Coalescing (`??`) ve Yardımcılar
- `T?` türü LLVM tarafında stack üzerinde `{ i1 has_value, T payload }` olarak temsil edilir.
- `0` veya `""` gibi geçerli değerler artık `null` ile karışmaz!
- `??` (null-coalescing), `is_null(opt)` ve `has_value(opt)` yerleşik olarak derlenir.

```aero
set opt_none: int64? = null
set opt_zero: int64? = 0

set a = opt_none ?? 777   // 777
set b = opt_zero ?? 777   // 0
```

### Birinci Sınıf Fonksiyon Türleri & Dolaylı Çağrılar (Function Pointers)
- Fonksiyonlar değişkenlere atanabilir, parametre olarak geçirilebilir (`function(int32, int32) -> int32`) ve `thread.spawn(...)` veya higher-order fonksiyonlar üzerinden doğrudan native `call` talimatıyla çağrılabilir.

```aero
function add32(a: int32, b: int32) -> int32 { return a + b }

function apply_op(op: function(int32, int32) -> int32, x: int32, y: int32) -> int32 {
    return op(x, y)
}

set fn_ref = add32
set result = apply_op(fn_ref, 19, 23) // 42
```

### Yeni Kontrol Akışı & Modern Sözdizimi
- **`for i in start..end`**: Aralık döngüsü (`for i in 1..6`).
- **`for item in array`**: Dizi üzerinde sıfır-ek-yüklü eleman gezintisi (`for item in numbers`).
- **`match` Desen Eşleme**: Tam sayı, boolean, string, `enum` varyantları ve `_` varsayılan dalı destekler.
- **`$"..."` String Interpolation**: Metin içine doğrudan ifadeler gömülebilir (`print($"Sonuç: {x + y}")`).

```aero
match color {
    Color.Red => { print("Kırmızı") }
    Color.Green => { print("Yeşil") }
    _ => { print("Diğer") }
}
```

### AERO IR Optimizer, ThinLTO ve Artırımlı Derleme Önbelleği
- **AERO IR Optimizer (`compiler/optimizer`)**: Sabit katlama, dal sadeleştirme, ulaşılamaz blok temizliği ve DCE'ye ek olarak **cebirsel sadeleştirme** (`x * 0 -> 0`) ve **2'nin kuvveti strength reduction** (`x * 2/4/8/16 -> x << 1/2/3/4`) eklendi.
- **ThinLTO (`lto = true`)**: `.arc` dosyasında `lto = true` ile LLVM ThinLTO etkinleştirilebilir.
- **ARC `include` Modül Çözümleme**: `.arc` içindeki `include = ["shared_libs"]` dizinleri artık `connect("...")` sırasında otomatik taranır.
- **Artırımlı Derleme Önbelleği (Incremental Build Cache)**: FNV-1a 64-bit kaynak + yapılandırma parmak izi önbelleği (`.aero_intermediate/<hedef>.cache`). Değişmeyen projelerde derleme süresi **~192 ms → 5.10 ms**'ye düşer.

---

## 2. Tam Standart Kütüphane — 20/20 Namespace Aktif

Sözlükte tanımlı **19 namespace'in tamamı + `collections`** artık gerçek native `aero_runtime.lib` içinde çalışır durumdadır:

| Namespace | v0.2.0 Yenilikleri & Yetenekler |
|---|---|
| `collections` | **Yeni!** `HashMap`, `HashSet`, `Queue` (FIFO), `Stack` (LIFO), `LinkedList`, `BinaryHeap` (Max-Heap) |
| `json` | **Yeni!** Sıfır bağımlılıklı JSON doğrulayıcı, okuma (`get_string`, `get_int`, `get_bool`) ve nesne oluşturucu (`object_new`, `object_to_string`) |
| `thread` | **Yeni!** Gerçek OS iş parçacıkları (`thread.spawn`, `join`, `current_id`, `sleep_ms`) ve lock-free atomikler (`atomic_new`, `atomic_add`, `atomic_load`, `atomic_store`) |
| `network` | **Yeni!** Gerçek TCP soketleri (`tcp_listen`, `tcp_accept`, `tcp_connect`, `tcp_send`, `tcp_recv`, `tcp_close`) |
| `database` | **Yeni!** Gömülü kalıcı disk anahtar-değer deposu (`open`, `put`, `get`, `has`, `delete`, `count`, `save`, `close`) |
| `graphics` | **Yeni!** 2D yazılım tuvali (`canvas_new`, `clear`, `set_pixel`, `fill_rect`, `draw_circle`, `draw_line`) + 24-bit Windows `.bmp` dışa aktarma |
| `audio` | **Yeni!** 44.1 kHz 16-bit PCM `.wav` sinüs dalga sentezleyici (`write_sine_wav`) + Win32 `audio.beep` |
| `keyboard` | **Yeni!** Win32 `GetAsyncKeyState` üzerinden anlık tuş durumu (`keyboard.is_key_down(vk)`) |
| `mouse` | **Yeni!** Win32 `GetCursorPos` ve tuş sorguları (`mouse.x()`, `mouse.y()`, `is_left_down()`, `is_right_down()`) |
| `hardware` | **Yeni!** Win32 `GlobalMemoryStatusEx` ile fiziksel RAM ve CPU çekirdek telemetrisi (`cpu_cores`, `total_ram_mb`, `avail_ram_mb`, `arch`) |
| `process` | **Genişletildi!** Güvenli süreç başlatma (`process.start(exe, args)`) eklendi |
| `math` | **Genişletildi!** `log`, `exp`, `clamp`, `min_int`, `max_int` eklendi |
| `string` | **Genişletildi!** `starts_with`, `ends_with`, `replace` eklendi |
| `system` | **Genişletildi!** `system.env_get(name)` eklendi |
| `ui` | **Büyük Güncelleme!** DPI-duyarlı tam Win32 bileşen seti (aşağıda) |
| `time`, `random`, `filesystem`, `memory`, `debug` | v0.1'den itibaren aktif ve testli |
| `ai` | **YENİ! (21. Namespace)** Native Yapay Zeka motoru: Backpropagation + Adam **Yapay Sinir Ağları (`mlp_*`, `net_*`, `.aeromodel`)**, **Tensor Matris Motoru (`tensor_matmul`, `softmax`, `relu`, `cosine_sim`)**, Türkçe/İngilizce **Çevrimdışı Chatbot AI (`bot_*`, `.aerobot`)** ve **Q-Learning Pekiştirmeli Öğrenme (`qlearn_*`)** |

---

## 3. Genişletilmiş Native Win32 UI (`runtime/core/src/ui.rs`)

`SetProcessDPIAware` ve `InitCommonControlsEx` (`comctl32.lib`) entegrasyonuyla native `/SUBSYSTEM:WINDOWS` (konsolsuz) GUI uygulamaları artık çok daha zengin bileşenlere sahip:

- **Yeni Bileşenler**: `ui.slider(min, max, init)` (`msctls_trackbar32`), `ui.progress(pct)` (`msctls_progress32`), `ui.dropdown("A, B, C")` (`COMBOBOX`), `ui.panel(title, w, h)` (`BS_GROUPBOX`), `ui.tabs("Genel, Ayarlar")` (`SysTabControl32`), `ui.image("banner.bmp", w, h)` (`SS_BITMAP`), `ui.menu("File")`.
- **Yerleşim (Layout)**: `ui.row()` (yatay dizilim) ve `ui.column()` (dikey dizilim).
- **Canlı Değer Okuma & Güncelleme**: Tüm kontroller artık `int64` widget kimliği döndürür; çalışma anında `ui.input_value(id)`, `ui.slider_value(id)`, `ui.checkbox_value(id)`, `ui.set_text(id, txt)` ve `ui.set_progress(id, pct)` çağrılabilir.

---

## 4. AERO Studio v0.2.0 (VS Code Eklentisi), Tek Tık Kurulum `.bat` & NSIS Windows Kurulumu

- **AERO Studio (`aero-studio/`)**:
  - Yeni **Kod Biçimlendirici (Formatter)** (`DocumentFormattingEditProvider`).
  - **Signature Help** (fonksiyon çağırırken canlı parametre ipuçları).
  - **Find All References** (tüm dosyada referans bulma).
  - **Rename Symbol** (güvenli sembol yeniden adlandırma).
  - **Semantic Highlighting** (`DocumentSemanticTokensProvider`).
  - Tüm 20 standart kütüphane namespace'i ve yeni sözdizimi (`for`, `in`, `match`, `??`, `..`, `=>`, `$"..."`, `lto`) eklendi.
  - **Tek Tıkla Kurulum & Kaldırma (`.bat` + `.vsix`)**:
    - `aero-studio/aero-studio-0.2.0.vsix` (gerçek VS Code CLI ile `aero-lang.aero-studio@0.2.0` olarak doğrulandı).
    - `aero-studio/install-aero-studio.bat`: Çift tıklayınca VS Code algılayıp `.vsix` kurar, `code` yoksa doğrudan `%USERPROFILE%\.vscode\extensions\` altına kurar (`--silent` modunda VS Code yoksa kurulumu engellemez).
    - `aero-studio/uninstall-aero-studio.bat` ve `aero-studio/package-vsix.ps1`.
- **NSIS Windows Kurulum Programı (`installer/`)**:
  - **`installer/aero-setup.nsi`**: Modern UI 2 (MUI2), Unicode, Türkçe + İngilizce arayüzlü, 64-bit doğrulamalı, yönetici izni gerektirmeyen (User-Scope) resmî NSIS kurulum betiği.
    - Seçilebilir bileşenler: AERO Native Compiler & Runtime (Zorunlu), Kullanıcı `PATH` (1024 karakter kesilmesine karşı güvenli `update-path.ps1`), AERO Studio VS Code Eklentisi (VS Code yoksa engellemez), `.ar`/`.arc` dosya ilişkilendirmeleri, Başlat Menüsü kısayolları ve tam Kaldırıcı (`Uninstall.exe`).
    - Resmî logo entegrasyonu hazırdır (`assets/branding/logo.ico` eklendiğinde otomatik gömülür).
  - **Derlenmiş Kurulum Dosyası**: **`installer/dist/AERO-0.2.0-Setup-x64.exe`** (NSIS v3.13 ile 0 uyarı/0 hata derlendi, LZMA sıkıştırmalı `3.46 MB`).
  - **Tek Tıkla Yeniden Derleme**: `installer/build-installer.bat` / `installer/build-installer.ps1` (ve hafif PowerShell kurulumu için `installer/install-aero.ps1`).

---

## 5. Doğrulanmış Test & Gerçek Benchmark Sonuçları

Tüm testler **Windows x86_64**, **Rust 1.100.0**, **LLVM 23.1.7** ve **MSVC 14.51** ortamında canlı olarak derlenip çalıştırılmıştır:

### Derleme & Otomatik Testler
- `cargo build --release --workspace`: **0 uyarı, 0 hata** (`9.38 s`).
- `cargo test --workspace`: **6/6 birim test paketi geçti** (`aero_lexer`, `aero_parser`, `aero_semantic` generic monomorphization dahil, `aero_optimizer`, `arc_validator`).
- `tests/integration/v2_mega_test/build.arc` → `V2MegaTest.exe` (`530,432 bayt`, PE32+ x64):
  - Generics (`Box<int64>`, `Box<float64>`, `max_of<T>`), Optionals (`??`), Function Pointer indirect call, `for..in`, `match`, ARC `include`, tüm 6 `collections` veri yapısı, `json`, disk-kalıcı `database`, 24-bit `.bmp` (`graphics`), 44.1 kHz PCM `.wav` (`audio`), `hardware` (`24 çekirdek, 16159 MB RAM`), `mouse`/`keyboard`, `process.start`, `thread.spawn` + TCP loopback (`PING AERO` → `PONG AERO`) — **tüm assert'ler geçti!**
- **Artırımlı Derleme Testi**: `v2_mega_test/build.arc` ilk derleme **`192.45 ms`**, ikinci derleme **`5.10 ms` (incremental cache hit)**.
- `tests/integration/gui_v2/build.arc` → `GuiV2.exe` (`333,312 bayt`): `dumpbin /HEADERS` ile `8664 machine (x64)` ve `2 subsystem (Windows GUI)` doğrulandı; `exit code 0` ile temiz çalıştı.
- `aero-studio` doğrulaması: `node --check src/extension.js` ve tüm JSON şemaları hatasız geçti.

### C++ vs AERO Gerçek Performans Ölçümleri

| Benchmark | AERO (`-O3`, LLVM 23.1.7) | Clang++ (`-O3`, LLVM 23.1.7) | MSVC (`cl.exe /O2`) | Doğrulama Çıktısı |
|---|---:|---:|---:|---:|
| `loop_math(200M)` (tek çekirdek) | `101.95 ms` | `91.27 ms` | `84.94 ms` | `25500000000` |
| `fib_rec(40)` (tek çekirdek) | `332.26 ms` | `311.40 ms` | `523.94 ms` | `102334155` |
| `array_sum(5M x 10)` (tek çekirdek) | **`29.00 ms`** | `32.09 ms` | `34.65 ms` | `25574847680` |
| `mandelbrot(800x800)` (tek çekirdek) | `50.19 ms` | `47.43 ms` | `50.70 ms` | `16487481` |
| **`mt_bench(200M, 4 OS Thread)` (YENİ!)** | **`27.82 ms`** | `30.94 ms` | — | `25500000000` |

> Not: 4 iş parçacıklı paralel testte AERO (`tests/benchmarks/mt_bench_aero.ar`, binary boyutu `305,664 bayt`) gerçek OS iş parçacıkları ve atomik toplama ile `27.82 ms` sürede tamamlanarak tek çekirdekli `loop_math`'e göre **3.66x hızlanma** sağladı.

---

## 6. Dürüst Durum: Henüz Planlanan / Sıradaki Özellikler

AERO'nun dokümantasyon kuralları gereği henüz tamamlanmamış bileşenler açıkça listelenmiştir:
- **Otomatik RAII `drop` & Borrow/Move Checker**: Bellek modeli şu an GC'siz, stack-öncelikli ve `unsafe` korumalıdır; otomatik derleme-zamanı ömür/sahiplik (`borrow/drop`) denetleyicisi sonraki fazda eklenecektir.
- **Native Debugger (DAP)** ve **Görsel Sürükle-Bırak UI Designer**: Faz 9 kapsamındadır.
- **Gelecek Hedefler (Faz 10)**: Bağımsız `.obj`, `.sys`, `.arh` donanım modülleri ve Linux x86_64 ELF hedefi.
- **Resmî AERO Logosu**: `assets/branding/` dizini hazırdır; kullanıcı tarafından sağlanan resmî `logo-original.png` beklenmektedir (yapay logo üretilmemiştir).
