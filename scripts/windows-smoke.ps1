# Install Writiq for Windows from the CI installer, then use the fix-anywhere shortcut on text in
# Notepad the way a person would: select, press Ctrl+Alt+W, apply fixes from the keyboard, press
# Ctrl+Enter to put the corrected text back. Every check is written to <Out>\summary.txt as PASS or
# FAIL, with small screenshots for review.
param([string]$Installers = 'installer', [string]$Out = 'evidence-win')

$ErrorActionPreference = 'Continue'
New-Item -ItemType Directory -Force $Out | Out-Null
$summary = Join-Path $Out 'summary.txt'
Set-Content -Path $summary -Value $null
$script:failed = $false
function Pass([string]$m) { "PASS $m" | Tee-Object -FilePath $summary -Append }
function Fail([string]$m) { "FAIL $m" | Tee-Object -FilePath $summary -Append; $script:failed = $true }

Add-Type -AssemblyName System.Windows.Forms, System.Drawing
Add-Type @"
using System;
using System.Runtime.InteropServices;
using System.Text;
public static class W {
  [DllImport("user32.dll")] static extern void keybd_event(byte vk, byte scan, uint flags, UIntPtr extra);
  [DllImport("user32.dll")] static extern IntPtr GetForegroundWindow();
  [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern int GetWindowText(IntPtr h, StringBuilder s, int n);
  public static void Key(byte vk, bool up) { keybd_event(vk, 0, up ? 2u : 0u, UIntPtr.Zero); }
  public static string ForegroundTitle() { var sb = new StringBuilder(256); GetWindowText(GetForegroundWindow(), sb, 256); return sb.ToString(); }
}
"@

$CTRL = [byte]0x11; $ALT = [byte]0x12
function Chord([byte[]]$mods, [byte]$key) {
  foreach ($m in $mods) { [W]::Key($m, $false) }
  [W]::Key($key, $false); Start-Sleep -Milliseconds 60; [W]::Key($key, $true)
  for ($i = $mods.Count - 1; $i -ge 0; $i--) { [W]::Key($mods[$i], $true) }
  Start-Sleep -Milliseconds 250
}

function Shot([string]$name) {
  try {
    $b = [System.Windows.Forms.Screen]::PrimaryScreen.Bounds
    $bmp = New-Object System.Drawing.Bitmap $b.Width, $b.Height
    $g = [System.Drawing.Graphics]::FromImage($bmp)
    $g.CopyFromScreen($b.Location, [System.Drawing.Point]::Empty, $b.Size)
    $bmp.Save((Join-Path $Out "$name.png"), [System.Drawing.Imaging.ImageFormat]::Png)
    # A small JPEG for reporting through annotations.
    $w = 400; $h = [int]($b.Height * $w / $b.Width)
    $small = New-Object System.Drawing.Bitmap $bmp, $w, $h
    $codec = [System.Drawing.Imaging.ImageCodecInfo]::GetImageEncoders() | Where-Object { $_.MimeType -eq 'image/jpeg' }
    $params = New-Object System.Drawing.Imaging.EncoderParameters 1
    $params.Param[0] = New-Object System.Drawing.Imaging.EncoderParameter ([System.Drawing.Imaging.Encoder]::Quality), 40L
    $small.Save((Join-Path $Out "$name.jpg"), $codec, $params)
    $small.Dispose(); $g.Dispose(); $bmp.Dispose()
  } catch { "screenshot $name failed: $_" | Out-File -Append (Join-Path $Out 'notes.txt') }
}

# Install
$setup = Get-ChildItem $Installers -Recurse -Filter '*-setup.exe' | Select-Object -First 1
if (-not $setup) { Fail 'No installer found in the CI artifact'; exit 1 }
$p = Start-Process $setup.FullName -ArgumentList '/S' -Wait -PassThru
if ($p.ExitCode -eq 0) { Pass "Silent install of $($setup.Name) finished" } else { Fail "Installer exit code $($p.ExitCode)" }
$exe = Get-ChildItem $env:LOCALAPPDATA -Recurse -Filter '*.exe' -ErrorAction SilentlyContinue |
  Where-Object { $_.FullName -match '\\Writiq\\' -and $_.Name -notmatch 'uninstall' } | Select-Object -First 1
if ($exe) { Pass "Installed for the current user at $($exe.FullName)" } else { Fail 'Installed app not found under LOCALAPPDATA'; exit 1 }

# Launch
$app = Start-Process $exe.FullName -PassThru
Start-Sleep -Seconds 10
if ($app.HasExited) { Fail "The app exited with code $($app.ExitCode)" } else { Pass 'The app is running' }
$title = (Get-Process -Id $app.Id -ErrorAction SilentlyContinue).MainWindowTitle
if ($title -eq 'Writiq') { Pass 'The main window is open' } else { Fail "Main window title: '$title'" }
Shot '1-main'

# Fix anywhere, in Notepad
Set-Clipboard -Value 'ORIGINAL CLIPBOARD'
$np = Start-Process notepad -PassThru
Start-Sleep -Seconds 2
$shell = New-Object -ComObject WScript.Shell
$null = $shell.AppActivate($np.Id)
Start-Sleep -Seconds 1
[System.Windows.Forms.SendKeys]::SendWait("Thank you for you're quick reply. I recieved the letter.")
Start-Sleep -Milliseconds 500
Chord @($CTRL) 0x41                 # Ctrl+A: select the text
# Ctrl+Alt+W, letting go of Ctrl before Alt, as people often do. Alt released last on its own is
# what opens an app's menu bar (and used to swallow Writiq's copy and paste).
[W]::Key($CTRL, $false); [W]::Key($ALT, $false); [W]::Key(0x57, $false); Start-Sleep -Milliseconds 60
[W]::Key(0x57, $true); [W]::Key($CTRL, $true); Start-Sleep -Milliseconds 40; [W]::Key($ALT, $true)
Start-Sleep -Milliseconds 250
Start-Sleep -Seconds 4
$fg = [W]::ForegroundTitle()
if ($fg -eq 'Writiq quick fix') { Pass 'Ctrl+Alt+W captured the selection and opened the quick-fix panel' } else { Fail "Quick-fix panel not in front (foreground window: '$fg')" }
Shot '2-quick'

Chord @() 0x77                      # F8: first suggestion
Chord @($ALT) 0x0D                  # Alt+Enter: apply its first fix
Start-Sleep -Seconds 1
Chord @() 0x77
Chord @($ALT) 0x0D
Start-Sleep -Seconds 1
Shot '3-quick-fixed'
Chord @($CTRL) 0x0D                 # Ctrl+Enter: replace the text in Notepad
Start-Sleep -Seconds 3

$clip = Get-Clipboard -Raw
if ($clip -eq 'ORIGINAL CLIPBOARD') { Pass 'The clipboard was restored after pasting back' } else { Fail "Clipboard after paste-back: '$clip'" }

$null = $shell.AppActivate($np.Id)
Start-Sleep -Seconds 1
Chord @($CTRL) 0x41
Chord @($CTRL) 0x43                 # Ctrl+C: read what Notepad now contains
Start-Sleep -Milliseconds 500
$final = (Get-Clipboard -Raw)
if ($final) { $final = $final.Trim() }
$expected = 'Thank you for your quick reply. I received the letter.'
if ($final -eq $expected) { Pass "Notepad now reads: $final" } else { Fail "Notepad reads '$final', expected '$expected'" }
Shot '4-notepad'

if (Get-Process -Id $app.Id -ErrorAction SilentlyContinue) { Pass 'The app is still running at the end' } else { Fail 'The app stopped during the test' }
if ($script:failed) { exit 1 } else { exit 0 }
