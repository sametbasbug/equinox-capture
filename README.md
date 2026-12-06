# Equinox Capture

Lightshot tarzı, yerel ekran yakalama aracı. **Geliştirme prototipi; son kullanıcı paketi değildir.**

## Akış

- Tray/menü çubuğundan **Alan yakala** veya macOS’ta **⌘⇧2**, Windows’ta **Ctrl+Shift+2**.
- Alanı sürükle; seçili alanı taşı veya tutamaçlarından boyutlandır. Kalem, ok, çizgi, dikdörtgen, elips, metin ve pikselleştirme var.
- **Kopyala** veya Enter görüntüyü panoya gönderir; **Kaydet** PNG olarak kaydeder.
- **Metni al** seçilen orijinal alanda Türkçe ve İngilizce OCR yapar ve metni panoya yazar. OCR için görüntü internete gönderilmez.
- **Esc** seçimi iptal eder. Yerel bellekteki yakalama, seçimden çıkınca bırakılır.

## Geliştirme

Node.js 22.12+ (ya da 24+), Rust stable ve [Tauri platform ön koşulları](https://v2.tauri.app/start/prerequisites/) gerekir.

```sh
npm ci
npm test
npm run tauri -- dev
```

Mac debug uygulaması: `npm run tauri -- build --debug --bundles app`. İmzasız yerel test çıktısı gerekirse ad hoc imzalanabilir; bu, dağıtım imzasının yerine geçmez. macOS 14+ ekran yakalama ScreenCaptureKit ve Ekran Kaydı izni kullanır. Windows yakalama yolu XCap kullanır. `EQUINOX_CAPTURE_DEMO=1` ile debug binary çalıştırılırsa masaüstü yerine sabit test görseli kullanılır.

Türkçe/İngilizce [tessdata_fast 4.1.0](https://github.com/tesseract-ocr/tessdata_fast/tree/4.1.0) veri dosyaları ve lisans pakete dahil. Prototip yerel Tesseract 5'i kullanır; motor ve dinamik bağımlılıkları henüz kurulum paketine dahil değildir. macOS prototipi varsayılan Homebrew konumlarına, Windows prototipi standart Tesseract-OCR kurulum dizinlerine bakar.

## Mac mini ilk doğrulaması

Apple Silicon üzerinde debug uygulama derlendi. ScreenCaptureKit gerçek ekranı alıp seçim penceresini açtı; Esc pencereyi kapattı. Sabit test görselinde alan seçme, ok çizme, PNG dışa aktarma ve uygulama içinden Türkçe/İngilizce OCR doğrulandı. Saf koordinat dönüşümü ve sınır testleri geçti. Etkileşimli debug kontrolünde OCR kullanıcının panosuna dokunmaz; normal mod metni panoya yazar. Windows canlı doğrulaması, gerçek ortamda kısayoldan yakalama ve pano uçtan uca kontrolü henüz yapılmadı.

## Sürüm öncesi

- Gerçek ekran yakalama: Windows ve macOS'ta canlı test; karışık DPI, ekran dizilimi, tam ekran ve kısayol çakışmaları.
- Açık/koyu palet ve kısayol ayarı.
- Tesseract çalıştırılabilir dosyası ve bağımlılıklarını iki platformda paketleme; çevrimdışı kurulum testi.
- Gecikme, bellek ve OCR doğruluğu ölçümleri; imzalı paketler ve ARM64/x64 testleri.

Hesap, bulut, telemetri, sohbet veya ajan kolu yok.
