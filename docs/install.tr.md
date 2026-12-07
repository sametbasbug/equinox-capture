# Equinox Capture kurulumu

[English](install.md)

Windows 10/11 x64, Windows 11 ARM64 veya macOS 14+ (Apple Silicon ve Intel). Sistemine uygun **tek komutu** çalıştır.

## Windows · PowerShell

```powershell
irm https://capture.sametbasbug.dev/install/install-equinox-capture.ps1 | iex
```

## macOS · Terminal

```bash
curl -fsS https://capture.sametbasbug.dev/install/install-equinox-capture.sh | /bin/bash
```

**Güncelleme:** 0.2.0 ve sonrasında Ayarlar → Güncelleme’yi kullan. Eski sürümlerde Capture’ı kapatıp aynı komutu çalıştır. Ayarların ve OCR dil paketlerin korunur. Node.js gerekmez.

Kurulum betiği paketin imzalı manifestini ve SHA-256 değerini doğrular. Normal işletim sistemi kontrolleri ve ekran kaydı izinleri geçerlidir.

[Kurulum betiklerinin kaynağı](../scripts/distribution/) · [Dağıtım ve saklama politikası](distribution.md)
