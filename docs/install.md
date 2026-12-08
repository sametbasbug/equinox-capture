# Install Equinox Capture

[Read in Turkish](install.tr.md)

Windows 10/11 x64, Windows 11 ARM64 or macOS 14+ (Apple Silicon and Intel). Run the **one command** for your platform.

## Windows · PowerShell

```powershell
irm https://capture.sametbasbug.dev/install/install-equinox-capture.ps1 | iex
```

PowerShell installs the verified ZIP directly into your user profile; it does not run a setup executable. If you have the older setup-based Windows installation, quit it and remove that older entry from **Settings → Apps** before switching. Leave app data untouched to keep your preferences and OCR languages. Capture adds shortcuts to the Start menu and desktop. To uninstall, use **Settings → Apps → Installed apps → Equinox Capture** or **Control Panel → Programs and Features**. From v0.2.5, you can also uninstall from **Settings → Update** on Windows and macOS. Uninstall removes Capture, its settings, and downloaded OCR packs. Saved screenshots are kept; regular updates still preserve settings and OCR packs. On v0.2.2, quit Capture from its tray menu before uninstalling.

## macOS · Terminal

```bash
curl -fsS https://capture.sametbasbug.dev/install/install-equinox-capture.sh | /bin/bash
```

**Update:** Use Settings → Update. On Windows v0.2.2 (or if your version does not have in-app updates), quit Capture from the tray and run the same command once. Settings and OCR language packs are preserved. Node.js is not required.

The installer verifies the signed package manifest and SHA-256. Normal operating-system checks and screen-recording permissions still apply.

[Installer source](../scripts/distribution/) · [Storage and release policy](distribution.md)
