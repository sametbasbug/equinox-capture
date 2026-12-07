<img src="docs/banner.webp" alt="Equinox Capture" width="100%">

<h1 align="center">Equinox Capture</h1>
<p align="center">Windows ve macOS için sade, yerel ekran yakalama aracı.</p>
<p align="center">
  <a href="https://github.com/sametbasbug/equinox-capture/releases/tag/v0.1.0">İndir</a> ·
  <a href="docs/README.en.md">English</a> ·
  <a href="CONTRIBUTING.md">Katkı ver</a> ·
  <a href="LICENSE">AGPL-3.0</a>
</p>

Bir alan seç, işaretle, panoya kopyala veya PNG/JPEG olarak kaydet. **Metni al**, seçtiğin görüntüdeki metni çevrimdışı okur. Ekran görüntüleri ve tanınan metin cihazdan çıkmaz. Hesap veya telemetri yok.

![Örnek masaüstünde alan seçimi ve işaretleme araç çubuğu](docs/capture-preview.png)

## İndir

[Equinox Capture v0.1.0](https://github.com/sametbasbug/equinox-capture/releases/tag/v0.1.0) sayfasında, **Assets** bölümünden cihazına uygun paketi seç. GitHub hesabı gerekmez.

| Platform | Paket |
|---|---|
| Windows x64 | Kurulum dosyası veya taşınabilir ZIP. Taşınabilir sürümde ZIP’in tamamını çıkar ve uygulamayı çalıştır. Windows’ta WebView2 gerekir. |
| macOS 14+ | İşlemcine uygun Apple Silicon (arm64) veya Intel (x64) ZIP’i. Arşivi aç ve uygulamayı Applications klasörüne taşı. İlk yakalamada Ekran Kaydı izni gerekir. |

Windows ARM64 için ayrı paket yok. İlk sürüm, dağıtım sertifikasıyla imzalanmamış ve macOS’ta noter onayı almamıştır; işletim sistemi uyarı gösterebilir. Paketleri yalnızca yukarıdaki resmi GitHub sürümünden indir. SHA-256 özetleri sürüm dosyalarıyla birlikte verilir.

## Kullanım

| İşlem | Kısayol veya düğme |
|---|---|
| Alan yakala | Windows: `Ctrl+Shift+2` · macOS: `⌘⇧2` · veya sistem tepsisi/menü çubuğu |
| Görüntüyü kopyala | **Kopyala** veya `Enter` |
| Seçimi anında panoya al | Alanı sürüklerken Windows’ta `Ctrl`, macOS’ta `⌘` basılı tut |
| Görüntüyü kaydet | **Kaydet** veya `Ctrl/Cmd+S` |
| Ekranın tamamını seç | `Ctrl/Cmd+A` |
| Metni kopyala | **Metni al** |
| Seçimden çık | `Esc` |

Seçimi içinden sürükleyerek taşı, tutamaçlarından sürükleyerek yeniden boyutlandır. Kalem, ok, çizgi, dikdörtgen, elips, metin, pikselleştirme ve geri alma araç çubuğunda. Windows’ta tepsi simgesine sol tıklamak alan seçiciyi, sağ tıklamak menüyü açar.

**Ayarlar** menüsünden kısayolları, kayıt klasörünü, PNG/JPEG biçimini, doğrudan kaydetmeyi, imleç görünürlüğünü veya arayüz dilini değiştirebilirsin. Windows’ta `Numpad 5` kısayolu iki Num Lock durumunda da çalışır. İstersen ayrı bir **Tam ekranı kaydet** kısayolu atayıp imlecin bulunduğu ekranı açılır pencere olmadan kaydedebilirsin.

### Çevrimdışı OCR

Türkçe ve İngilizce hazır gelir. **Ayarlar → Metin tanıma → Dil paketleri** bölümünden Japonca, Korece, Basitleştirilmiş Çince ve Geleneksel Çinceyi ayrı ayrı indirebilirsin. Bir kez indirilen dil çevrimdışı çalışır. Arayüz dili ile OCR dili birbirinden bağımsızdır.

Küçük seçimler daha iyi tanınması için yalnızca OCR sırasında büyütülür. Ekran genişliği yüzünden kırıldığı belirgin olan satırlar aynı paragrafta birleştirilir; belirsiz satır sonları olduğu gibi kalır.

## Geliştirme ve destek

Arayüz TypeScript ve Canvas, masaüstü katmanı Rust ve Tauri 2 ile yazıldı. Yakalama macOS’ta ScreenCaptureKit, Windows’ta XCap kullanır.

- [Katkı ve yerel derleme rehberi](CONTRIBUTING.md)
- [Hata bildir veya özellik öner](https://github.com/sametbasbug/equinox-capture/issues/new/choose)
- [Güvenlik açığını özel bildir](SECURITY.md)
- [Lisans ve üçüncü taraf bildirimleri](THIRD_PARTY_NOTICES.md)

Equinox Capture, [GNU AGPL v3.0](LICENSE) lisansıyla dağıtılır. Üçüncü taraf bileşenleri kendi lisanslarını korur.
