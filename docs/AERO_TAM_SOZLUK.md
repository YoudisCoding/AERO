# AERO v0.4.0 — TAM DİL, OS-DEV VE STANDART KÜTÜPHANE SÖZLÜĞÜ

**AERO — Advanced Engineering Runtime Environment**  
**Motto:** *Less Code. More Possibilities.*  
**Derleyici:** Native Rust + LLVM 23 x86_64 — **`.exe`, `.dll`, `.sys` (Kernel Driver), `.obj` ve Önyüklenebilir 64-Bit İşletim Sistemi `.iso`** — **Sıfır Interpreter**

> Bu sözlükte yer alan **her tekil anahtar kelime, OS-Dev/donanım sözdizimi, operatör, yerleşik fonksiyon ve 26 standart kütüphane namespace'i** gerçek derleyici kaynak kodunda tanımlıdır ve `llvm-readobj`/`llvm-objdump` + canlı çalıştırma ile doğrulanmıştır.

---

## 1. ANAHTAR KELİMELER (KEYWORDS)

| Anahtar Kelime | Görevi | Örnek |
|---|---|---|
| `set` | Değiştirilebilir değişken tanımlar | `set skor = 100` / `set ad: string = "Emir"` |
| `const` | Değiştirilemez sabit tanımlar (`E319` korumalı) | `const PI: float64 = 3.14159` |
| `function` / `fn` | Fonksiyon veya metod tanımlar (`fn` kısa halidir) | `fn topla(a: int, b: int) -> int => a + b` |
| `kernel fn` | Çıplak donanım (bare-metal) 64-bit OS çekirdek girişi (`aero_kernel_main`) | `kernel fn main() { vga.clear(...) }` |
| `driver fn` | Native Windows `.sys` çekirdek sürücüsü girişi (`DriverEntry`) | `driver fn DriverEntry(d: *void, r: *void) -> int32 { return 0 }` |
| `interrupt fn` | x86_64 donanım kesme işleyicisi (IRQ/ISR) | `interrupt fn timer_irq() { ... }` |
| `packed struct` | Sıfır hizalama boşluklu donanım yapısı (GDT, IDT, Page Table, PCI) | `packed struct IdtGate { offset_low: uint16 ... }` |
| `asm("...")` | Doğrudan satır içi x86_64 assembly komutu (LLVM sideeffect) | `asm("cli")`, `asm("hlt")`, `asm("pause")` |
| `sizeof(Tip)` | Derleme zamanında tipin/struct'ın kesin bayt boyutunu verir | `sizeof(IdtGate)` (`16`) |
| `impl` | Bir `struct` için tüm metodları blok halinde tanımlar | `impl Hero { fn alive(self) -> bool => self.hp > 0 }` |
| `self` | Metod içinde mevcut `struct` örneğini temsil eder | `fn heal(self, n: int32) -> Hero { ... }` |
| `type` | Tip takma adı (Type Alias — sıfır maliyetli) | `type Skor = int64` |
| `struct` | Yapısal veri tipi tanımlar (generic `<T>` destekli) | `struct Nokta<T> { x: T, y: T }` |
| `enum` | Sabit varyant kümesi tanımlar | `enum Durum { Hazir, Calisiyor, Bitti }` |
| `export` | Fonksiyonu/yapıyı DLL veya başka modüle dışa açar | `export fn carp(a: int32, b: int32) -> int32 => a * b` |
| `extern` | Harici C-ABI fonksiyon bildirimi | `extern fn MessageBoxA(...) -> int32` |
| `return` | Fonksiyondan değer döndürür (önce `defer` bloklarını çalıştırır) | `return sonuc` |
| `if` / `elif` / `else if` / `else` | Koşul bloğu VEYA tek satır `if` ifadesi | `set notu = if s >= 50 { "Geçti" } else { "Kaldı" }` |
| `is` | Doğal sorgu ifadesi/deyimi (`bool` döner; tek başına satırdaysa `true`/`false` basar!) | `is 2*2 = 4` / `is ("chrome.exe") alive` / `is (x) even` |
| `guard ... else` | Erken çıkış koruma koşulu (iç içe `if` piramidini bitirir) | `guard yas >= 18 else { return "Yasak" }` |
| `defer` | Fonksiyon çıkışında (erken `return` dahil) LIFO sırayla çalışır | `defer ai.gpt_free(gpt)` |
| `match` | Değer, aralık (`1..=5`), çoklu (`1 \| 2 \| 3`), enum ve `_` desen eşleme | `match x { 1 \| 2 => ..., 10..=20 => ..., _ => ... }` |
| `while` | Koşul doğru olduğu sürece döner | `while x < 10 { x++ }` |
| `until` | Koşul doğru olana kadar döner (`while not`) | `until bitti { adim_at() }` |
| `loop` | Sabit sayılı `loop (N) as i { ... }` VEYA sonsuz `loop { ... break }` | `loop (5) as i { print(i) }` / `loop { break }` |
| `repeat` | Okunaklı tekrar döngüsü (`as i` opsiyonel) | `repeat 3 { print("AERO!") }` |
| `for ... in` | Aralık (`..`, `..=`, `step`) veya dizi üzerinde döner | `for i in 10..=0 step -2 { print(i) }` |
| `step` | `for` aralığında artış/azalış adımı (negatif destekli) | `for i in 0..20 step 5 { ... }` |
| `break` / `continue` | Döngüyü sonlandırır / sonraki tura atlar | `if x == 5 { break }` |
| `as` | Tür dönüştürme (`cast`) veya `loop` sayaç adı | `set f = x as float64` |
| `use` | Standart kütüphane namespace'lerini tek satırda içe aktarır | `use math, string, crypto, ai` |
| `module ... = connect(...)` | Başka bir `.ar` dosyasını modül olarak bağlar | `module hesap = connect("hesap.ar")` |
| `unsafe` | Ham pointer dereference (`*ptr`) bloğu | `unsafe { set v = *p }` |
| `and` / `or` / `not` | Okunaklı mantıksal operatörler (`&&`, `\|\|`, `!` ile özdeş) | `if hazir and not bitti { ... }` |
| `true` / `false` / `null` | Mantıksal sabitler ve boş (`Optional`) değer | `set x: int32? = null` |
| `add file to: (...)` | Güvenli dosya oluşturma komutu (mevcut dosyayı ezmez) | `add file to: ("notlar.txt")` |

