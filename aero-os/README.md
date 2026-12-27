# AERO-OS v0.2 — Frutiger Aero 8 MB Eco 64-Bit İşletim Sistemi

**AERO-OS v0.2**, tamamen sıfırdan **AERO** dili ile yazılmış, 64-bit Long Mode + VBE 32-bit grafik arayüzü üzerinde çalışan ve **yalnızca 8 MB RAM** ile akıcı şekilde gezinebileceğin bağımsız bir işletim sistemidir.

## Neler Var?

- **Türkçe Q Klavye (Varsayılan):** `"` tuşu doğrudan `ESC` altında (`0x29`), `=`, `(`, `)`, `+`, `-`, `*`, `/` ve `ç ğ ı İ ö ş ü` harfleri tam destekli. Görev çubuğundaki `TR/US` düğmesinden veya `keymap tr`/`keymap us` ile anında geçiş.
- **İlk Kurulum Sihirbazı (OOBE) + Pikselli Frutiger Aero Yeşil Maskot:** Yüklediğin yeşil cam karakterin 40×48 (3× ölçekli 120×144 px) pikselli hali seni karşılar; kullanıcı adı, isteğe bağlı şifre (*"Şifre İstemiyorum"* ile atlanabilir) ve kullanım amacını sorar.
- **8 MB Eco RAM Mimarisi:** Çekirdek + sayfa tabloları + 800×600×32bpp çift tampon (double buffer) + önbellekli Frutiger Aero duvar kağıdı + RAMFS + 3 uygulama toplam **< 7.75 MiB** tavan altında çalışır (~4.0 MB aktif kullanım, 8 MB VM ile rahatça açılır!).
- **Frutiger Aero Masaüstü & Duvar Kağıdı:** Canlı tropik mavi gökyüzü, gün ışığı parlaması, aurora şeritleri, yeşil tepeler ve cam baloncuklar; yarı saydam Aero Glass pencereler, Başlat Menüsü, PS/2 Fare + `F1..F4` kısayolları.
- **3 Yerleşik Uygulama:**
  1. **AeroChrome** (`F1`): Chromium arayüzünden ilham alan, **< 32 KiB RAM** harcayan ultra-hafif yerel HTML-lite tarayıcı (`aero://home`, `aero://docs`, `aero://ram`, `aero://about`, `file://index.html` + tıklanabilir linkler).
  2. **Dosya Gezgini** (`F2`): 96 KiB RAMFS dosya yöneticisi — dosya önizleme, `+ Yeni Not`, `Sil`, `.ar` betiklerini doğrudan Komut İsteminde ve `.html` sayfalarını doğrudan AeroChrome'da açma!
  3. **Komut İstemi** (`F3`): Çekirdek içi AERO komut ve betik motoru (`print`, `set`, `vars`, `is`, `if`, `loop`, `ls`, `cat`, `write`, `rm`, `run merhaba.ar`, `mem`, `sysinfo`, `keymap tr/us`).

## Başlatma (8 MB RAM ile Test!)

```powershell
# QEMU (8 MB RAM ile):
qemu-system-x86_64 -cdrom build/AeroOS.iso -m 8M

# VirtualBox / VMware:
# Other (64-bit) VM, Legacy BIOS, 8 MB - 64 MB RAM, VBoxVGA / VMSVGA ekran kartı
# Optik sürücüye build/AeroOS.iso dosyasını bağla ve başlat!
```
