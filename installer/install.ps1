# Install script of @APP@ for Windows (template-rust-desktop SPEC.md
# §Instalační skripty), made by `scripts/release.py scripts`. In PowerShell:
#   irm <address>/install.ps1 | iex
#   & ([scriptblock]::Create((irm <address>/install.ps1))) -Force <switches of the app>
# Checks the computer, picks the installer for x86-64 or ARM64, checks the
# signature of the release and the checksum, installs without administrator
# rights and starts the app. Runs in Windows PowerShell 5.1 and PowerShell 7.
param(
@PARAMS@    [switch]$Force
)

$ErrorActionPreference = 'Stop'
# Windows PowerShell 5.1 downloads slowly with the progress bar.
$ProgressPreference = 'SilentlyContinue'
[Net.ServicePointManager]::SecurityProtocol = [Net.ServicePointManager]::SecurityProtocol -bor [Net.SecurityProtocolType]::Tls12

$App = '@APP@'
$UpdateUrl = '@UPDATE_URL@'
$MinMemoryMb = '@MIN_MEMORY_MB@'
$MinCpus = '@MIN_CPUS@'
$MinBuild = '@WINDOWS_MIN_BUILD@'
# Public release keys of NašeApka: modulus and exponent in base64.
$Keys = @(
@KEYS@
)
$FirstRun = @()
@SWITCH_ARGS@
# Never `exit`: under `irm | iex` it would close the user's window.
function Fail([string]$Message) { throw "Instalace $App selhala: $Message" }

# The processor of Windows, not of this PowerShell (it may run emulated).
$native = (Get-ItemProperty 'HKLM:\SYSTEM\CurrentControlSet\Control\Session Manager\Environment').PROCESSOR_ARCHITECTURE
$arch = switch ($native) {
    'AMD64' { 'x86_64' }
    'ARM64' { 'aarch64' }
    default { Fail "procesor $native není podporovaný" }
}

$unmet = @()
$build = [int](Get-ItemProperty 'HKLM:\SOFTWARE\Microsoft\Windows NT\CurrentVersion').CurrentBuildNumber
if ($MinBuild -and $build -lt [int]$MinBuild) {
    $unmet += "Windows sestavení $MinBuild nebo novější (tady je $build)"
}
# Windows reports a little less memory than is installed.
$memory = [int]((Get-CimInstance Win32_ComputerSystem).TotalPhysicalMemory / 1MB)
if ($MinMemoryMb -and $memory -lt [int]$MinMemoryMb) {
    $unmet += "paměť aspoň $MinMemoryMb MB (tady je $memory MB)"
}
$cpus = [Environment]::ProcessorCount
if ($MinCpus -and $cpus -lt [int]$MinCpus) {
    $unmet += "aspoň $MinCpus logické procesory (tady jsou $cpus)"
}
if ($unmet) {
    Write-Host "Tenhle počítač nesplňuje, co $App potřebuje:"
    $unmet | ForEach-Object { Write-Host "  - $_" }
    Write-Host 'Program nemusí fungovat správně.'
    if (-not $Force) {
        $answer = Read-Host 'Přesto nainstalovat? [a/N]'
        if ($answer -notmatch '^(a|ano|y|yes)$') { Fail 'zrušeno' }
    }
}

$temp = Join-Path ([IO.Path]::GetTempPath()) "$App-install-$PID"
New-Item -ItemType Directory -Force -Path $temp | Out-Null
try {
    function Get-File([string]$Path) {
        $out = Join-Path $temp ([IO.Path]::GetFileName($Path))
        try {
            Invoke-WebRequest -UseBasicParsing -Uri "$UpdateUrl/$Path" -OutFile $out
        } catch {
            Fail "nejde stáhnout $UpdateUrl/$Path ($($_.Exception.Message))"
        }
        $out
    }

    $json = [IO.File]::ReadAllBytes((Get-File 'release.json'))
    $signature = [IO.File]::ReadAllBytes((Get-File 'release.json.sig'))
    $signed = $false
    foreach ($key in $Keys) {
        $rsa = New-Object Security.Cryptography.RSACryptoServiceProvider
        $numbers = New-Object Security.Cryptography.RSAParameters
        $numbers.Modulus = [Convert]::FromBase64String($key[0])
        $numbers.Exponent = [Convert]::FromBase64String($key[1])
        $rsa.ImportParameters($numbers)
        if ($rsa.VerifyData($json, 'SHA256', $signature)) { $signed = $true }
        $rsa.Dispose()
    }
    if (-not $signed) { Fail 'podpis popisu vydání nesouhlasí s klíčem NašíApky' }

    $info = [Text.Encoding]::UTF8.GetString($json) | ConvertFrom-Json
    if ($info.app -ne $App) { Fail 'popis vydání patří jiné appce' }
    $package = $info.packages | Where-Object {
        $_.os -eq 'windows' -and $_.arch -eq $arch -and $_.kind -eq 'installer'
    } | Select-Object -First 1
    if (-not $package) { Fail "vydání $($info.version) nemá instalátor pro $arch" }
    # <version>/<name>, or just <name> on GitHub Releases (SPEC.md §Cesty vydání).
    if (($package.path -ne "$($info.version)/$($package.name)" -and $package.path -ne $package.name) -or $package.name -match '[\\/]') {
        Fail "neplatná cesta balíčku $($package.path)"
    }

    Write-Host "Stahuji $App $($info.version) pro $arch…"
    $setup = Get-File $package.path
    if ((Get-Item $setup).Length -ne [int64]$package.size) {
        Fail 'velikost instalátoru nesouhlasí s popisem vydání'
    }
    if ((Get-FileHash -Algorithm SHA256 $setup).Hash.ToLower() -ne $package.sha256) {
        Fail 'kontrolní součet instalátoru nesouhlasí s popisem vydání'
    }

    # Silent installation for this user; the installer stops the running app
    # and starts the new one with the switches (SPEC.md §Instalátor pro Windows).
    $arguments = @('/S')
    if ($FirstRun) { $arguments += "/RUNARGS=$($FirstRun -join ' ')" }
    $process = Start-Process -FilePath $setup -ArgumentList $arguments -Wait -PassThru
    if ($process.ExitCode -ne 0) { Fail "instalátor skončil kódem $($process.ExitCode)" }
    Write-Host "Hotovo: $App $($info.version) je v nabídce Start."
} finally {
    Remove-Item -Recurse -Force -Path $temp -ErrorAction SilentlyContinue
}
