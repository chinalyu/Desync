param(
    [string]$Version = "",
    [string]$Notes = "Desync release update"
)

$ErrorActionPreference = "Stop"
$Root = Split-Path -Parent $MyInvocation.MyCommand.Path
Set-Location $Root

if (-not $Version) {
    $toml = Get-Content (Join-Path $Root "Cargo.toml") -Raw
    if ($toml -match '(?m)^version\s*=\s*"([^"]+)"') {
        $Version = $Matches[1]
    } else {
        $Version = "0.1.0"
    }
}

Write-Host "==> Building Desync v$Version (Release)..." -ForegroundColor Cyan
cargo build --release -p remote-control
if ($LASTEXITCODE -ne 0) { throw "cargo build failed" }

$ExeSrc = Join-Path $Root "target\release\Desync.exe"
$DistDir = Join-Path $Root "dist"
New-Item -ItemType Directory -Force -Path $DistDir | Out-Null

$ExeDst = Join-Path $DistDir "Desync.exe"
Copy-Item -Path $ExeSrc -Destination $ExeDst -Force

$Sha256 = (Get-FileHash -Path $ExeDst -Algorithm SHA256).Hash.ToLowerInvariant()
$Manifest = [ordered]@{
    version = $Version
    sha256  = $Sha256
    notes   = $Notes
    urls    = @(
        "http://lyu5201314.duckdns.org:18088/Desync.exe",
        "http://lyu6666.duckdns.org:8080/Desync.exe",
        "http://178.219.5.32:8080/Desync.exe"
    )
    sig     = ""
}
$JsonPath = Join-Path $DistDir "latest.json"
$JsonText = $Manifest | ConvertTo-Json -Depth 4
[System.IO.File]::WriteAllText($JsonPath, $JsonText, [System.Text.UTF8Encoding]::new($false))

Write-Host "==> Published locally to: $DistDir" -ForegroundColor Green
Write-Host "    Desync.exe SHA256: $Sha256"
Write-Host ""
Write-Host "Upload to fnOS NAS (/var/www/desync):"
Write-Host "  scp `"$ExeDst`" `"$JsonPath`" admin@192.168.100.187:/var/www/desync/"
Write-Host "Upload to HK Server (/var/www/desync):"
Write-Host "  scp -P 972 `"$ExeDst`" `"$JsonPath`" root@178.219.5.32:/var/www/desync/"
