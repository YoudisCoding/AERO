# AERO Studio — Official VS Code Extension (`v0.2.0`)

**AERO — Advanced Engineering Runtime Environment**  
*Less Code. More Possibilities.*

## Tek Tıkla Kurulum (Windows)
Bu klasörün içindeki **`install-aero-studio.bat`** dosyasına çift tıklayın:
- VS Code algılanırsa `aero-studio-0.2.0.vsix` paketi resmi olarak `code --install-extension` ile kurulur.
- `code` komutu PATH'te değilse eklenti dosyaları doğrudan `%USERPROFILE%\.vscode\extensions\aero-lang.aero-studio-0.2.0` dizinine kurulur.
- Kaldırmak için **`uninstall-aero-studio.bat`** dosyasını çalıştırın.

## Özellikler (`v0.2.0`)
- `.ar`, `.arc` ve `.arh` (ayrılmış) sözdizimi renklendirme
- 20/20 standart kütüphane namespace'i için IntelliSense & Hover dokümantasyonu
- Signature Help, Kod Biçimlendirici (Formatter), Go to Definition, Find All References, Rename Symbol, Semantic Highlighting
- `aero check` ile canlı Problems paneli hata bildirimi
- AERO Project Explorer yan paneli ve Komut Paleti entegrasyonu (`Build`, `Run`, `Check`, `Clean`, `New Project`)
