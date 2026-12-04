# Vérifie sur l'exécutable réel que la fenêtre retrouve sa taille et sa position, et que F11
# bascule le plein écran. Le fichier de progression de l'utilisateur est sauvegardé puis restauré.
#   .\test-fenetre.ps1                          version .NET (dist\MazeArrow.exe)
#   .\test-fenetre.ps1 -Processus MazeArrowRust version Rust
param([string]$Processus = 'MazeArrow', [string]$Exe = '')
$root = Split-Path $PSScriptRoot -Parent
if (-not $Exe) { $Exe = Join-Path $root "dist\$Processus.exe" }
$settings = Join-Path $env:APPDATA 'MazeArrow\settings.json'
$backup = Join-Path $env:TEMP 'mazearrow-settings-backup.json'

Add-Type @'
using System;
using System.Runtime.InteropServices;
public static class W {
    [StructLayout(LayoutKind.Sequential)] public struct RECT { public int L, T, R, B; }
    [DllImport("user32.dll")] public static extern bool SetProcessDPIAware();
    [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr h, out RECT r);
    [DllImport("user32.dll")] public static extern bool MoveWindow(IntPtr h, int x, int y, int w, int hh, bool repaint);
    [DllImport("user32.dll")] public static extern bool ShowWindow(IntPtr h, int cmd);
    [DllImport("user32.dll")] public static extern bool PostMessage(IntPtr h, uint m, IntPtr w, IntPtr l);
    [DllImport("user32.dll")] public static extern int GetSystemMetrics(int i);
    [DllImport("user32.dll")] static extern bool EnumWindows(EnumProc cb, IntPtr l);
    [DllImport("user32.dll")] static extern uint GetWindowThreadProcessId(IntPtr h, out uint pid);
    [DllImport("user32.dll")] static extern bool IsWindowVisible(IntPtr h);
    delegate bool EnumProc(IntPtr h, IntPtr l);

    // La plus grande fenêtre visible du processus : sa vraie fenêtre de jeu, et non une fenêtre auxiliaire.
    public static IntPtr MainWindow(int pid) {
        IntPtr best = IntPtr.Zero; long area = 0;
        EnumWindows((h, l) => {
            uint p; GetWindowThreadProcessId(h, out p);
            if (p == (uint)pid && IsWindowVisible(h)) {
                RECT r; GetWindowRect(h, out r);
                long a = (long)(r.R - r.L) * (r.B - r.T);
                if (a > area) { area = a; best = h; }
            }
            return true;
        }, IntPtr.Zero);
        return area >= 200 * 200 ? best : IntPtr.Zero;
    }
}
'@
[W]::SetProcessDPIAware() | Out-Null

function Start-Game {
    Start-Process $Exe
    for ($i = 0; $i -lt 40; $i++) {
        Start-Sleep -Milliseconds 250
        $p = Get-Process $Processus -ErrorAction SilentlyContinue | Select-Object -First 1
        if ($p -and [W]::MainWindow($p.Id) -ne [IntPtr]::Zero) { Start-Sleep -Milliseconds 1200; return $p }
    }
    throw "La fenêtre de $Processus n'est pas apparue."
}
function Get-Rect($p) {
    $r = New-Object W+RECT
    [W]::GetWindowRect([W]::MainWindow($p.Id), [ref]$r) | Out-Null
    "{0},{1} {2}x{3}" -f $r.L, $r.T, ($r.R - $r.L), ($r.B - $r.T)
}
function Stop-Game($p) {
    [W]::PostMessage([W]::MainWindow($p.Id), 0x0010, [IntPtr]0, [IntPtr]0) | Out-Null   # WM_CLOSE
    if (-not $p.WaitForExit(6000)) { $p.Kill(); throw "$Processus ne s'est pas fermé proprement." }
    Start-Sleep -Milliseconds 400
}
function Send-F11($p) {
    $h = [W]::MainWindow($p.Id)
    [W]::PostMessage($h, 0x0100, [IntPtr]0x7A, [IntPtr]0x00570001) | Out-Null
    [W]::PostMessage($h, 0x0101, [IntPtr]0x7A, [IntPtr]0xC0570001) | Out-Null
    Start-Sleep -Milliseconds 1200
}

if (Get-Process $Processus -ErrorAction SilentlyContinue) { throw "$Processus tourne déjà : fermez-le avant ce test." }
$hadSettings = Test-Path $settings
if ($hadSettings) { Copy-Item $settings $backup -Force }
try {
    $p = Start-Game
    "Au lancement          : $(Get-Rect $p)"
    # Le joueur a pu laisser la fenêtre agrandie : on la ramène à l'état normal avant de la déplacer.
    [W]::ShowWindow([W]::MainWindow($p.Id), 9) | Out-Null   # SW_RESTORE
    Start-Sleep -Milliseconds 600
    [W]::MoveWindow([W]::MainWindow($p.Id), 180, 110, 1290, 880, $true) | Out-Null
    Start-Sleep -Milliseconds 600
    $moved = Get-Rect $p
    "Après déplacement     : $moved"
    Stop-Game $p

    $p = Start-Game
    $again = Get-Rect $p
    "Après relance         : $again"
    "Fenêtre retrouvée     : $($again -eq $moved)"

    $screen = "0,0 {0}x{1}" -f [W]::GetSystemMetrics(0), [W]::GetSystemMetrics(1)
    Send-F11 $p
    $full = Get-Rect $p
    "Après F11             : $full (écran : $screen)"
    "Plein écran           : $($full -eq $screen)"
    Stop-Game $p

    $p = Start-Game
    $full2 = Get-Rect $p
    "Relance en plein écran: $full2"
    "Plein écran retrouvé  : $($full2 -eq $screen)"
    Send-F11 $p
    $back = Get-Rect $p
    "Après F11 (sortie)    : $back"
    "Taille normale rendue : $($back -eq $moved)"
    Stop-Game $p
}
finally {
    Get-Process $Processus -ErrorAction SilentlyContinue | Stop-Process -Force
    if ($hadSettings) { Copy-Item $backup $settings -Force } else { Remove-Item $settings -ErrorAction SilentlyContinue }
    "Fichier de progression restauré."
}
