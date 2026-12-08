# Equinox Capture kurulumu

[English](install.md)

Windows 10/11 x64, Windows 11 ARM64 veya macOS 14+ (Apple Silicon ve Intel). Sistemine uygun **tek komutu** çalıştır.

## Windows · PowerShell

```powershell
irm https://capture.sametbasbug.dev/install/install-equinox-capture.ps1 | iex
```

PowerShell doğrulanmış ZIP paketini kullanıcı profiline doğrudan kurar; setup çalıştırmaz. Eski setup sürümünü kullanıyorsan geçişten önce kapatıp **Ayarlar → Uygulamalar** bölümünden eski kurulumu kaldır. Tercihlerin ve OCR dillerin için uygulama verilerini silme. Capture, Başlat menüsüne ve masaüstüne kısayol ekler. Kaldırmak için **Ayarlar → Uygulamalar → Yüklü uygulamalar → Equinox Capture** veya **Denetim Masası → Programlar ve Özellikler** yolunu kullan. v0.2.5’ten itibaren Windows ve macOS’ta **Ayarlar → Güncelleme** bölümünden de kaldırabilirsin. Kaldırma Capture’ı, ayarlarını ve indirilen OCR paketlerini siler; kaydettiğin ekran görüntülerini korur. Normal güncellemeler ayarlarını ve OCR paketlerini silmez. v0.2.2 kullanıyorsan kaldırmadan önce sistem tepsisindeki Capture menüsünden **Çık**’ı seç.

## macOS · Terminal

```bash
curl -fsS https://capture.sametbasbug.dev/install/install-equinox-capture.sh | /bin/bash
```

**Güncelleme:** Ayarlar → Güncelleme’yi kullan. Windows’ta v0.2.2 kullanıyorsan veya sürümünde uygulama içi güncelleme yoksa Capture’dan çıkıp aynı komutu bir kez çalıştır. Ayarların ve OCR dil paketlerin korunur. Node.js gerekmez.

Kurulum betiği paketin imzalı manifestini ve SHA-256 değerini doğrular. Normal işletim sistemi kontrolleri ve ekran kaydı izinleri geçerlidir.

[Kurulum betiklerinin kaynağı](../scripts/distribution/) · [Dağıtım ve saklama politikası](distribution.md)
