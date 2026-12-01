# Builds the Google Play graphics in this folder from the app's own assets:
#   icon-512.png         512 x 512 app icon (from the iOS 1024 master)
#   feature-graphic.png  1024 x 500
#   phone-1..4.png       1080 x 1920 framed screenshots (from docs/screenshots)
# Needs Microsoft Edge (headless) and Windows PowerShell. Run from anywhere:
#   powershell -ExecutionPolicy Bypass -File store/google-play/build-graphics.ps1

$ErrorActionPreference = 'Stop'
$out = $PSScriptRoot
$repo = (Resolve-Path "$out\..\..").Path
$edge = "${env:ProgramFiles(x86)}\Microsoft\Edge\Application\msedge.exe"
$tmp = Join-Path ([IO.Path]::GetTempPath()) "sudoku-store-$PID"
New-Item -ItemType Directory -Force $tmp | Out-Null

function Get-FileUrl([string]$path) { ([Uri](Resolve-Path $path).Path).AbsoluteUri }

# 1. Icon: high-quality downscale of the 1024 master.
Add-Type -AssemblyName System.Drawing
$src = [System.Drawing.Image]::FromFile("$repo\ios\Sudoku\Assets.xcassets\AppIcon.appiconset\AppIcon.png")
$bmp = New-Object System.Drawing.Bitmap 512, 512
$g = [System.Drawing.Graphics]::FromImage($bmp)
$g.InterpolationMode = [System.Drawing.Drawing2D.InterpolationMode]::HighQualityBicubic
$g.DrawImage($src, 0, 0, 512, 512)
$bmp.Save("$out\icon-512.png", [System.Drawing.Imaging.ImageFormat]::Png)
$g.Dispose(); $bmp.Dispose(); $src.Dispose()

# Shared page head: the app's fonts and Paper & Ink tokens.
$fraunces = Get-FileUrl "$repo\android\app\src\main\res\font\fraunces.ttf"
$inter = Get-FileUrl "$repo\android\app\src\main\res\font\inter.ttf"
$icon = Get-FileUrl "$out\icon-512.png"
$head = @"
<!doctype html><html><head><meta charset="utf-8"><style>
@font-face { font-family: Fraunces; src: url('$fraunces'); }
@font-face { font-family: Inter; src: url('$inter'); }
:root { --paper: #F6F1E7; --sheet: #FFFCF5; --ink: #1F1B16; --muted: #5F574B; --accent: #2B4C7E; --rule: #E2DACB; }
html, body { margin: 0; overflow: hidden; background: var(--paper); color: var(--ink); font-family: Inter, sans-serif; }
</style></head><body>
"@

function Save-Page([string]$name, [int]$w, [int]$h, [string]$body) {
    $html = Join-Path $tmp "$name.html"
    Set-Content -Path $html -Value ($head + $body + '</body></html>') -Encoding utf8
    # Edge reports "N bytes written" on stderr; that is not an error.
    $edgeArgs = @('--headless=new', '--disable-gpu', '--hide-scrollbars', '--force-device-scale-factor=1',
        "--window-size=$w,$h", "--screenshot=`"$out\$name.png`"", (Get-FileUrl $html))
    Start-Process -FilePath $edge -ArgumentList $edgeArgs -Wait -WindowStyle Hidden
    $deadline = (Get-Date).AddSeconds(30)
    while (-not (Test-Path "$out\$name.png") -and (Get-Date) -lt $deadline) { Start-Sleep -Milliseconds 300 }
    if (-not (Test-Path "$out\$name.png")) { throw "Edge did not write $name.png" }
}

# 2. Feature graphic: mark + wordmark on paper, a slice of the board on the right.
$game = Get-FileUrl "$repo\docs\screenshots\android-game.png"
Remove-Item "$out\feature-graphic.png" -ErrorAction SilentlyContinue
Save-Page 'feature-graphic' 1024 500 @"
<div style="width:1024px;height:500px;position:relative;overflow:hidden;">
  <div style="position:absolute;left:72px;top:0;bottom:0;display:flex;flex-direction:column;justify-content:center;gap:22px;width:520px;">
    <div style="display:flex;align-items:center;gap:20px;">
      <img src="$icon" style="width:96px;height:96px;border-radius:22px;">
      <span style="font-family:Fraunces;font-size:72px;font-weight:600;letter-spacing:-1px;">Sudoku</span>
    </div>
    <div style="font-size:30px;line-height:1.3;color:var(--muted);">Calm, offline puzzles.<br>Three fair levels. No ads.</div>
  </div>
  <img src="$game" style="position:absolute;right:40px;top:56px;width:340px;border-radius:36px;border:1px solid var(--rule);box-shadow:0 18px 50px rgba(31,27,22,.18);">
</div>
"@

# 3. Phone screenshots: caption over the capture, 9:16.
$shots = @(
    @('phone-1', 'android-game.png', 'Fair puzzles, graded the way people solve them'),
    @('phone-2', 'android-home.png', 'Pick up right where you left off'),
    @('phone-3', 'android-level-sheet.png', 'Easy, Medium or Hard'),
    @('phone-4', 'android-out-of-mistakes.png', 'Three mistakes, then try again')
)
foreach ($s in $shots) {
    $img = Get-FileUrl "$repo\docs\screenshots\$($s[1])"
    Remove-Item "$out\$($s[0]).png" -ErrorAction SilentlyContinue
    Save-Page $s[0] 1080 1920 @"
<div style="width:1080px;height:1920px;display:flex;flex-direction:column;align-items:center;">
  <div style="height:330px;display:flex;align-items:center;justify-content:center;padding:0 90px;text-align:center;font-family:Fraunces;font-size:68px;font-weight:600;line-height:1.12;letter-spacing:-0.5px;">$($s[2])</div>
  <img src="$img" style="height:1500px;border-radius:48px;border:2px solid var(--rule);box-shadow:0 24px 70px rgba(31,27,22,.18);">
</div>
"@
}

Remove-Item -Recurse -Force $tmp
Get-ChildItem $out -Filter *.png | ForEach-Object { $_.Name }