---

## 2. VERİ TİPLERİ (TYPE SYSTEM)

| Tip | Açıklama | Boyut |
|---|---|---|
| `int` / `int64` | 64-bit işaretli tam sayı (varsayılan tam sayı) | 8 bayt |
| `int8`, `int16`, `int32` | 8 / 16 / 32-bit işaretli tam sayılar | 1 / 2 / 4 bayt |
| `uint8`, `uint16`, `uint32`, `uint64` | 8 / 16 / 32 / 64-bit işaretsiz tam sayılar | 1 / 2 / 4 / 8 bayt |
| `float32`, `float64` | IEEE-754 32-bit / 64-bit ondalık sayı | 4 / 8 bayt |
| `bool` | Doğru/yanlış (`true` / `false`) | 1 bit / 1 bayt |
| `char` / `byte` | Tek karakter / 8-bit ham bayt | 1 bayt |
| `string` | UTF-8 metin | pointer |
| `void` | Değer döndürmeyen fonksiyon | 0 bayt |
| `T[]` / `Vector<T>` | Dinamik, bitişik bellekli dizi | 24 bayt başlık + heap |
| `T?` | Opsiyonel (`null` olabilen) tip (`??` ile açılır) | `{ i1, T }` |
| `*T` / `&T` | Ham pointer (dereference `unsafe` ister) / Referans | 8 bayt |
| `function(A, B) -> R` | Birinci sınıf fonksiyon tipi | 8 bayt |
| `struct Name<T>` | Derleme zamanı monomorphize edilen generic yapı | sıfır maliyet |
| `{ key: val }` | Anonim yapısal harita (Map) literal | statik struct |

---

## 3. SABİTLER (LITERALS) VE METİN İFADELERİ

| Yazım | Açıklama | Örnek |
|---|---|---|
| Tam sayı | Alt çizgi ayırıcılı ondalık | `1_000_000` |
| Hex / Binary / Octal | 16'lık, 2'lik, 8'lik tam sayılar | `0xFF_00`, `0b1010_1100`, `0o755` |
| Ondalık & Bilimsel | Standart ve üstel gösterim | `3.14159`, `2.5e3`, `1.2e-4` |
| Normal metin | Kaçış karakterleri (`\n \r \t \b \\ \" \0`) | `"Merhaba\nAERO"` |
| Interpolated String | İçine doğrudan ifade gömülen metin | `$"Skor: {x + 1}"` |
| Çok satırlı metin | Üç tırnaklı ham blok metin | `"""Satır 1\nSatır 2"""` |
| Karakter | Tek tırnak | `'A'`, `'\n'` |

