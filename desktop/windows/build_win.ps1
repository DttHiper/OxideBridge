$ErrorActionPreference = "Stop"

$RootDir = (Resolve-Path "$PSScriptRoot\..\..").Path
$DistName = "OxideBridge-Windows-x64"
$StageDir = Join-Path $env:TEMP ("oxidebridge_win_stage_" + [guid]::NewGuid().ToString("N"))
$PkgDir = Join-Path $StageDir $DistName
$ZipPath = Join-Path $RootDir "$DistName.zip"

try {
    Push-Location $RootDir

    Write-Host "==> 1/2 Building OxideBridge.exe and oxide-bridge.exe (release)..."
    cargo build --release --bin OxideBridge --bin oxide-bridge

    Write-Host "==> 2/2 Packaging $DistName.zip..."
    New-Item -ItemType Directory -Path $PkgDir -Force | Out-Null
    Copy-Item (Join-Path $RootDir "target\release\OxideBridge.exe") (Join-Path $PkgDir "OxideBridge.exe")
    Copy-Item (Join-Path $RootDir "target\release\oxide-bridge.exe") (Join-Path $PkgDir "oxide-bridge.exe")
    New-Item -ItemType Directory -Path (Join-Path $PkgDir "examples") -Force | Out-Null
    foreach ($exDir in @("cpp_to_rust", "rust_to_cpp", "v1_3_features", "v1_4_features", "cpp_multifile_project", "rust_multifile_project")) {
        $srcEx = Join-Path $RootDir "examples\$exDir"
        if (Test-Path $srcEx) {
            Copy-Item $srcEx (Join-Path $PkgDir "examples\$exDir") -Recurse
        }
    }
    Copy-Item (Join-Path $RootDir "README.md") (Join-Path $PkgDir "README.md")

    if (Test-Path $ZipPath) {
        Remove-Item $ZipPath -Force
    }
    Compress-Archive -Path $PkgDir -DestinationPath $ZipPath -CompressionLevel Optimal

    Write-Host ""
    Write-Host "Successfully built Windows x64 release archive: $ZipPath"
} finally {
    Pop-Location
    if (Test-Path $StageDir) {
        Remove-Item $StageDir -Recurse -Force
    }
}
