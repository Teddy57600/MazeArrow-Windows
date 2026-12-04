# Les contrôles à relancer après une modification, sur l'exécutable réel (dist\MazeArrowRust.exe) :
#   1. --selftest : les niveaux se vident tous, et leurs empreintes sont celles de scripts\reference ;
#   2. --autotest : le journal du parcours de l'interface est celui de scripts\reference ;
#   3. test-fenetre.ps1 : la fenêtre retrouve sa place et F11 bascule le plein écran.
# Résultats détaillés et captures dans resultats\. Le jeu doit être fermé.
#   .\controles.ps1                  lance les trois contrôles
#   .\controles.ps1 -MajReference    enregistre les résultats actuels comme nouvelle référence
#                                    (après un changement voulu du générateur ou du parcours)
param([string]$Exe = '', [switch]$MajReference)
$root = Split-Path $PSScriptRoot -Parent
if (-not $Exe) { $Exe = Join-Path $root 'dist\MazeArrowRust.exe' }
$res = Join-Path $root 'resultats'
$ref = Join-Path $PSScriptRoot 'reference'
New-Item -ItemType Directory -Force $res, $ref, (Join-Path $res 'autotest') | Out-Null
if (Get-Process MazeArrowRust -ErrorAction SilentlyContinue) { throw 'MazeArrowRust tourne déjà : fermez-le avant ces contrôles.' }
$ok = $true

function Compare-Reference([string]$Nom, [string[]]$Lignes) {
    $file = Join-Path $ref $Nom
    if ($MajReference) { Set-Content $file $Lignes -Encoding utf8; return 'référence mise à jour' }
    if (-not (Test-Path $file)) { $script:ok = $false; return 'ÉCHEC : pas de référence' }
    $diff = Compare-Object (Get-Content $file) $Lignes
    if (-not $diff) { return "conforme à la référence ($($Lignes.Count) lignes)" }
    $script:ok = $false
    "ÉCART avec la référence :`n" + (($diff | ForEach-Object { "     $($_.SideIndicator) $($_.InputObject)" }) -join "`n")
}

# 1. Niveaux
$selftest = Join-Path $res 'selftest.txt'
Remove-Item $selftest -ErrorAction SilentlyContinue
Start-Process $Exe -ArgumentList '--selftest', "`"$selftest`"" -Wait
$lines = @(Get-Content $selftest -ErrorAction SilentlyContinue)
$solved = $lines.Count -gt 0 -and $lines[-1].StartsWith('OK')
if (-not $solved) { $ok = $false }
"1. Niveaux  : $(if ($solved) { $lines[-1] } else { 'ÉCHEC : ' + $lines[-1] })"
"   Empreintes : $(Compare-Reference 'selftest-empreintes.txt' @($lines | Where-Object { $_ -match 'empreinte' } | ForEach-Object { $_.Trim() }))"

# 2. Interface
$autotest = Join-Path $res 'autotest\autotest.txt'
Remove-Item $autotest -ErrorAction SilentlyContinue
Start-Process $Exe -ArgumentList '--autotest', "`"$(Join-Path $res 'autotest')`"" -Wait
$lines = @(Get-Content $autotest -ErrorAction SilentlyContinue)
$done = $lines.Count -gt 0 -and $lines[-1] -eq 'Parcours terminé sans exception.'
if (-not $done) { $ok = $false }
"2. Interface : $(if ($done) { 'parcours terminé' } else { 'ÉCHEC : parcours interrompu' }), $(Compare-Reference 'autotest.txt' $lines)"

# 3. Fenêtre
$out = @(& (Join-Path $PSScriptRoot 'test-fenetre.ps1') -Exe $Exe 2>&1 | ForEach-Object { "$_" })
$checks = @($out | Where-Object { $_ -match ':\s*(True|False)\s*$' })
$passed = @($checks | Where-Object { $_ -match 'True\s*$' }).Count
if ($checks.Count -ne 4 -or $passed -ne 4) { $ok = $false; $out | ForEach-Object { "   $_" } }
"3. Fenêtre  : $passed / 4 vérifications réussies"

if ($ok) { 'Tous les contrôles passent.' } else { 'AU MOINS UN CONTRÔLE ÉCHOUE.'; exit 1 }