---

## 4. OPERATÖRLER (PRECEDENCE SIRASINA GÖRE)

| Kategori | Operatörler | Örnek |
|---|---|---|
| **Üs alma** (sağdan birleşik) | `**` | `2 ** 10` (`1024`), `9.0 ** 0.5` (`3.0`) |
| **Çarpma / Bölme / Mod** | `*`, `/`, `%` | `17 % 5` (`2`) |
| **Toplama / Çıkarma** | `+`, `-` (`+` string birleştirir) | `"AERO" + " v3"` |
| **Bit Kaydırma** | `<<`, `>>` | `1 << 8` (`256`) |
| **Karşılaştırma** | `<`, `<=`, `>`, `>=`, `==`, `!=` | `a >= 10` |
| **Bitsel** | `&`, `^`, `\|`, `~` (NOT) | `~0` (`-1`), `a & 0xFF` |
| **Mantıksal** | `and` / `&&`, `or` / `\|\|`, `not` / `!` | `a > 0 and b > 0` |
| **Null Birleştirme** | `??` | `opt_val ?? 42` |
| **Boru Hattı (Pipe)** | `\|>` | `s \|> string.trim() \|> string.upper()` |
| **Üçlü Koşul (Ternary)** | `koşul ? doğru : yanlış` | `x > 0 ? "Pozitif" : "Negatif"` |
| **Atama & Bileşik Atama** | `=`, `+=`, `-=`, `*=`, `/=`, `%=`, `&=`, `\|=`, `^=`, `<<=`, `>>=` | `x += 5`, `bits \|= 0b1000` |
| **Artırma / Azaltma** | `++`, `--` (deyim olarak) | `sayac++`, `can--` |
| **Aralık (Range)** | `..` (hariç), `..=` (dahil) | `0..10`, `1..=10` |
| **Tekli İşaretçi** | `&x` (adres al), `*p` (`unsafe` dereference) | `set p = &x` |

---

## 5. `is` DOĞAL SORGU SİSTEMİ (AERO QUERY SYNTAX)

`is` ifadesi her zaman `bool` (`true` / `false`) üretir.  
- **Tek başına bir satır olarak yazıldığında** sonucu otomatik olarak ekrana `true` veya `false` yazar!
- **`set`, `if`, `while`, `assert`, `print(...)` içinde yazıldığında** doğrudan `bool` değeri döndürür!

| Kullanım | Örnek | Ne Yapar? |
|---|---|---|
| **Matematik / Eşitlik Sorgusu** | `is 2 * 2 = 4` / `is 2 * 2 not = 5` | Tek `=` ile eşitlik sorgular (`true` / `false`) |
| **Karşılaştırma Sorgusu** | `is 10 > 5` / `is x == 42` | Karşılaştırmayı sorgular |
| **Süreç / Görev Sorgusu (String)** | `is ("chrome.exe") alive` / `running` / `active` / `dead` | Windows'ta sürecin çalışıp çalışmadığını sorgular |
| **Dosya Sorgusu (String)** | `is ("Cargo.toml") exists` / `file` | Dosya veya klasörün varlığını sorgular |
| **Metin / Dizi Sorgusu** | `is (s) empty` / `blank` / `valid`, `is (arr) empty` | Boşluk / doluluk sorgular |
| **Sayı Sorgusu** | `is (x) even` / `odd` / `positive` / `negative` / `zero` | Çift, tek, pozitif, negatif, sıfır kontrolü |
| **Opsiyonel Sorgusu** | `is (opt) null` / `is (opt) not null` / `valid` | `null` olup olmadığını sorgular |
| **Derleme Zamanı Tip Sorgusu** | `is (x) int` / `float` / `number` / `string` / `bool` / `array` | İfadenin statik türünü sıfır maliyetle sorgular |
| **Kullanıcı Struct Sorgusu** | `is (hero) alive` / `is (task) ready` | Struct üzerindeki `alive(self)` / `is_alive(self)` metodunu veya `alive` alanını otomatik çağırır! |
| **Olumsuzlama (`not`)** | `is (task) not alive`, `is (x) not even` | Herhangi bir sorgunun tersini alır |

---

