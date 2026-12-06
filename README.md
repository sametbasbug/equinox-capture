<p align="center"><img src="src-tauri/icons/icon.png" alt="" width="72" height="72"></p>
<h1 align="center">Equinox Capture</h1>
<p align="center">Windows ve macOS için sade, yerel ekran yakalama aracı.</p>
<p align="center">
  <a href="https://github.com/sametbasbug/equinox-capture/actions/workflows/check.yml"><img alt="Windows ve macOS derleme kontrolleri" src="https://github.com/sametbasbug/equinox-capture/actions/workflows/check.yml/badge.svg?branch=main"></a>
  · <a href="docs/README.en.md">English</a>
</p>

![Equinox Capture alan seçimi ve düzenleme araç çubuğu](docs/capture-preview.png)

*Uygulamanın arayüzü, örnek masaüstü üzerinde.*

Bir alan seç, gerekiyorsa işaretle, sonra panoya kopyala ya da PNG olarak kaydet.
**Metni al**, seçtiğin görüntüdeki Türkçe ve İngilizce metni panoya kopyalar. Görüntü veya metin internete gönderilmez; hesap ya da telemetri yoktur.

## Önizlemeyi dene

**Windows x64:** [Windows preview](https://github.com/sametbasbug/equinox-capture/actions/workflows/windows-preview.yml) sayfasındaki başarılı bir çalıştırmadan `equinox-capture-windows-x64-preview` çıktısını indir. ZIP'in tamamını çıkar ve `portable/equinox-capture.exe` dosyasını çalıştır. OCR motoru ve iki dil dosyası dahildir; ayrıca Tesseract kurmak gerekmez.

**macOS 14+:** Şimdilik [kaynak koddan çalıştır](#geliştirme). İlk ekran yakalamada Ekran Kaydı izni gerekir. macOS’ta OCR için şimdilik Homebrew Tesseract kullanılır; motor paketleme henüz tamamlanmadı.

Bu bir geliştirme önizlemesi. Test paketleri imzasızdır; test edilen makineler dışında, özellikle farklı DPI’lı ekranlarda ve ARM64 Windows’ta, uyumluluk henüz doğrulanmadı.

## Kullanım

| İşlem | Kısayol veya düğme |
| --- | --- |
| Alan yakala | Windows: `Ctrl+Shift+2` · macOS: `⌘⇧2` · ya da sistem tepsisi/menü çubuğu |
| Görüntüyü kopyala | **Kopyala** veya `Enter` |
| PNG kaydet | **Kaydet** |
| Metni kopyala | **Metni al** |
| Seçimden çık | `Esc` |

Seçimi taşımak için içinden, boyutlandırmak için tutamaçlarından sürükle. Araç çubuğunda kalem, ok, çizgi, dikdörtgen, elips, metin, pikselleştirme ve geri alma var.

## Geliştirme

[Tauri 2](https://v2.tauri.app/start/prerequisites/) ön koşulları, Rust stable ve Node.js 24 gerekir. Arayüz TypeScript ve Canvas, masaüstü katmanı Rust ile yazıldı. Yakalamada macOS ScreenCaptureKit, Windows XCap kullanıyor.

```sh
npm ci
npm test
npm run tauri -- dev
```

OCR, [Tesseract](https://github.com/tesseract-ocr/tesseract) ve [tessdata_fast 4.1.0](https://github.com/tesseract-ocr/tessdata_fast/tree/4.1.0) kullanıyor. Dil verilerinin lisansı [depoda](src-tauri/ocr/LICENSE); Windows paketi motorun ve bağımlılıklarının bildirimlerini de içerir.

Bir sorun bulduysan [issue aç](https://github.com/sametbasbug/equinox-capture/issues/new/choose). Sürüm veya derleme bağlantısını, işletim sistemini ve sorunu tekrar oluşturma adımlarını ekle.
