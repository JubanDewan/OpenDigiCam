<#
.SYNOPSIS
    Skrip otomatisasi build OpenDigiCam (Rust Core + UniFFI Kotlin + Android APK).
.EXAMPLE
    .\scripts\build_apk.ps1 -CheckEnv
    .\scripts\build_apk.ps1 -Mode debug
    .\scripts\build_apk.ps1 -Mode release -Install
#>
[CmdletBinding()]
param(
    [ValidateSet("debug", "release")]
    [string]$Mode = "debug",

    [string[]]$Abis = @("arm64-v8a", "armeabi-v7a"),

    [switch]$SkipRust,

    [switch]$Install,

    [switch]$CheckEnv
)

$ErrorActionPreference = "Stop"

$ProjectRoot = (Resolve-Path (Join-Path $PSScriptRoot "..")).Path
$RustDir     = Join-Path $ProjectRoot "rust-core"
$AndroidDir  = Join-Path $ProjectRoot "android-app"
$JniLibsDir  = Join-Path $AndroidDir "app\src\main\jniLibs"
$KotlinOut   = Join-Path $AndroidDir "app\src\main\java"
$MinSdk      = 26

function Write-Step([string]$Message) {
    Write-Host "`n==> $Message" -ForegroundColor Cyan
}

function Resolve-Environment {
    # Pastikan ~/.cargo/bin dan WinLibs mingw64/bin (bila ada) masuk PATH untuk sesi ini
    $cargoBin = Join-Path $env:USERPROFILE ".cargo\bin"
    if ((Test-Path $cargoBin) -and ($env:PATH -notlike "*$cargoBin*")) {
        $env:PATH = "$cargoBin;$env:PATH"
    }
    $winlibsBin = Join-Path $env:LOCALAPPDATA "Programs\winlibs\mingw64\bin"
    if ((Test-Path $winlibsBin) -and ($env:PATH -notlike "*$winlibsBin*")) {
        $env:PATH = "$winlibsBin;$env:PATH"
    }

    # Deteksi JAVA_HOME
    if (-not $env:JAVA_HOME -or -not (Test-Path $env:JAVA_HOME)) {
        $jdk = Get-ChildItem (Join-Path $env:USERPROFILE ".jdks") -Directory -ErrorAction SilentlyContinue |
            Sort-Object Name -Descending | Select-Object -First 1
        if ($jdk) {
            $env:JAVA_HOME = $jdk.FullName
        }
    }

    # Deteksi ANDROID_HOME
    if (-not $env:ANDROID_HOME -or -not (Test-Path $env:ANDROID_HOME)) {
        $candidates = @(
            $env:ANDROID_SDK_ROOT,
            (Join-Path $env:LOCALAPPDATA "Android\Sdk"),
            "C:\Android\Sdk"
        ) | Where-Object { $_ -and (Test-Path $_) }
        if ($candidates.Count -gt 0) {
            $env:ANDROID_HOME = $candidates[0]
            $env:ANDROID_SDK_ROOT = $candidates[0]
        }
    }

    # Deteksi ANDROID_NDK_HOME (ambil versi NDK tertinggi yang terpasang)
    if (-not $env:ANDROID_NDK_HOME -or -not (Test-Path $env:ANDROID_NDK_HOME)) {
        if ($env:NDK_HOME -and (Test-Path $env:NDK_HOME)) {
            $env:ANDROID_NDK_HOME = $env:NDK_HOME
        } elseif ($env:ANDROID_HOME -and (Test-Path (Join-Path $env:ANDROID_HOME "ndk"))) {
            $ndk = Get-ChildItem (Join-Path $env:ANDROID_HOME "ndk") -Directory -ErrorAction SilentlyContinue |
                Sort-Object Name -Descending | Select-Object -First 1
            if ($ndk) {
                $env:ANDROID_NDK_HOME = $ndk.FullName
            }
        }
    }
}