## 6. YERLEŞİK GLOBAL FONKSİYONLAR (`use` GEREKTİRMEZ!)

| Fonksiyon | İmza | Açıklama |
|---|---|---|
| `print(...)` | `print(a, b, ...)` | Her türlü tipi (int, float, bool, string) ekrana basar |
| `input(...)` | `input(prompt?) -> string` | UTF-8 Türkçe destekli konsol girdisi okur |
| `typeof(x)` | `typeof(expr) -> string` | Derleme zamanında ifadenin tip adını döndürür (`"int64"`, `"Hero"` vb.) |
| `assert(...)` | `assert(cond, msg?)` | Koşul yanlışsa hata mesajıyla programı durdurur |
| `min(a, b)` / `max(a, b)` | `int` veya `float` | İki sayının küçüğünü / büyüğünü döndürür |
| `abs(x)` | `int` veya `float` | Mutlak değer döndürür |
| `len(x)` | `len(arr \| str) -> int64` | Dizi eleman sayısı veya metin bayt uzunluğu |
| `array_new(n)` | `array_new(n: int64) -> int64[]` | `n` elemanlı sıfırlanmış `int64[]` dizisi ayırır |
| `is_null(x)` / `has_value(x)` | `(T?) -> bool` | Opsiyonel değerin boş / dolu olduğunu kontrol eder |
| `poke8/16/32/64(addr, val)` | `(uint64, uintN) -> void` | Donanım MMIO adresine **volatile** yazar (örn. VGA `0xB8000`) |
| `peek8/16/32/64(addr)` | `(uint64) -> uintN` | Donanım MMIO adresinden **volatile** okur (APIC/PCI/RAM) |
| `sizeof(Tip)` | `(Type) -> int64` | Derleme zamanında kesin bayt boyutu (`packed struct` destekli) |

---

## 6. DİZİ (`T[]`) VE METİN (`string`) METODLARI

### Dizi (`T[]`) Metodları
| Metod | Dönüş | Açıklama |
|---|---|---|
| `arr.len()` | `int64` | Eleman sayısı |
| `arr.is_empty()` | `bool` | Dizi boş mu? |
| `arr.push(val)` | `void` | Sona eleman ekler (otomatik büyür) |
| `arr.pop()` | `T` | Sondaki elemanı çıkarıp döndürür |
| `arr.first()` / `arr.last()` | `T` | İlk / son elemanı döndürür |
| `arr.contains(val)` | `bool` | Eleman dizide var mı? |
| `arr.reverse()` | `void` | Diziyi yerinde ters çevirir |
| `arr.clear()` | `void` | Diziyi sıfırlar (`len = 0`) |

### Metin (`string`) Metodları
| Metod | Dönüş | Açıklama |
|---|---|---|
| `s.len()` / `s.is_empty()` | `int64` / `bool` | Uzunluk / boş mu |
| `s.trim()` / `s.upper()` / `s.lower()` | `string` | Boşluk kırpma, büyük/küçük harf |
| `s.contains(x)` / `s.starts_with(x)` / `s.ends_with(x)` | `bool` | İçeriyor mu, başlangıç/bitiş kontrolü |
| `s.replace(eski, yeni)` | `string` | Alt metin değiştirme |
| `s.split_left(ayrac)` / `s.split_right(ayrac)` | `string` | İlk ayraçtan sol/sağ parçayı alır |
| `s.substring(bas, uzunluk)` / `s.char_at(i)` | `string` | UTF-8 karakter bazlı alt metin / karakter |
| `s.index_of(aranan)` | `int64` | İlk eşleşen karakter indeksi (yoksa `-1`) |
| `s.repeat(n)` / `s.reverse()` / `s.pop_char()` | `string` | Tekrarla, ters çevir, son karakteri sil |
| `s.to_int()` / `s.to_float()` | `int64` / `float64` | Metni sayıya çevirir |

---

## 7. STANDART KÜTÜPHANE (26 NATIVE NAMESPACE — 4'Ü %100 FREESTANDING OS-DEV!)

### 1. `math` — Matematik
`sqrt`, `sin`, `cos`, `tan`, `abs`, `floor`, `ceil`, `round`, `pow`, `pow_int`, `min`, `max`, `log`, `exp`, `clamp`, `lerp`, `sign`, `pi`, `e`, `abs_int`, `min_int`, `max_int`, `gcd`, `lcm`

