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

**macOS 14+:** [macOS preview](https://github.com/sametbasbug/equinox-capture/actions/workflows/macos-preview.yml) çıktılarında Apple Silicon (arm64) veya Intel (x64) paketini seç. Çıktının içindeki ZIP’i aç; OCR motoru ve iki dil dosyası uygulamaya dahildir. İlk ekran yakalamada Ekran Kaydı izni gerekir.

İki platformda da alan yakalama, işaretleme, PNG kaydetme, panoya kopyalama ve çevrimdışı OCR aynı araç çubuğunda yer alır.

Bu bir geliştirme önizlemesi. Test paketleri imzasızdır; test edilen makineler dışında, özellikle farklı DPI’lı ekranlarda ve ARM64 Windows’ta, uyumluluk henüz doğrulanmadı.

Menü çubuğundaki veya sistem tepsisindeki **Ayarlar…** menüsünden tek tuş veya tuş birleşimi kaydedebilir (ör. Numpad 5), seçim biter bitmez panoya kopyalamayı açabilir, kayıt klasörü ve PNG/JPEG biçimini seçebilir, kaydetme penceresini atlayabilir ve OCR dilini değiştirebilirsin. Windows’ta Numpad 5, Num Lock açıkken de kapalıyken de aynı kısayol olarak kaydedilir.

İstersen son seçilen alanı aynı ekran düzeninde yeniden açabilir veya görüntüye fare imlecini dahil edebilirsin. **Tam ekranı kaydet** için ayrı bir tuş atayıp kayıt klasörü seçtiğinde, imlecin bulunduğu ekran seçim penceresi açılmadan o klasöre kaydedilir. Arayüz dili (Türkçe veya İngilizce), OCR dilinden bağımsızdır.

Türkçe ve İngilizce OCR hazır gelir. **Ayarlar → Metin tanıma → Dil paketleri** bölümünden Japonca, Korece, Basitleştirilmiş Çince veya Geleneksel Çinceyi indirip tanıma dili olarak seçebilirsin. İlk indirmeden sonra OCR çevrimdışı çalışır; görüntüler cihazdan çıkmaz.

## Kullanım

Windows’ta Capture tepsi simgesine sol tıklamak alan seçiciyi açar; sağ tıklamak menüyü açar.

| İşlem | Kısayol veya düğme |
| --- | --- |
| Alan yakala | Windows: `Ctrl+Shift+2` · macOS: `⌘⇧2` · ya da sistem tepsisi/menü çubuğu |
| Görüntüyü kopyala | **Kopyala** veya `Enter` |
| Seçimi anında panoya al | Windows: `Ctrl` · macOS: `⌘` basılıyken alanı sürükle |
| Görüntüyü kaydet | **Kaydet** veya `Ctrl/Cmd+S` |
| Ekranın tamamını seç | `Ctrl/Cmd+A` |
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

macOS’ta doğrudan kaynak koddan çalışırken, paketlenmiş motor yoksa yerel Homebrew Tesseract kullanılabilir. Önizleme paketlerinde bu kurulum gerekmez.

Günlük geliştirmede `npm test` ve `npm run build` çalıştır. PR, Windows ve macOS derleme kontrollerini yapar. Windows için **Run workflow** varsayılan olarak portable paketi üretir. Kurulum dosyası ve kurulum/kaldırma testi gerektiğinde **Also build and test the NSIS installer** kutusunu işaretle. İlgili girdiler değiştiğinde `main` Windows derleme ve OCR önbelleklerini hazırlar; otomatik olarak paket yayımlamaz.

OCR, [Tesseract](https://github.com/tesseract-ocr/tesseract) ve [tessdata_fast 4.1.0](https://github.com/tesseract-ocr/tessdata_fast/tree/4.1.0) kullanıyor. Dil verilerinin lisansı [depoda](src-tauri/ocr/LICENSE); paketler motorun ve bağımlılıklarının bildirimlerini de içerir. İsteğe bağlı modeller [Tesseract’ın sabitlenmiş model kaynağından](https://github.com/tesseract-ocr/tessdata_fast/tree/87416418657359cb625c412a48b6e1d6d41c29bd) alınır ve SHA-256 ile doğrulanır.

Bir sorun bulduysan [issue aç](https://github.com/sametbasbug/equinox-capture/issues/new/choose). Sürüm veya derleme bağlantısını, işletim sistemini ve sorunu tekrar oluşturma adımlarını ekle.
