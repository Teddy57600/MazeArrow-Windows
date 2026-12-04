# Capture la fenêtre du jeu (déjà lancé) dans resultats\<Nom>.png
#   -Processus MazeArrow (version .NET, par défaut) ou MazeArrowRust (version Rust)
param([string]$Nom = 'capture', [string]$Processus = 'MazeArrow')
Add-Type -AssemblyName System.Drawing
Add-Type @'
using System;
using System.Runtime.InteropServices;
public static class Win {
    [StructLayout(LayoutKind.Sequential)] public struct RECT { public int L, T, R, B; }
    [DllImport("user32.dll")] public static extern bool SetProcessDPIAware();
    [DllImport("user32.dll")] public static extern bool PrintWindow(IntPtr h, IntPtr hdc, uint flags);
    [DllImport("dwmapi.dll")] public static extern int DwmGetWindowAttribute(IntPtr h, int a, out RECT r, int s);
    [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr h, out RECT r);
}
'@
[Win]::SetProcessDPIAware() | Out-Null
$p = Get-Process $Processus -ErrorAction Stop | Where-Object MainWindowHandle -ne 0 | Select-Object -First 1
$r = New-Object Win+RECT
[Win]::GetWindowRect($p.MainWindowHandle, [ref]$r) | Out-Null
$bmp = New-Object System.Drawing.Bitmap ($r.R - $r.L), ($r.B - $r.T)
$g = [System.Drawing.Graphics]::FromImage($bmp)
$hdc = $g.GetHdc()
[Win]::PrintWindow($p.MainWindowHandle, $hdc, 2) | Out-Null
$g.ReleaseHdc($hdc); $g.Dispose()
$out = Join-Path (Split-Path $PSScriptRoot -Parent) "resultats\$Nom.png"
$bmp.Save($out); $bmp.Dispose()
Write-Host "$out  ($(@(Get-Process $Processus).Count) processus $Processus)"