### 2. `time` — Zaman & Yüksek Çözünürlüklü Sayaç
`now_ms() -> int64`, `now_sec() -> int64`, `perf_ns() -> int64`, `sleep_ms(ms: int64)`

### 3. `random` — Rastgele Sayı Üreteci
`seed(s: int64)`, `int() -> int64`, `range(min, max) -> int64`, `float() -> float64`

### 4. `string` — Metin İşlemleri
`len`, `concat`, `equals`, `contains`, `starts_with`, `ends_with`, `replace`, `pop_char`, `split_left`, `split_right`, `repeat`, `reverse`, `substring`, `index_of`, `char_at`, `to_int`, `to_float`, `from_int`, `from_float`, `upper`, `lower`, `trim`

### 5. `filesystem` — Dosya ve Klasör Sistemi
`exists`, `read_text`, `write_text`, `append_text`, `create_file`, `delete_file`, `create_dir`, `list_dir`, `file_size`, `copy_file`

### 6. `system` — İşletim Sistemi, Konsol & Kabuk
`os_name`, `arch`, `cwd`, `env_get`, `read_line`, `exec`, `args`, `platform_info`, `cpu_count`, `exit`

### 7. `crypto` — Kriptografi, Hash & Kodlama *(v0.3.0 YENİ!)*
- `crypto.sha256(text) -> string` (gerçek FIPS 180-4 SHA-256 hex)
- `crypto.fnv1a(text) -> int64` (64-bit hızlı hash)
- `crypto.base64_encode(text) -> string`, `crypto.base64_decode(b64) -> string`
- `crypto.hex_encode(text) -> string`, `crypto.hex_decode(hex) -> string`
- `crypto.uuid_v4() -> string` (RFC 4122 benzersiz UUID v4)

### 8. `memory` & 9. `process` — Güvenli Süreç Bilgisi (Read-Only)
- `memory.get(proc_name) -> bool`, `memory.pid() -> int64`, `memory.is_running() -> bool`, `memory.status() -> string`, `memory.info() -> string`
- `process.exists(name) -> bool`, `process.current_pid() -> int64`, `process.list() -> string`, `process.start(cmd, args) -> int64`

### 10. `ui` — Native Win32 Masaüstü Arayüzü (DPI Destekli)
`ui.window("Başlık") { ... }`, `ui.button("Tıkla") { ... }`, `size`, `background`, `menu`, `row`, `column`, `text`, `input`, `checkbox`, `slider`, `progress`, `dropdown`, `panel`, `tabs`, `image`, `input_value`, `slider_value`, `checkbox_value`, `set_text`, `set_progress`

### 11. `graphics` — Canlı 2D Pencere & Framebuffer Çizimi (Türkçe Font Destekli!)
`window`, `is_open`, `present`, `close`, `mouse_x`, `mouse_y`, `mouse_down`, `poll_chars`, `canvas_new`, `clear`, `clear_rgb`, `set_pixel`, `set_pixel_rgb`, `fill_rect`, `draw_rect`, `draw_circle`, `draw_line`, `draw_text` (`Ç Ğ İ ı Ö Ş Ü` & `\n` destekli!), `save_bmp`, `canvas_free`

### 12. `keyboard` & 13. `mouse` — Canlı Donanım Girişi
`keyboard.is_key_down(vk: int32) -> bool`, `mouse.x()`, `mouse.y()`, `mouse.is_left_down()`, `mouse.is_right_down()`

### 14. `collections` — Yüksek Performanslı Veri Yapıları
- **HashMap**: `map_new`, `map_set`, `map_get`, `map_has`, `map_remove`, `map_len`, `map_free`
- **HashSet**: `set_new`, `set_add`, `set_has`, `set_remove`, `set_len`
- **Queue (FIFO)**: `queue_new`, `queue_push`, `queue_pop`, `queue_len`
- **Stack (LIFO)**: `stack_new`, `stack_push`, `stack_pop`, `stack_len`
- **LinkedList**: `list_new`, `list_push_back`, `list_push_front`, `list_pop_front`, `list_len`
- **BinaryHeap (Max-Heap)**: `heap_new`, `heap_push`, `heap_pop`, `heap_len`

### 15. `json` — JSON Okuma & Oluşturma
`parse_valid`, `get_string`, `get_int`, `get_bool`, `object_new`, `object_set_str`, `object_set_int`, `object_to_string`, `object_free`

