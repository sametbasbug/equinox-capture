# Equinox Capture kurulumu / Install Equinox Capture

**Windows 10/11 x64 · macOS 14+ (Apple Silicon ve Intel)**

TR: Sisteme Node.js kurman gerekmez. İlk kurulum ve güncelleme için aynı komutu kullan. Güncellemeden önce Capture’ı menü çubuğundan veya sistem tepsisinden kapat. Ayarlar ve indirilen OCR dilleri korunur.

EN: No Node.js installation is needed. Use the same command to install or update. Quit Capture from the menu bar or system tray before updating. Settings and downloaded OCR languages are preserved.

## macOS · Terminal

```bash
(
  set -eu
  tmp="$(mktemp -d)"
  trap 'rm -rf "$tmp"' EXIT
  script="$tmp/install-equinox-capture.sh"
  curl --proto '=https' -fsS --max-filesize 32768 https://capture.sametbasbug.dev/install/install-equinox-capture.sh -o "$script"
  printf '%s  %s\n' 'b9a66b337169900c348908823763ddfa3aaf0127a88511e82fbd9bbd73a9a9a5' "$script" | shasum -a 256 -c -
  /bin/bash "$script"
)
```

## Windows x64 · Windows PowerShell

```powershell
& {
    $ErrorActionPreference = 'Stop'
    if ((Get-ExecutionPolicy -Scope MachinePolicy) -ne 'Undefined' -or
        (Get-ExecutionPolicy -Scope UserPolicy) -ne 'Undefined') {
        throw 'Managed PowerShell policy detected. Contact your IT administrator.'
    }
    $dir = Join-Path ([IO.Path]::GetTempPath()) ('Capture-' + [Guid]::NewGuid().ToString('N'))
    [IO.Directory]::CreateDirectory($dir) | Out-Null
    $script = Join-Path $dir 'install-equinox-capture.ps1'
    try {
        curl.exe --proto '=https' -fsS --max-filesize 32768 https://capture.sametbasbug.dev/install/install-equinox-capture.ps1 -o $script
        if ($LASTEXITCODE -ne 0) { throw 'Could not download the installer.' }
        $bytes = [IO.File]::ReadAllBytes($script)
        $sha = [Security.Cryptography.SHA256]::Create()
        try { $hash = [BitConverter]::ToString($sha.ComputeHash($bytes)).Replace('-', '').ToLowerInvariant() }
        finally { $sha.Dispose() }
        if ($hash -cne '35e5d0e9d24cbb074ec25ceebd7862bc244ee33ad69d638a79ce37e5442c821c') {
            throw 'Installer SHA-256 does not match. Nothing was run.'
        }
        & ([ScriptBlock]::Create([Text.Encoding]::ASCII.GetString($bytes)))
    } finally { Remove-Item -LiteralPath $dir -Recurse -Force }
}
```

TR: Bu komutlar önce kurulum betiğinin SHA-256 değerini doğrular. Betik de Capture’ın imzalı manifestini ve platform paketinin SHA-256 değerini kontrol eder. Bu imza Windows Authenticode veya macOS notarization değildir; işletim sisteminin ilk açılış ve ekran kaydı izinleri geçerlidir.

EN: These commands verify the bootstrap’s SHA-256 before running it. The bootstrap verifies Capture’s signed manifest and the downloaded platform package. That signature does not replace Authenticode or macOS notarization; normal OS checks and screen-recording permissions still apply.

[Installer source](../scripts/distribution/) · [Storage and release policy](distribution.md)
