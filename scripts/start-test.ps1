# Installs the application for the current user, starts it, takes a picture and uninstalls it. For CI.
$ErrorActionPreference = 'Stop'

$setup = (Get-Item installers/*-setup.exe).FullName
$install = Start-Process $setup -ArgumentList '/S' -Wait -PassThru
if ($install.ExitCode -ne 0) { throw "the installer exited with $($install.ExitCode)" }

$dir = Join-Path $env:LOCALAPPDATA 'Dev Resource Monitor'
Get-ChildItem $dir | Format-Table Name, Length
foreach ($name in 'dev-resource-monitor.exe', 'LICENSE', 'THIRD-PARTY-LICENSES.html') {
  if (-not (Test-Path (Join-Path $dir $name))) { throw "$name was not installed" }
}

$app = Start-Process (Join-Path $dir 'dev-resource-monitor.exe') -PassThru
Start-Sleep -Seconds 20
$app.Refresh()
if ($app.HasExited) { throw "the application exited with $($app.ExitCode)" }
if ($app.MainWindowTitle -ne 'Dev Resource Monitor') { throw "unexpected window title: '$($app.MainWindowTitle)'" }

Add-Type -AssemblyName System.Drawing, System.Windows.Forms
$area = [System.Windows.Forms.Screen]::PrimaryScreen.Bounds
$picture = New-Object System.Drawing.Bitmap $area.Width, $area.Height
[System.Drawing.Graphics]::FromImage($picture).CopyFromScreen($area.Location, [System.Drawing.Point]::Empty, $area.Size)
$picture.Save((Join-Path $PWD 'window-windows.png'))
Stop-Process -Id $app.Id

$uninstall = Start-Process (Join-Path $dir 'uninstall.exe') -ArgumentList '/S' -Wait -PassThru
if ($uninstall.ExitCode -ne 0) { throw "the uninstaller exited with $($uninstall.ExitCode)" }