### 16. `thread` — Çoklu İş Parçacığı & Atomikler
`spawn`, `join`, `current_id`, `sleep_ms`, `atomic_new`, `atomic_add`, `atomic_load`, `atomic_store`

### 17. `network` — Native TCP Soketleri & HTTP/1.1 *(v0.3.0 YENİ!)*
`tcp_listen`, `tcp_accept`, `tcp_connect`, `tcp_send`, `tcp_recv`, `tcp_close`, `http_get(url) -> string`, `http_post(url, body) -> string`

### 18. `database` — Kalıcı Disk Anahtar-Değer Veritabanı
`open`, `put`, `get`, `has`, `delete`, `count`, `save`, `close`

### 19. `hardware` — Donanım Telemetrisi
`cpu_cores() -> int64`, `total_ram_mb() -> int64`, `avail_ram_mb() -> int64`, `arch() -> string`

### 20. `audio` — Ses Sentezleyici
`write_sine_wav(path, freq_hz, duration_ms) -> bool`, `beep(freq_hz, duration_ms) -> bool`

### 21. `debug` — Hata Ayıklama
`debug.assert(cond: bool, msg: string)`

### 22. `ai` — Tam Yapay Zeka & Derin Öğrenme Motoru
- **Sıfırdan GPT Transformer Dil Modeli (BPE + Multi-Head Attention + Backprop + AdamW + `.aerogpt`):**  
  `gpt_new`, `gpt_add_pair`, `gpt_load_dataset`, `gpt_build_vocab`, `gpt_set_lr`, `gpt_step`, `gpt_train`, `gpt_reply`, `gpt_param_count`, `gpt_vocab_size`, `gpt_corpus_len`, `gpt_epoch`, `gpt_last_loss`, `gpt_save`, `gpt_load`, `gpt_draw_attention`, `gpt_free`
- **MLP Sinir Ağı (Adam + Backprop + Canlı Beyin Çizimi + `.aeromodel`):**  
  `net_new`, `net_add_layer`, `mlp_new`, `mlp_set_lr`, `dataset_new`, `dataset_add`, `dataset_add2_1`, `dataset_len`, `mlp_train`, `mlp_step`, `mlp_predict`, `mlp_predict2`, `mlp_predict_class`, `mlp_layer_count`, `mlp_layer_size`, `mlp_weight`, `mlp_activation`, `draw_brain`, `mlp_save`, `mlp_load`, `mlp_free`, `dataset_free`
- **500.000-Nöronlu Nöroevrim (Oyun AI):**  
  `evo_new`, `evo_think`, `evo_set_fitness`, `evo_next_gen`, `evo_neuron_count`, `evo_synapse_count`, `evo_generation`, `evo_best_fitness`, `evo_draw_brain`, `evo_free`
- **Tensör & Matris Matematiği:**  
  `tensor_new`, `tensor_rand`, `tensor_set`, `tensor_get`, `tensor_matmul`, `tensor_add`, `tensor_relu`, `tensor_softmax`, `tensor_dot`, `tensor_cosine_sim`, `tensor_free`
- **Offline TF-IDF Chatbot:**  
  `bot_new`, `bot_learn`, `bot_train`, `bot_reply`, `bot_confidence`, `bot_intent`, `bot_save`, `bot_load`, `bot_free`
- **Q-Learning (Pekiştirmeli Öğrenme):**  
  `qlearn_new`, `qlearn_choose`, `qlearn_update`, `qlearn_best`, `qlearn_free`
- **Yerel GPU LLM Köprüsü (Opsiyonel Ollama/HTTP):**  
  `llm_available`, `llm_new`, `llm_set_host`, `llm_chat`, `llm_clear`, `llm_free`

### 23. `cpu` — Çıplak Donanım x86_64 CPU & I/O Portları *(Freestanding — Sıfır Runtime!)*
- Kesme & İşlemci: `cpu.hlt()`, `cpu.cli()`, `cpu.sti()`, `cpu.nop()`, `cpu.pause()`, `cpu.io_wait()`, `cpu.reboot()`
- Sayıcı & Kontrol Yazmaçları: `cpu.rdtsc() -> uint64`, `cpu.read_cr0() -> uint64`, `cpu.read_cr2() -> uint64`, `cpu.read_cr3() -> uint64`, `cpu.write_cr3(pml4: uint64)`
- Donanım I/O Portları: `cpu.out8(port, val)`, `cpu.in8(port) -> uint8`, `cpu.out16(port, val)`, `cpu.in16(port) -> uint16`, `cpu.out32(port, val)`, `cpu.in32(port) -> uint32`