function Assert-Prerequisites {
    $missing = New-Object System.Collections.Generic.List[string]

    if (-not $env:JAVA_HOME -or -not (Test-Path (Join-Path $env:JAVA_HOME "bin\java.exe"))) {
        $missing.Add("JDK 17/21 (JAVA_HOME tidak ditemukan)")
    }
    if (-not $env:ANDROID_HOME -or -not (Test-Path $env:ANDROID_HOME)) {
        $missing.Add("Android SDK (ANDROID_HOME tidak ditemukan)")
    }
    if (-not $SkipRust) {
        if (-not (Get-Command rustup -ErrorAction SilentlyContinue)) {
            $missing.Add("rustup (pasang via https://rustup.rs atau winget install Rustlang.Rustup)")
        }
        if (-not (Get-Command cargo -ErrorAction SilentlyContinue)) {
            $missing.Add("cargo (bagian dari Rust toolchain)")
        }
        if (-not (Get-Command cargo-ndk -ErrorAction SilentlyContinue)) {
            $missing.Add("cargo-ndk (pasang via: cargo install cargo-ndk)")
        }
        if (-not $env:ANDROID_NDK_HOME -or -not (Test-Path $env:ANDROID_NDK_HOME)) {
            $missing.Add("Android NDK r27+ (pasang via: sdkmanager `"ndk;27.2.12479018`" lalu set ANDROID_NDK_HOME)")
        }
    }

    Write-Host "JAVA_HOME        : $($env:JAVA_HOME)"
    Write-Host "ANDROID_HOME     : $($env:ANDROID_HOME)"
    Write-Host "ANDROID_NDK_HOME : $($env:ANDROID_NDK_HOME)"

    if (Get-Command rustc -ErrorAction SilentlyContinue) {
        Write-Host "rustc            : $(& rustc --version)"
    } else {
        Write-Host "rustc            : BELUM TERPASANG" -ForegroundColor Yellow
    }

    if (Get-Command cargo-ndk -ErrorAction SilentlyContinue) {
        Write-Host "cargo-ndk        : $(& cargo ndk --version)"
    } else {
        Write-Host "cargo-ndk        : BELUM TERPASANG" -ForegroundColor Yellow
    }

    if (Get-Command rustup -ErrorAction SilentlyContinue) {
        $installedTargets = (& rustup target list --installed) -join ", "
        Write-Host "rustup targets   : $installedTargets"
        $abiToTriple = @{
            "arm64-v8a"   = "aarch64-linux-android"
            "armeabi-v7a" = "armv7-linux-androideabi"
            "x86_64"      = "x86_64-linux-android"
        }
        foreach ($abi in $Abis) {
            $triple = $abiToTriple[$abi]
            if ($triple -and ($installedTargets -notlike "*$triple*")) {
                $missing.Add("Target rustup $triple (pasang via: rustup target add $triple)")
            }
        }
    }

    if ($missing.Count -gt 0) {
        Write-Host "`nPrasyarat yang belum terpenuhi:" -ForegroundColor Red
        foreach ($item in $missing) {
            Write-Host "  - $item" -ForegroundColor Red
        }
        exit 1
    }

    Write-Host "`nSemua prasyarat environment terpenuhi." -ForegroundColor Green
}

Resolve-Environment
Write-Step "Memeriksa Environment Build OpenDigiCam"
Assert-Prerequisites

if ($CheckEnv) {
    exit 0
}

if (-not $SkipRust) {
    Write-Step "Mengompilasi Rust Core (libopendigicam_core.so) untuk ABI: $($Abis -join ', ')"
    New-Item -ItemType Directory -Path $JniLibsDir -Force | Out-Null

    $ndkArgs = @("ndk", "--platform", "$MinSdk")
    foreach ($abi in $Abis) {
        $ndkArgs += @("-t", $abi)
    }
    $ndkArgs += @("-o", $JniLibsDir, "build", "-p", "opendigicam-ffi")
    if ($Mode -eq "release") {
        $ndkArgs += "--release"
    }

    Push-Location $RustDir
    try {
        & cargo @ndkArgs
        if ($LASTEXITCODE -ne 0) {
            throw "Kompilasi cargo-ndk gagal dengan exit code $LASTEXITCODE"
        }

        Write-Step "Menghasilkan Kotlin UniFFI bindings"
        $profileDir = if ($Mode -eq "release") { "release" } else { "debug" }
        $soCandidates = @(
            (Join-Path $RustDir "target\aarch64-linux-android\$profileDir\libopendigicam_core.so"),
            (Join-Path $RustDir "target\armv7-linux-androideabi\$profileDir\libopendigicam_core.so"),
            (Join-Path $JniLibsDir "arm64-v8a\libopendigicam_core.so"),
            (Join-Path $JniLibsDir "armeabi-v7a\libopendigicam_core.so")
        )
        $libPath = $soCandidates | Where-Object { Test-Path $_ } | Select-Object -First 1
        if (-not $libPath) {
            throw "File libopendigicam_core.so tidak ditemukan untuk uniffi-bindgen."
        }

        & cargo run -p uniffi-bindgen -- generate `
            --library $libPath `
            --language kotlin `
            --out-dir $KotlinOut
        if ($LASTEXITCODE -ne 0) {
            throw "uniffi-bindgen gagal dengan exit code $LASTEXITCODE"
        }
    } finally {
        Pop-Location
    }
}

Write-Step "Membangun APK Android ($Mode)"
$gradleTask = if ($Mode -eq "release") { "assembleRelease" } else { "assembleDebug" }
$gradlew = Join-Path $AndroidDir "gradlew.bat"
if (-not (Test-Path $gradlew)) {
    throw "gradlew.bat tidak ditemukan di $AndroidDir"
}

Push-Location $AndroidDir
try {
    & $gradlew $gradleTask
    if ($LASTEXITCODE -ne 0) {
        throw "Gradle $gradleTask gagal dengan exit code $LASTEXITCODE"
    }
} finally {
    Pop-Location
}

$apkDir = Join-Path $AndroidDir "app\build\outputs\apk\$Mode"
$apkFile = Get-ChildItem -Path $apkDir -Filter "*.apk" -ErrorAction SilentlyContinue |
    Sort-Object LastWriteTime -Descending | Select-Object -First 1

if (-not $apkFile) {
    throw "Build selesai tetapi file APK tidak ditemukan di $apkDir"
}

$sizeMb = [Math]::Round($apkFile.Length / 1MB, 2)
$sha256 = (Get-FileHash -Path $apkFile.FullName -Algorithm SHA256).Hash
Write-Step "Build APK Berhasil!"
Write-Host "APK    : $($apkFile.FullName)" -ForegroundColor Green
Write-Host "Ukuran : $sizeMb MB"
Write-Host "SHA256 : $sha256"

if ($Install) {
    Write-Step "Memasang APK ke perangkat Android melalui adb"
    $adb = Get-Command adb -ErrorAction SilentlyContinue
    if (-not $adb) {
        throw "adb tidak ditemukan di PATH."
    }
    & adb install -r $apkFile.FullName
    if ($LASTEXITCODE -ne 0) {
        throw "adb install gagal dengan exit code $LASTEXITCODE"
    }
    Write-Host "APK berhasil dipasang ke perangkat." -ForegroundColor Green
}
