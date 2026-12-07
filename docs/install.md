# Equinox Capture kurulumu / Install Equinox Capture

Windows 10/11 x64, Windows 11 ARM64 veya macOS 14+ (Apple Silicon ve Intel). Sistemine uygun **tek komutu** çalıştır.

Windows 10/11 x64, Windows 11 ARM64 or macOS 14+ (Apple Silicon and Intel). Run the **one command** for your platform.

## Windows · PowerShell

```powershell
irm https://capture.sametbasbug.dev/install/install-equinox-capture.ps1 | iex
```

## macOS · Terminal

```bash
curl -fsS https://capture.sametbasbug.dev/install/install-equinox-capture.sh | /bin/bash
```

**Güncelleme:** 0.2.0 ve sonrasında Ayarlar → Güncelleme’yi kullan. Eski sürümlerde Capture’ı kapatıp aynı komutu çalıştır. Ayarların ve OCR dil paketlerin korunur. Node.js gerekmez.

**Update:** Use Settings → Update on 0.2.0 and later. On older releases, quit Capture and run the same command. Settings and OCR language packs are preserved. Node.js is not required.

Kurulum betiği paketin imzalı manifestini ve SHA-256 değerini doğrular. Normal işletim sistemi kontrolleri ve ekran kaydı izinleri geçerlidir.

The installer verifies the signed package manifest and SHA-256. Normal operating-system checks and screen-recording permissions still apply.

[Installer source](../scripts/distribution/) · [Storage and release policy](distribution.md)