### 24. `vga` — Bare-Metal 80×25 VGA Ekran Sürücüsü (`0xB8000`) *(Freestanding)*
- `vga.color(fg: uint8, bg: uint8) -> uint8`
- `vga.clear(color: uint8)`, `vga.put_at(x, y, ch, color)`, `vga.print_at(x, y, text, color)`, `vga.cursor(x, y)`

### 25. `serial` — Bare-Metal COM1 (`0x3F8`) UART Seri Port Sürücüsü *(Freestanding)*
- `serial.init()`, `serial.write_byte(b: uint8)`, `serial.print(text)`, `serial.println(text)`

### 26. `ps2` — Bare-Metal PS/2 Klavye Denetleyicisi (`0x64` / `0x60`) *(Freestanding)*
- `ps2.has_key() -> bool`, `ps2.read_scancode() -> uint8`

---

## 8. ARC DERLEME YAPILANDIRMASI (`.arc` — EXE, DLL, SYS, OBJ & BOOTABLE OS ISO!)

| `file_type` | `mode` | `target` | Üretilen Gerçek İkili |
|---|---|---|---|
| `"exe"` | `"console"` / `"gui"` | `"x86_64-pc-windows-msvc"` | Windows PE32+ x64 Çalıştırılabilir (`.exe`) |
| `"dll"` | `"library"` | `"x86_64-pc-windows-msvc"` | Windows PE32+ x64 Dinamik Kütüphane (`.dll` + `.lib`) |
| `"sys"` | `"driver"` | `"x86_64-pc-windows-msvc"` | Native Windows Çekirdek Sürücüsü (`IMAGE_SUBSYSTEM_NATIVE`, `/DRIVER`, sıfır user-mode DLL!) |
| `"obj"` | `"object"` | `"x86_64-pc-windows-msvc"` | Native x86_64 COFF Relocatable Object (`.obj`) |
| `"iso"` | `"kernel"` / `"os"` | `"x86_64-unknown-none-elf"` | Önyüklenebilir 64-Bit Long Mode ISO 9660 + El Torito İşletim Sistemi İmajı (`.iso`) |

Örnek İşletim Sistemi (`os.arc`):
```arc
source = "aero_os_kernel.ar"
output = "build/AeroOS.iso"
file_type = "iso"
mode = "kernel"
optimization = "release"
target = "x86_64-unknown-none-elf"
volume_label = "AERO_OS"
```

Örnek Windows Çekirdek Sürücüsü (`driver.arc`):
```arc
source = "aero_driver.ar"
output = "build/AeroDriver.sys"
file_type = "sys"
mode = "driver"
optimization = "release"
```

---

## 9. AERO CLI KOMUTLARI

| Komut | Görev |
|---|---|
| `aero dosya.ar` | Kaynağı native x64 `.exe`'ye derler (önceden değişmediyse önbellekten anında açar) ve çalıştırır |
| `aero run dosya.ar` | Native geçici `.exe` üretip çalıştırır |
| `aero build [build.arc]` / `aero build.arc` | `.arc` ayarlarına göre EXE veya DLL üretir |
| `aero check dosya.ar` | Derleme öncesi tam söz dizimi & tür kontrolü yapar |
| `aero clean` | Build çıktılarını temizler |
| `aero version` | AERO, LLVM ve Linker sürümlerini gösterir |
| `aero help` | Yardım metnini gösterir |

---

## 10. HATA KODLARI ÖZETİ

| Kod | Kategori | Anlam |
|---|---|---|
| `E001` | Semantic | Tanımsız değişken veya sembol |
| `E002` | Semantic | Yasaklı `show` kullanımı (`print` kullanın) |
| `E101`–`E106` | Lexer | Geçersiz karakter, kapatılmamış yorum/string/sayı |
| `E201`–`E206` | Parser | Beklenmeyen sözdizimi veya eksik parantez/blok |
| `E301`–`E319` | Type / Semantic | Tür uyuşmazlığı, argüman sayısı, `unsafe` dışı pointer, `const` yeniden atama (`E319`) |
| `E401`–`E403` | IR / Codegen | Çözülemeyen çağrı veya uygulanmamış runtime fonksiyonu |
| `E501`–`E599` | Linker / ARC | Linker hatası veya geçersiz `.arc` yapılandırması |
| `E701`–`E704` | Runtime | Güvenli dosya oluşturma (`add file to:`) hatası |

