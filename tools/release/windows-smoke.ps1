# The Windows setup's smoke test (Q-058), run by build.yml on a GitHub Windows
# runner: install silently for this user, start the app, check it opened its
# window and wrote its database, save a screenshot, then uninstall and check
# the program is gone. It proves the cross-built setup runs on real Windows;
# how the app looks and behaves there is the hands-on checklist's
# (docs/app/desktop-checklist.md).

param([Parameter(Mandatory)] [string] $Installers)

$ErrorActionPreference = "Stop"
$out = Join-Path (Get-Location) "windows-smoke"
New-Item -ItemType Directory -Force -Path $out | Out-Null

$setup = Get-ChildItem -Path $Installers -Recurse -Filter "*-setup.exe" | Select-Object -First 1
if (-not $setup) { throw "No *-setup.exe in $Installers." }
Write-Host "Installing $($setup.Name)"
$install = Start-Process -FilePath $setup.FullName -ArgumentList "/S" -Wait -PassThru
if ($install.ExitCode -ne 0) { throw "The setup exited with $($install.ExitCode)." }

$folder = Join-Path $env:LOCALAPPDATA "Freeorbit"
$exe = Get-ChildItem -Path $folder -Filter "*.exe" | Where-Object { $_.Name -notlike "uninstall*" } | Select-Object -First 1
if (-not $exe) { throw "The setup put no program in $folder." }
Write-Host "Starting $($exe.FullName)"
$app = Start-Process -FilePath $exe.FullName -PassThru

# The window has a title once the webview has opened it; give it a minute.
$window = $null
foreach ($i in 1..60) {
  Start-Sleep -Seconds 1
  if ($app.HasExited) { throw "The app quit at once, with exit code $($app.ExitCode)." }
  $app.Refresh()
  if ($app.MainWindowTitle) { $window = $app.MainWindowTitle; break }
}
if (-not $window) { throw "The app opened no window within a minute." }
Write-Host "Window: $window"
Start-Sleep -Seconds 5

Add-Type -AssemblyName System.Windows.Forms, System.Drawing
$screen = [System.Windows.Forms.Screen]::PrimaryScreen.Bounds
$picture = New-Object System.Drawing.Bitmap $screen.Width, $screen.Height
$graphics = [System.Drawing.Graphics]::FromImage($picture)
$graphics.CopyFromScreen($screen.Location, [System.Drawing.Point]::Empty, $screen.Size)
$picture.Save((Join-Path $out "first-run.png"), [System.Drawing.Imaging.ImageFormat]::Png)

# The core opened its database and ran its migrations on first start.
$data = @($env:APPDATA, $env:LOCALAPPDATA) | ForEach-Object { Join-Path $_ "org.freeorbit.desktop\app.sqlite" } | Where-Object { Test-Path $_ } | Select-Object -First 1
if (-not $data) { throw "The app wrote no app.sqlite under APPDATA or LOCALAPPDATA." }
Write-Host "Data: $data"

Stop-Process -Id $app.Id -Force
Start-Sleep -Seconds 2

$uninstaller = Get-ChildItem -Path $folder -Filter "uninstall*.exe" | Select-Object -First 1
if (-not $uninstaller) { throw "No uninstaller in $folder." }
$remove = Start-Process -FilePath $uninstaller.FullName -ArgumentList "/S" -Wait -PassThru
if ($remove.ExitCode -ne 0) { throw "The uninstaller exited with $($remove.ExitCode)." }
Start-Sleep -Seconds 3
if (Test-Path $exe.FullName) { throw "The program is still in $folder after uninstalling." }
Write-Host "Installed, opened its window, wrote its data, and uninstalled."
