param()

$ErrorActionPreference = "Stop"
$Root = Split-Path -Parent $PSScriptRoot
$Manifest = Join-Path $Root "src-tauri\Cargo.toml"
$Output = Join-Path $Root "dist-native"
$Nsis = Join-Path $env:LOCALAPPDATA "tauri\NSIS\makensis.exe"

cargo test --manifest-path $Manifest
if ($LASTEXITCODE -ne 0) { throw "Test Rust non superati" }

$PreviousRustFlags = $env:RUSTFLAGS
try {
    if ([string]::IsNullOrWhiteSpace($PreviousRustFlags)) {
        $env:RUSTFLAGS = "-C target-feature=+crt-static"
    }
    else {
        $env:RUSTFLAGS = "$PreviousRustFlags -C target-feature=+crt-static"
    }
    cargo build --manifest-path $Manifest --release
    if ($LASTEXITCODE -ne 0) { throw "Build Rust non riuscita" }
}
finally {
    $env:RUSTFLAGS = $PreviousRustFlags
}

$ReleaseExe = Join-Path $Root "src-tauri\target\release\guardiano-eu.exe"
$MainExe = Join-Path $Root "Guardiano EU.exe"
if (-not (Test-Path -LiteralPath $ReleaseExe)) { throw "EXE compilato non trovato: $ReleaseExe" }

$VsWhere = "${env:ProgramFiles(x86)}\Microsoft Visual Studio\Installer\vswhere.exe"
if (-not (Test-Path -LiteralPath $VsWhere)) { throw "vswhere.exe non trovato: impossibile verificare le dipendenze della build" }
$Dumpbin = & $VsWhere -latest -products * -find "VC\Tools\MSVC\**\bin\Hostx64\x64\dumpbin.exe" | Select-Object -First 1
if (-not $Dumpbin) { throw "dumpbin.exe non trovato: impossibile verificare le dipendenze della build" }
$Dependencies = & $Dumpbin /DEPENDENTS $ReleaseExe 2>&1
if ($LASTEXITCODE -ne 0) { throw "Controllo delle dipendenze non riuscito" }
if ($Dependencies -match "(?i)\b(VCRUNTIME|MSVCP|api-ms-win-crt)") {
    throw "Build non autonoma: rilevata una dipendenza dal runtime Microsoft"
}

Copy-Item -LiteralPath $ReleaseExe -Destination $MainExe -Force

New-Item -ItemType Directory -Path $Output -Force | Out-Null
if (-not (Test-Path -LiteralPath $Nsis)) { throw "makensis.exe non trovato: $Nsis" }

Push-Location (Join-Path $Root "installer")
try {
    & $Nsis "windows.nsi"
    if ($LASTEXITCODE -ne 0) { throw "Creazione installer NSIS non riuscita" }
}
finally {
    Pop-Location
}

Write-Output $MainExe
Write-Output (Join-Path $Output "Guardiano EU_1.00.02_x64-setup.exe")