---

## 11. GÜVENLİ MODLAMA VE SANDBOX BELLEK EDİTLEME (`use modding`, `use memedit`)

> Detaylı güvenlik mimarisi ve tam örnekler için bkz: `docs/AERO_MODDING_AND_MEMEDIT_SPEC.md` ve `examples/safe_modding_demo.ar`.

### `use modding` (Yetki Tabanlı Güvenli Modlama SDK'sı)
| Fonksiyon | Görev |
|---|---|
| `modding.expose_int(k, v, min, max, rw)` | Host uygulamanın modlara `min..max` sınırlı `int64` alan açması |
| `modding.expose_float(k, v, min, max, rw)` | `min..max` sınırlı `float64` alan açma |
| `modding.expose_bool(k, v, rw)` / `expose_str` | `bool` veya `string` alan açma |
| `modding.get_int / get_float / get_bool / get_str` | Yetki kontrollü (`state:read`) state okuma |
| `modding.set_int / set_float / set_bool / set_str` | Yetki (`state:write`), RO kilidi ve clamp denetimli yazma |
| `modding.register_mod(id, ad, ver, yazar, yetkiler)` | Yetki listesiyle mod kaydı (`state:read,state:write,event:hook,event:emit,mem:read,mem:write,patch:apply`) |
| `modding.begin_mod(id)` / `end_mod()` / `active_mod()` | Mod sandbox bağlamına girme / çıkma |
| `modding.enable_mod(id, bool)` / `is_enabled` / `require_mod` | Mod aç/kapa ve bağımlılık kontrolü |
| `modding.on(olay, fn(int))` / `on_notify(olay, fn())` | Derleme zamanı ABI kontrollü olay aboneliği |
| `modding.on_filter(kanca, oncelik, fn(int)->int)` | Öncelik sıralı native değer dönüştürme zinciri |
| `modding.emit` / `emit_notify` / `emit_filter` / `unhook` | Olay/filtre tetikleme ve kaldırma |
| `modding.snapshot_state()` / `rollback_state(id)` | Atomik state yedeği alma ve geri dönme |
| `modding.load_patch_file("dosya.amod")` | Kod enjeksiyonu olmadan bildirimci `.amod` yama uygulama (strict modda otomatik rollback) |
| `modding.audit_log()` / `violation_count()` / `reset()` | Güvenlik denetim günlüğü ve engellenen ihlal sayacı |

### `use memedit` (Sınır Kontrollü Sandbox Bellek & Save-File Editörü)
| Fonksiyon | Görev |
|---|---|
| `memedit.alloc(boyut)` / `free(buf)` / `size(buf)` | Uygulama içi sınır korumalı (maks. 256 MiB) sandbox buffer |
| `memedit.load_file(yol)` / `save_file(buf, yol, yedek)` | Yerel kayıt (`.sav`/`.dat`) dosyası yükleme & `.bak` yedekli kaydetme |
| `memedit.set_readonly(buf, ro)` / `is_readonly` / `sha256` | Salt-okunur koruma kilidi ve SHA-256 bütünlük özeti |
| `memedit.read_u8 / i32 / i64 / f32 / f64 / str` | Sınır kontrollü little-endian okuma |
| `memedit.write_u8 / i32 / i64 / f32 / f64 / str` | Sınır, yetki ve undo kayıtlı güvenli yazma |
| `memedit.patch_bytes(buf, off, "DE AD BE EF")` | Undo kayıtlı hex bayt yaması |
| `memedit.hex_dump(buf, off, len)` | Klasik hex + ASCII bellek görünümü |
| `memedit.scan_i32 / i64 / f32 / f64` | Buffer içi değer taraması |
| `memedit.scan_pattern(buf, "DE AD ?? EF")` | `??` wildcard destekli AOB kalıp tarayıcı |
| `memedit.next_scan_i32 / changed / unchanged / increased / decreased` | Çok aşamalı adres daraltma |
| `memedit.scan_count(s)` / `scan_get(s, idx)` / `scan_free(s)` | Tarama sonuçlarına güvenli erişim |
| `memedit.snapshot(buf)` / `restore(buf, snap)` / `diff_count` / `diff_summary` | Anlık görüntü, bayt fark raporu ve tam geri alma |
| `memedit.undo(buf)` / `undo_depth(buf)` | Adım adım geri alma yığını |
