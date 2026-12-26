<#
    rilis.ps1 - membuat berkas rilis KumiDeck.

    Hasil:
        _exe\KumiDeck.exe                      exe tunggal
        _rilis\KumiDeck-<versi>-portabel.zip   ekstrak lalu jalankan
        _rilis\KumiDeck-<versi>-setup.exe      pemasang (butuh Inno Setup 6 atau 7)
        _rilis\SHA256.txt                      sidik jari berkas versi ini

    Contoh:
        .\scripts\rilis.ps1             semuanya
        .\scripts\rilis.ps1 -HanyaExe   exe saja

    Versi diambil dari native-rs\kumideck\Cargo.toml. APK dibuat terpisah lewat
    android\build-apk.ps1; jalankan itu lebih dulu bila sidik jarinya ingin ikut.
#>
[CmdletBinding()]
param([switch]$HanyaExe)

$ErrorActionPreference = "Stop"
$akar = Split-Path -Parent $PSScriptRoot
$rust = Join-Path $akar "native-rs\kumideck"

function Langkah([string]$teks) { Write-Host "==> $teks" -ForegroundColor Cyan }

$cocok = [regex]::Match((Get-Content "$rust\Cargo.toml" -Raw), '(?m)^version = "([^"]+)"')
if (-not $cocok.Success) { throw "Versi tidak ditemukan di Cargo.toml" }
$versi = $cocok.Groups[1].Value

Langkah "Membangun KumiDeck $versi"
& cargo build --release --locked --manifest-path "$rust\Cargo.toml"
if ($LASTEXITCODE -ne 0) { throw "cargo build gagal" }

$target = if ($env:CARGO_TARGET_DIR) { $env:CARGO_TARGET_DIR } else { "$rust\target" }
$exe = Join-Path $akar "_exe\KumiDeck.exe"
New-Item -ItemType Directory -Force (Split-Path $exe) | Out-Null
Copy-Item "$target\release\kumideck.exe" $exe -Force
Write-Host ("    {0} ({1:N2} MB)" -f $exe, ((Get-Item $exe).Length / 1MB))
if ($HanyaExe) { return }

$rilis = Join-Path $akar "_rilis"
New-Item -ItemType Directory -Force $rilis | Out-Null

Langkah "Membuat zip portabel"
Compress-Archive -Path $exe, "$akar\LICENSE" -DestinationPath "$rilis\KumiDeck-$versi-portabel.zip" -CompressionLevel Optimal -Force

$iscc = @(
    "$env:LOCALAPPDATA\Programs\Inno Setup 7\ISCC.exe", "$env:LOCALAPPDATA\Programs\Inno Setup 6\ISCC.exe",
    "$env:ProgramFiles\Inno Setup 7\ISCC.exe", "${env:ProgramFiles(x86)}\Inno Setup 7\ISCC.exe",
    "${env:ProgramFiles(x86)}\Inno Setup 6\ISCC.exe", "$env:ProgramFiles\Inno Setup 6\ISCC.exe"
) | Where-Object { Test-Path $_ } | Select-Object -First 1
if ($iscc) {
    Langkah "Membuat pemasang"
    & $iscc /Qp "/DVersi=$versi" "$PSScriptRoot\kumideck.iss"
    if ($LASTEXITCODE -ne 0) { throw "Inno Setup gagal" }
} else {
    Write-Warning "Inno Setup tidak ditemukan, pemasang dilewati. Unduh: https://jrsoftware.org/isdl.php"
}

Langkah "Menulis SHA256.txt"
$baris = Get-ChildItem $rilis -File -Filter "KumiDeck-$versi-*" | Sort-Object Name | ForEach-Object {
    "{0}  {1}" -f (Get-FileHash $_.FullName -Algorithm SHA256).Hash.ToLowerInvariant(), $_.Name
}
[IO.File]::WriteAllLines("$rilis\SHA256.txt", [string[]]$baris)
$baris
