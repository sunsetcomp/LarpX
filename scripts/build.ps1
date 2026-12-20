# One-command build for LarpX Next (Windows PowerShell 5.1+).
# Run from the project root:  powershell -ExecutionPolicy Bypass -File scripts\build.ps1
$ErrorActionPreference = "Stop"
$root = Split-Path -Parent $PSScriptRoot
$launcher = Join-Path $root "launcher"
$nodeCmd = Get-Command node -ErrorAction SilentlyContinue
if ($nodeCmd) { $env:PATH = "$(Split-Path $nodeCmd.Source);$env:PATH" }
$npm = $env:NPM_CMD
if (-not $npm) {
    $npmCmd = Get-Command npm.cmd -ErrorAction SilentlyContinue
    if ($npmCmd) { $npm = $npmCmd.Source }
    elseif (Test-Path "C:\Program Files\nodejs\npm.cmd") { $npm = "C:\Program Files\nodejs\npm.cmd" }
    else { throw "npm not found; install Node.js 20+ or set NPM_CMD" }
}
if (-not (Get-Command cargo -ErrorAction SilentlyContinue) -and (Test-Path "$env:USERPROFILE\.cargo\bin\cargo.exe")) {
    $env:PATH = "$env:USERPROFILE\.cargo\bin;$env:PATH"
}

# Optional extra modules: C++ / C# are built when their toolchains are available.
foreach ($helper in @("tools\cpp\build.ps1", "tools\csharp\build.ps1")) {
    $script = Join-Path $root $helper
    if (Test-Path $script) {
        & powershell.exe -NoProfile -ExecutionPolicy Bypass -File $script
        if ($LASTEXITCODE -ne 0) { throw "helper build failed: $helper" }
    }
}
$goExe = $env:GO_EXE
if (-not $goExe) { $goCmd = Get-Command go -ErrorAction SilentlyContinue; if ($goCmd) { $goExe = $goCmd.Source } }
if ($goExe -and (Test-Path $goExe) -and (Test-Path (Join-Path $root "tools\go\build.ps1"))) {
    $env:GO_EXE = $goExe
    & powershell.exe -NoProfile -ExecutionPolicy Bypass -File (Join-Path $root "tools\go\build.ps1")
    if ($LASTEXITCODE -ne 0) { throw "Go helper build failed" }
}

Push-Location $launcher
try {
    & $npm run build
    if ($LASTEXITCODE -ne 0) { throw "frontend build failed" }
    & $npm run tauri build
    if ($LASTEXITCODE -ne 0) { throw "tauri build failed" }
} finally {
    Pop-Location
}

Get-Process LarpXNext -ErrorAction SilentlyContinue | Stop-Process -Force
$built = Join-Path $launcher "src-tauri\target\release\larpx-next.exe"
$dest = Join-Path $root "LarpXNext.exe"
Copy-Item $built $dest -Force
Write-Host "Done: $dest ($((Get-Item $dest).Length) bytes)"
