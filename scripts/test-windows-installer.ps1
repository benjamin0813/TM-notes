param([Parameter(Mandatory=$true)][string]$Msi)
$ErrorActionPreference = 'Stop'
$Msi = (Resolve-Path -LiteralPath $Msi).Path
$installer = New-Object -ComObject WindowsInstaller.Installer
$db = $installer.OpenDatabase($Msi, 0)
function Get-MsiColumn([string]$Sql) {
    $view = $db.OpenView($Sql)
    $view.Execute()
    $values = @()
    while ($record = $view.Fetch()) { $values += $record.StringData(1) }
    $view.Close()
    return $values
}
$dialogs = Get-MsiColumn 'SELECT `Dialog` FROM `Dialog`'
foreach ($name in @('SetupOptions', 'SetupMaintenance', 'SetupComplete')) {
    if ($name -notin $dialogs) { throw "Falta el diálogo $name" }
}
$features = Get-MsiColumn 'SELECT `Feature` FROM `Feature`'
foreach ($name in @('Main', 'DesktopShortcut', 'StartShortcut')) {
    if ($name -notin $features) { throw "Falta la opción $name" }
}
$events = Get-MsiColumn 'SELECT `Event` FROM `ControlEvent`'
foreach ($name in @('AddLocal', 'Remove', 'DoAction', 'EndDialog')) {
    if ($name -notin $events) { throw "Falta el evento $name" }
}
$db = $null
function Invoke-Msi([string]$Arguments) {
    $process = Start-Process msiexec.exe -ArgumentList $Arguments -Wait -PassThru
    if ($process.ExitCode -notin @(0, 3010)) { throw "MSI devolvió $($process.ExitCode): $Arguments" }
}
$desktop = Join-Path ([Environment]::GetFolderPath('CommonDesktopDirectory')) 'T&M Notes.lnk'
$start = Join-Path ([Environment]::GetFolderPath('CommonPrograms')) 'T&M Notes\T&M Notes.lnk'
$quoted = '"' + $Msi + '"'
foreach ($choice in @(
    @{ Local = 'Main,DesktopShortcut'; Remove = 'StartShortcut'; Desktop = $true; Start = $false },
    @{ Local = 'Main,StartShortcut'; Remove = 'DesktopShortcut'; Desktop = $false; Start = $true },
    @{ Local = 'Main,DesktopShortcut,StartShortcut'; Remove = ''; Desktop = $true; Start = $true }
)) {
    try {
        $argsText = "/i $quoted /qn /norestart ADDLOCAL=$($choice.Local)"
        if ($choice.Remove) { $argsText += " REMOVE=$($choice.Remove)" }
        Invoke-Msi $argsText
        if ((Test-Path -LiteralPath $desktop) -ne $choice.Desktop) { throw 'Acceso de escritorio incorrecto' }
        if ((Test-Path -LiteralPath $start) -ne $choice.Start) { throw 'Acceso del menú Inicio incorrecto' }
    } finally {
        Invoke-Msi "/x $quoted /qn /norestart"
    }
}
Write-Host 'Opciones del instalador comprobadas.'

# Check an upgrade from the previously published release candidate.
$previousDir = Join-Path $env:RUNNER_TEMP 'previous-rc'
New-Item -ItemType Directory -Force $previousDir | Out-Null
gh release download v0.2.0-rc --repo $env:GITHUB_REPOSITORY --pattern '*.msi' --dir $previousDir
if ($LASTEXITCODE -ne 0) { throw 'No se pudo obtener el MSI anterior' }
$previous = (Get-ChildItem -LiteralPath $previousDir -Filter '*.msi' | Select-Object -First 1).FullName
try {
    Invoke-Msi ('/i "' + $previous + '" /qn /norestart')
    Invoke-Msi "/i $quoted /qn /norestart"
    $installed = @(Get-ItemProperty 'HKLM:\Software\Microsoft\Windows\CurrentVersion\Uninstall\*' |
        Where-Object { $_.DisplayName -eq 'T&M Notes' })
    if ($installed.Count -ne 1 -or $installed[0].DisplayVersion -ne '0.16.7') {
        throw 'La actualización del MSI anterior no se completó'
    }
} finally {
    Invoke-Msi "/x $quoted /qn /norestart"
}
