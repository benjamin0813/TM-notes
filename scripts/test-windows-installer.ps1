param(
    [Parameter(Mandatory=$true)][string]$Msi,
    [Parameter(Mandatory=$true)][string]$PreviousMsi
)
$ErrorActionPreference = 'Stop'
$Msi = (Resolve-Path -LiteralPath $Msi).Path
$PreviousMsi = (Resolve-Path -LiteralPath $PreviousMsi).Path
$versionFile = Join-Path $PSScriptRoot '..\packaging\windows\installer-version.txt'
$expectedVersion = (Get-Content -Raw -LiteralPath $versionFile).Trim()
$installer = New-Object -ComObject WindowsInstaller.Installer
function Get-MsiProductVersion([string]$Path) {
    $database = $installer.OpenDatabase($Path, 0)
    $view = $database.OpenView('SELECT `Value` FROM `Property` WHERE `Property` = ''ProductVersion''')
    [void]$view.Execute()
    $record = $view.Fetch()
    if ($null -eq $record) {
        [void]$view.Close()
        throw "El MSI no contiene la propiedad ProductVersion: $Path"
    }
    $value = $record.StringData(1).Trim()
    [void]$view.Close()
    return $value
}
$productVersion = Get-MsiProductVersion $Msi
$previousVersion = Get-MsiProductVersion $PreviousMsi
if ($productVersion -ne $expectedVersion) {
    throw "ProductVersion del MSI ($productVersion) no coincide con installer-version.txt ($expectedVersion)."
}
if ([version]::Parse($previousVersion) -ge [version]::Parse($productVersion)) {
    throw "La versión anterior ($previousVersion) debe ser menor que la actual ($productVersion)."
}
$db = $installer.OpenDatabase($Msi, 0)
function Get-MsiColumn([string]$Sql) {
    $view = $db.OpenView($Sql)
    [void]$view.Execute()
    $values = @()
    while ($record = $view.Fetch()) { $values += $record.StringData(1).Trim() }
    [void]$view.Close()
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

# Check an upgrade from a lower MSI version built by the workflow.
try {
    Invoke-Msi ('/i "' + $PreviousMsi + '" /qn /norestart')
    Invoke-Msi "/i $quoted /qn /norestart"
    $installed = @(Get-ItemProperty 'HKLM:\Software\Microsoft\Windows\CurrentVersion\Uninstall\*' |
        Where-Object { $_.DisplayName -eq 'T&M Notes' })
    if ($installed.Count -ne 1 -or $installed[0].DisplayVersion -ne $expectedVersion) {
        throw "La actualización MSI no quedó en la versión esperada $expectedVersion."
    }
} finally {
    Invoke-Msi "/x $quoted /qn /norestart"
}
Write-Host "Actualización MSI comprobada: $previousVersion -> $productVersion."
