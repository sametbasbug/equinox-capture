# Keep the standalone uninstall payload usable by both the Installed Apps entry and Capture itself.
function Get-CaptureUninstallScript {
    @'
$ErrorActionPreference = 'Stop'
try {
    $local = [Environment]::GetFolderPath('LocalApplicationData')
    if (!$local -or ![IO.Path]::IsPathRooted($local)) { throw 'A normal Windows user profile is required.' }
    $base = Join-Path $local 'Programs'
    $dir = Join-Path $base 'Equinox Capture'
    $exe = Join-Path $dir 'equinox-capture.exe'
    foreach ($path in @($local, $base, $dir)) {
        if ((Test-Path -LiteralPath $path) -and ([IO.File]::GetAttributes($path) -band [IO.FileAttributes]::ReparsePoint)) {
            throw 'Refusing to remove a redirected folder.'
        }
    }
    $id = 'dev.sametbasbug.equinox-capture'
    $profile = [Environment]::GetFolderPath('ApplicationData')
    if (!$profile -or ![IO.Path]::IsPathRooted($profile)) { throw 'A normal Windows user profile is required.' }
    $data = @((Join-Path $profile $id), (Join-Path $local $id))
    foreach ($path in @($profile) + $data) {
        if ((Test-Path -LiteralPath $path) -and ([IO.File]::GetAttributes($path) -band 1024)) {
            throw 'Refusing to remove redirected Capture data.'
        }
    }
    $prefs = Join-Path $data[0] 'preferences.json'
    if ([IO.File]::Exists($prefs)) {
        $saved = (Get-Content -LiteralPath $prefs -Encoding UTF8 -Raw | ConvertFrom-Json).saveDirectory
        if ($saved -and [IO.Path]::IsPathRooted($saved)) {
            $saved = [IO.Path]::GetFullPath($saved).TrimEnd('\') + '\'
            foreach ($path in $data + @($dir)) {
                if ($saved.StartsWith($path.TrimEnd('\') + '\', [StringComparison]::OrdinalIgnoreCase)) {
                    throw 'Move your screenshots and choose a save folder outside Capture before uninstalling.'
                }
            }
        }
    }
    if (Test-Path -LiteralPath $dir) {
        $lock = Join-Path $base '.equinox-capture-install.lock'
        $guard = [IO.File]::Open($lock, [IO.FileMode]::OpenOrCreate, [IO.FileAccess]::ReadWrite, [IO.FileShare]::None)
        try {
            $mark = Join-Path $dir '.capture-managed'
            if (![IO.File]::Exists($mark) -or ([IO.File]::GetAttributes($mark) -band 1024) -or [IO.File]::ReadAllText($mark) -cne 'dev.sametbasbug.equinox-capture') {
                throw 'Capture installation marker is missing.'
            }
            foreach ($process in @(Get-Process -Name 'equinox-capture' -ErrorAction SilentlyContinue)) {
                try {
                    if ($process.HasExited -or $process.Path -ne $exe) { continue }
                    if (!$process.CloseMainWindow() -or !$process.WaitForExit(1000)) {
                        if (!$process.HasExited) { $process.Kill() }
                        if (!$process.WaitForExit(5000)) { throw 'Equinox Capture could not be closed.' }
                    }
                } finally { $process.Dispose() }
            }
            foreach ($path in $data) {
                if ([IO.Directory]::Exists($path)) {
                    # Directory.Delete unlinks reparse points inside the tree without following them.
                    for ($attempt = 0; $attempt -lt 7; $attempt++) {
                        try { [IO.Directory]::Delete($path, $true); break }
                        catch { if ($attempt -eq 6) { throw }; Start-Sleep -Milliseconds 300 }
                    }
                }
            }
            # Unlike Get-ItemPropertyValue in Windows PowerShell 5.1, these
            # operations treat absent startup keys/values as a normal state.
            $currentUser = [Microsoft.Win32.Registry]::CurrentUser
            $run = $currentUser.OpenSubKey('Software\Microsoft\Windows\CurrentVersion\Run', $true)
            $name = 'EquinoxCaptureManaged'
            try {
                $startup = if ($run) { $run.GetValue($name, $null, [Microsoft.Win32.RegistryValueOptions]::DoNotExpandEnvironmentNames) }
                if ($null -eq $startup -or ($startup -is [string] -and $startup -eq ('"' + $exe + '"'))) {
                    if ($null -ne $startup) { $run.DeleteValue($name, $false) }
                    $approved = $currentUser.OpenSubKey('Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run', $true)
                    if ($approved) {
                        try { $approved.DeleteValue($name, $false) }
                        finally { $approved.Dispose() }
                    }
                }
            } finally {
                if ($run) { $run.Dispose() }
            }
            [IO.Directory]::Delete($dir, $true)
        } finally {
            $guard.Dispose()
            Remove-Item -LiteralPath $lock -Force -ErrorAction SilentlyContinue
        }
    }
    foreach ($folder in @('Programs', 'DesktopDirectory')) {
        $location = [Environment]::GetFolderPath($folder)
        if (!$location) { continue }
        $link = Join-Path $location 'Equinox Capture.lnk'
        if (Test-Path -LiteralPath $link) {
            $shortcut = (New-Object -ComObject WScript.Shell).CreateShortcut($link)
            if ($shortcut.TargetPath -eq $exe) { Remove-Item -LiteralPath $link -Force }
        }
    }
    $uninstallKey = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\EquinoxCaptureManaged'
    if (Test-Path -LiteralPath $uninstallKey) { Remove-Item -LiteralPath $uninstallKey -Force }
} catch {
    $message = $_.Exception.Message
    [Console]::Error.WriteLine($message)
    if ([Environment]::UserInteractive -and !(Test-Path Env:CI)) {
        Add-Type -AssemblyName System.Windows.Forms
        if ($PSUICulture -like 'tr*') { $message = "Equinox Capture kaldirilamadi.`n$message" }
        [void][Windows.Forms.MessageBox]::Show($message, 'Equinox Capture', 'OK', 'Error')
    }
    exit 1
}
'@
}

function Register-CaptureUninstall {
    param([string]$Version, [string]$dest)
    $local = [Environment]::GetFolderPath('LocalApplicationData')
    $base = Join-Path $local 'Programs'
    if ($dest -ne (Join-Path $base 'Equinox Capture')) { throw 'Unexpected installation path.' }
    $lock = Join-Path $base '.equinox-capture-install.lock'
    $guard = [IO.File]::Open($lock, 'OpenOrCreate', 'ReadWrite', 'None')
    try {
        $mark = Join-Path $dest '.capture-managed'
        foreach ($path in @($local,$base,$dest,$mark)) {
            if ([IO.File]::GetAttributes($path) -band 1024) { throw 'Redirected Capture path.' }
        }
        if ([IO.File]::ReadAllText($mark) -cne 'dev.sametbasbug.equinox-capture') { throw 'Capture marker is missing.' }
        $exe = Join-Path $dest 'equinox-capture.exe'
        $uninstallKey = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\EquinoxCaptureManaged'
        $powershell = Join-Path $env:SystemRoot 'System32\WindowsPowerShell\v1.0\powershell.exe'
        $encoded = [Convert]::ToBase64String([Text.Encoding]::Unicode.GetBytes((Get-CaptureUninstallScript)))
        $command = '"' + $powershell + '" -NoProfile -WindowStyle Hidden -EncodedCommand ' + $encoded
        New-Item -Path $uninstallKey -Force | Out-Null
        foreach ($pair in @{
            DisplayName='Equinox Capture'; DisplayVersion=$Version; Publisher='Equinox';
            InstallLocation=$dest; DisplayIcon=$exe; UninstallString=$command
        }.GetEnumerator()) {
            New-ItemProperty -LiteralPath $uninstallKey -Name $pair.Key -Value $pair.Value -PropertyType String -Force | Out-Null
        }
        New-ItemProperty -LiteralPath $uninstallKey -Name NoModify -Value 1 -PropertyType DWord -Force | Out-Null
        New-ItemProperty -LiteralPath $uninstallKey -Name NoRepair -Value 1 -PropertyType DWord -Force | Out-Null
        [IO.File]::WriteAllText((Join-Path $dest '.capture-uninstall-v4'), 'v4')
    } finally {
        $guard.Dispose()
        Remove-Item -LiteralPath $lock -Force -ErrorAction SilentlyContinue
    }
}

function Install-CaptureArchive {
    param(
        [Parameter(Mandatory=$true)][string]$Archive,
        [Parameter(Mandatory=$true)][string]$Version,
        [int]$ParentId = 0,
        [switch]$NoLaunch
    )
    if ($Version -cnotmatch '\A[0-9]{1,5}\.[0-9]{1,5}\.[0-9]{1,5}\z') { throw 'Invalid Capture version.' }
    if ($ParentId -gt 0) {
        $parent = Get-Process -Id $ParentId -ErrorAction SilentlyContinue
        if ($parent -and $parent.ProcessName -eq 'equinox-capture' -and !$parent.WaitForExit(20000)) {
            throw 'Capture did not close for the update.'
        }
    }
    if (Get-Process -Name 'equinox-capture' -ErrorAction SilentlyContinue) {
        throw 'Quit Equinox Capture from the tray and run the command again.'
    }
    $local = [Environment]::GetFolderPath('LocalApplicationData')
    if (!$local -or ![IO.Path]::IsPathRooted($local)) { throw 'A normal Windows user profile is required.' }
    $programs = Join-Path $local 'Programs'
    [IO.Directory]::CreateDirectory($programs) | Out-Null
    foreach ($dir in @($local,$programs)) {
        if (([IO.File]::GetAttributes($dir) -band [IO.FileAttributes]::ReparsePoint) -ne 0) {
            throw 'Refusing a redirected installation directory.'
        }
    }
    $dest = Join-Path $programs 'Equinox Capture'
    $lock = Join-Path $programs '.equinox-capture-install.lock'
    $guard = [IO.File]::Open($lock, [IO.FileMode]::OpenOrCreate, [IO.FileAccess]::ReadWrite, [IO.FileShare]::None)
    $work = Join-Path $programs ('.equinox-capture-' + [Guid]::NewGuid().ToString('N'))
    $old = Join-Path $work 'previous'
    $staged = Join-Path $work 'package'
    try {
        [IO.Directory]::CreateDirectory($work) | Out-Null
        Add-Type -AssemblyName System.IO.Compression.FileSystem
        [IO.Compression.ZipFile]::ExtractToDirectory($Archive, $staged)
        foreach ($file in @('equinox-capture.exe','LICENSE','ocr/engine/tesseract.exe','ocr/tessdata/eng.traineddata','ocr/tessdata/tur.traineddata')) {
            if (!(Test-Path -LiteralPath (Join-Path $staged $file) -PathType Leaf)) { throw "Missing Capture file: $file" }
        }
        $marker = '.capture-managed'
        if (Test-Path -LiteralPath $dest) {
            $entry = Get-Item -LiteralPath $dest -Force
            if (!$entry.PSIsContainer -or (($entry.Attributes -band [IO.FileAttributes]::ReparsePoint) -ne 0) -or
                !(Test-Path -LiteralPath (Join-Path $dest $marker) -PathType Leaf) -or
                [IO.File]::ReadAllText((Join-Path $dest $marker)) -cne 'dev.sametbasbug.equinox-capture') {
                throw 'Refusing to replace a folder not managed by Capture.'
            }
        }
        [IO.File]::WriteAllText((Join-Path $staged $marker), 'dev.sametbasbug.equinox-capture')
        if (Test-Path -LiteralPath $dest) { [IO.Directory]::Move($dest, $old) }
        try { [IO.Directory]::Move($staged, $dest) }
        catch {
            if ([IO.Directory]::Exists($old) -and ![IO.Directory]::Exists($dest)) {
                [IO.Directory]::Move($old, $dest)
            }
            throw
        }
        if ([IO.Directory]::Exists($old)) { Remove-Item -LiteralPath $old -Recurse -Force }
    } finally {
        if ([IO.Directory]::Exists($old)) { Write-Warning "Previous Capture files were preserved at $old." }
        elseif ([IO.Directory]::Exists($work)) { Remove-Item -LiteralPath $work -Recurse -Force }
        $guard.Dispose()
        Remove-Item -LiteralPath $lock -Force -ErrorAction SilentlyContinue
    }
    $exe = Join-Path $dest 'equinox-capture.exe'
    foreach ($folder in @('Programs', 'DesktopDirectory')) {
        try {
            $location = [Environment]::GetFolderPath($folder)
            if (!$location -or ![IO.Directory]::Exists($location)) { continue }
            $link = Join-Path $location 'Equinox Capture.lnk'
            $shortcut = (New-Object -ComObject WScript.Shell).CreateShortcut($link)
            if ((Test-Path -LiteralPath $link) -and $shortcut.TargetPath -ne $exe) {
                Write-Warning "Leaving the existing shortcut at $link unchanged."
                continue
            }
            $shortcut.TargetPath = $exe
            $shortcut.WorkingDirectory = $dest
            $shortcut.IconLocation = "$exe,0"
            $shortcut.Save()
        } catch { Write-Warning "Capture is installed, but its $folder shortcut could not be created: $_" }
    }
    try { Register-CaptureUninstall -Version $Version -dest $dest }
    catch { Write-Warning "Capture is installed, but entry in Installed apps could not be created: $_" }
    Write-Host "Installed Equinox Capture $Version in $dest"
    if (!$NoLaunch) { Start-Process -FilePath $exe -WorkingDirectory $dest }
}
