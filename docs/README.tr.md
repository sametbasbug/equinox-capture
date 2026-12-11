<div align="center">
  <img src="banner.webp" alt="Equinox Capture" width="100%" />

  <p>Windows ve macOS için hızlı ekran yakalama, işaretleme ve çevrimdışı OCR.</p>

  [![GitHub Release](https://img.shields.io/github/v/release/sametbasbug/equinox-capture?label=Release&color=7358e8)](https://github.com/sametbasbug/equinox-capture/releases/latest) [![CI](https://github.com/sametbasbug/equinox-capture/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/sametbasbug/equinox-capture/actions/workflows/ci.yml) [![Lisans: AGPL-3.0](https://img.shields.io/badge/license-AGPL--3.0-3f9e88)](../LICENSE) ![Platformlar](https://img.shields.io/badge/macOS%20%2B%20Windows-ARM64%20%2F%20x64-38465d)

  **[Kurulum](#equinox-capture-kurulumu)** · **[Özellikler](#neler-yapabilirsin)** · **[Kullanım](#hızlı-başlangıç)** · **[Dokümantasyon](#dokümantasyon)** · **[English](../README.md)**
</div>

---

## Equinox Capture kurulumu

Her platform için tek komut. Node.js veya derleyici kurman gerekmez.

### macOS: Apple Silicon ve Intel

**macOS 14 veya üzeri.** Terminal’de çalıştır:

```bash
curl -fsS https://capture.sametbasbug.dev/install/install-equinox-capture.sh | /bin/bash
```

İlk yakalamada macOS ekran kaydı izni isterse Sistem Ayarları’ndan Capture’a izin ver.

### Windows: x64 ve ARM64

**Windows 10/11 x64 veya Windows 11 ARM64.** PowerShell’de çalıştır:

```powershell
irm https://capture.sametbasbug.dev/install/install-equinox-capture.ps1 | iex
```

PowerShell doğrulanmış ZIP paketini kullanıcı profiline doğrudan kurar; setup çalıştırmaz. Eski setup sürümünü kullanıyorsan geçişten önce kapatıp **Ayarlar → Uygulamalar** bölümünden eski kurulumu kaldır. Tercihlerin ve OCR dillerin için uygulama verilerini silme. Yeni kurulumu daha sonra uygulamadan çıktıktan sonra **Ayarlar → Uygulamalar → Yüklü uygulamalar → Equinox Capture** üzerinden kaldırabilirsin.

Kurulum komutu platformuna uygun paketi indirir ve imzalı manifest ile SHA-256 değerini doğrular. Çalıştırmadan önce [kurulum betiklerinin kaynağına](../scripts/)distribution/) bakabilirsin.

**Güncelleme:** **Ayarlar → Güncelleme** bölümünü kullan. Windows’ta 0.2.2, 0.2.6 veya 0.3.0 kullanıyorsan Capture’dan çıkıp kurulum komutunu bir kez çalıştır. Güncelleme tam paketi indirir; ara sürümleri kurman gerekmez. Daha eski sürümlerde Capture’ı kapatıp kurulum komutunu yeniden çalıştır. Ayarların ve OCR dil paketlerin korunur.

[GitHub Releases](https://github.com/sametbasbug/equinox-capture/releases) yalnızca kaynak kod arşivlerini içerir. Uygulamayı kurmak için yukarıdaki komutu kullan.

## Neler yapabilirsin?

| Özellik | Ne işe yarar? |
| --- | --- |
| **Alan seç ve işaretle** | Seçimi taşı veya boyutlandır. Kalem, ok, çizgi, dikdörtgen, elips, metin ve pikselleştirme araçlarını kullan. |
| **Pencere yakala** | Pencere moduna geç, görünür bir pencerenin üzerine gel ve seçmek için tıkla. İşaretleme ve OCR araçlarını kullanmaya devam edebilirsin. |
| **Görüntüyü sabitle** | İşaretlemeler ve pikselleştirme dahil seçimi, dosya kaydetmeden diğer pencerelerin üstünde tut. İstediğinde taşı, boyutlandır veya kapat. |
| **Kopyala veya kaydet** | Görüntüyü panoya al ya da PNG/JPEG olarak tarih ve saatle veya özel ad ve ilk boş numarayla kaydet. İmlecin bulunduğu ekranı seçiciyi açmadan kaydetmek için ayrı bir kısayol ata. |
| **Metni çevrimdışı al** | Türkçe ve İngilizce hazır. Japonca, Korece, Basitleştirilmiş ve Geleneksel Çinceyi **Ayarlar → Metin tanıma → Dil paketleri** bölümünden ayrı ayrı indir. |
| **Kendi kısayolunu seç** | Ctrl veya Shift şart değil. Windows’ta `Numpad 5` iki Num Lock durumunda da çalışır. Kayıt klasörünü, biçimi ve arayüz dilini de ayarlayabilirsin. |

Ekran görüntüleri ve tanınan metin cihazında kalır. Hesap ve telemetri yok. OCR, kayıtlı görüntüyü değiştirmeden küçük yazıları büyütebilir ve sığmadığı için alt satıra taşan metni birleştirebilir.

![Equinox Capture alan seçimi ve işaretleme araç çubuğu](capture-preview.png)

## Hızlı başlangıç

| İşlem | Kısayol veya düğme |
| --- | --- |
| Alan yakala | Windows: `Ctrl+Shift+2` · macOS: `⌘⇧2` |
| Pencere yakala | Seçicide **Pencere**’yi seç veya `W` tuşuna bas, sonra pencereye tıkla. İstersen Ayarlar’dan ayrı bir kısayol ata. |
| Görüntüyü sabitle | Seçim araç çubuğundaki sabitleme simgesine tıkla. |
| Görüntüyü kopyala | **Kopyala** veya `Enter` |
| Seçimi anında kopyala | Alanı sürüklerken Windows’ta `Ctrl`, macOS’ta `⌘` basılı tut |
| Görüntüyü kaydet | **Kaydet** veya `Ctrl/Cmd+S` |
| Ekranın tamamını seç | `Ctrl/Cmd+A` |
| Metni kopyala | **Metni al** |
| İptal et | `Esc` |

Ayarları Windows’ta sistem tepsisinden, macOS’ta menü çubuğundan açabilirsin. Windows’ta tepsi simgesine sol tıklamak alan yakalamayı, sağ tıklamak menüyü açar.

## Dokümantasyon

| Rehber | İçerik |
| --- | --- |
| [Kurulum ve güncelleme](install.tr.md) | Sistem gereksinimleri ve platform komutları |
| [Dağıtım](distribution.md) | İmzalı paketler, yayın onayı ve eski paketlerin temizliği |
| [Değişiklik günlüğü](../CHANGELOG.md) | Sürümlerde nelerin değiştiği |
| [Katkı rehberi](../CONTRIBUTING.md) · [Issue aç](https://github.com/sametbasbug/equinox-capture/issues/new/choose) | Yerel geliştirme, hata bildirimi ve öneriler |
| [Güvenlik](../SECURITY.md) · [Üçüncü taraf bildirimleri](../THIRD_PARTY_NOTICES.md) | Özel güvenlik bildirimi ve bileşen lisansları |

## Geliştiriciler için

Arayüz: TypeScript ve Canvas. Masaüstü: Rust ve Tauri 2. Ekran yakalama: macOS’ta ScreenCaptureKit, Windows’ta XCap. Yerel derleme için [katkı rehberindeki](../CONTRIBUTING.md) ön koşullara bak.

Equinox Capture [GNU AGPL v3.0](../LICENSE) ile lisanslanmıştır.
