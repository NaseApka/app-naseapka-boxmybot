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

# Texts in the languages of the app (SPEC.md §Jazyk instalace): the language
# of Windows, or the first language of the app.
$Texts = @{
@TEXTS@
}
$Lang = (Get-UICulture).TwoLetterISOLanguageName
if (-not $Texts.ContainsKey($Lang)) { $Lang = '@FALLBACK@' }
# The text <key> from locales/*/install.ftl with its variables.
function T([string]$Key, [hashtable]$Vars = @{}) {
    $text = $Texts[$Lang][$Key]
    foreach ($name in $Vars.Keys) { $text = $text.Replace('{ $' + $name + ' }', [string]$Vars[$name]) }
    $text
}

# Record of a failure for the app (SPEC.md §Záznam o selhání instalace). Never
# a path, an address or the text of an error: the app only takes known values.
$Record = Join-Path $env:LOCALAPPDATA "naseapka\$App\cache\install-failure.txt"
# A table, because functions could not change plain variables.
$State = @{ Step = 'check-computer'; Version = ''; Done = $false }
function Save-Failure([string]$Code, [string]$ErrorNumber) {
    $State.Done = $true
    $lines = @('time=' + [DateTime]::UtcNow.ToString("yyyy-MM-dd'T'HH':'mm':'ss'Z'", [Globalization.CultureInfo]::InvariantCulture))
    if ($State.Version) { $lines += "version=$($State.Version)" }
    $lines += 'source=script', "step=$($State.Step)", "code=$Code"
    if ($ErrorNumber) { $lines += "error=$ErrorNumber" }
    try {
        New-Item -ItemType Directory -Force -Path (Split-Path $Record) | Out-Null
        [IO.File]::WriteAllText($Record, ($lines -join "`n") + "`n")
    } catch {
        Write-Host (T 'install-record-failed')
    }
}
# Never `exit`: under `irm | iex` it would close the user's window.
function Fail([string]$Code, [string]$Message, [string]$ErrorNumber) {
    Save-Failure $Code $ErrorNumber
    throw (T 'install-failed-at' @{ app = $App; reason = $Message; step = $State.Step; code = $Code })
}

try {
    # The processor of Windows, not of this PowerShell (it may run emulated).
    $native = (Get-ItemProperty 'HKLM:\SYSTEM\CurrentControlSet\Control\Session Manager\Environment').PROCESSOR_ARCHITECTURE
    $arch = switch ($native) {
        'AMD64' { 'x86_64' }
        'ARM64' { 'aarch64' }
        default { Fail 'unsupported-processor' (T 'install-windows-processor' @{ processor = $native }) }
    }

    $unmet = @()
    $build = [int](Get-ItemProperty 'HKLM:\SOFTWARE\Microsoft\Windows NT\CurrentVersion').CurrentBuildNumber
    if ($MinBuild -and $build -lt [int]$MinBuild) {
        $unmet += T 'install-unmet-windows' @{ required = $MinBuild; found = $build }
    }
    # Windows reports a little less memory than is installed.
    $memory = [int]((Get-CimInstance Win32_ComputerSystem).TotalPhysicalMemory / 1MB)
    if ($MinMemoryMb -and $memory -lt [int]$MinMemoryMb) {
        $unmet += T 'install-unmet-memory' @{ required = $MinMemoryMb; found = $memory }
    }
    $cpus = [Environment]::ProcessorCount
    if ($MinCpus -and $cpus -lt [int]$MinCpus) {
        $unmet += T 'install-unmet-cpus' @{ required = $MinCpus; found = $cpus }
    }
    if ($unmet) {
        Write-Host (T 'install-unmet-title' @{ app = $App })
        $unmet | ForEach-Object { Write-Host "  - $_" }
        Write-Host (T 'install-unmet-risk')
        if (-not $Force) {
            $answer = (Read-Host (T 'install-ask-terminal')).Trim().ToLower()
            if (-not $answer -or ((T 'install-yes-answers').Split(' ') + 'y', 'yes') -notcontains $answer) {
                # The user's decision, not a failure to record.
                $State.Done = $true
                throw (T 'install-failed' @{ app = $App; reason = (T 'install-cancelled') })
            }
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
                $status = ''
                if ($_.Exception.Response) { $status = [string][int]$_.Exception.Response.StatusCode }
                Fail 'download-failed' ((T 'install-download-failed' @{ address = "$UpdateUrl/$Path" }) + " ($($_.Exception.Message))") $status
            }
            $out
        }

        $State.Step = 'download-description'
        $json = [IO.File]::ReadAllBytes((Get-File 'release.json'))
        $signature = [IO.File]::ReadAllBytes((Get-File 'release.json.sig'))
        $State.Step = 'verify-description'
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
        if (-not $signed) { Fail 'bad-signature' (T 'install-bad-signature') }

        $info = [Text.Encoding]::UTF8.GetString($json) | ConvertFrom-Json
        if ($info.app -ne $App) { Fail 'wrong-app' (T 'install-wrong-app') }
        $State.Version = [string]$info.version
        $package = $info.packages | Where-Object {
            $_.os -eq 'windows' -and $_.arch -eq $arch -and $_.kind -eq 'installer'
        } | Select-Object -First 1
        if (-not $package) { Fail 'no-package' (T 'install-no-installer' @{ version = $info.version; processor = $arch }) }
        # <version>/<name>, or just <name> on GitHub Releases (SPEC.md §Cesty vydání).
        if (($package.path -ne "$($info.version)/$($package.name)" -and $package.path -ne $package.name) -or $package.name -match '[\\/]') {
            Fail 'bad-path' (T 'install-bad-path' @{ path = $package.path })
        }

        Write-Host (T 'install-downloading' @{ app = $App; version = "$($info.version) ($arch)" })
        $State.Step = 'download-package'
        $setup = Get-File $package.path
        $State.Step = 'verify-package'
        if ((Get-Item $setup).Length -ne [int64]$package.size) {
            Fail 'bad-size' (T 'install-bad-size')
        }
        if ((Get-FileHash -Algorithm SHA256 $setup).Hash.ToLower() -ne $package.sha256) {
            Fail 'bad-checksum' (T 'install-bad-checksum')
        }

        # Silent installation for this user; the installer stops the running app
        # and starts the new one with the switches (SPEC.md §Instalátor pro Windows).
        $arguments = @('/S')
        if ($FirstRun) { $arguments += "/RUNARGS=$($FirstRun -join ' ')" }
        $State.Step = 'run-installer'
        # The installer records its own failure, more exact than its exit code.
        Remove-Item -Force -Path $Record -ErrorAction SilentlyContinue
        # Not `-Wait`: it waits for child processes too, so until the user quits
        # the app the installer starts.
        $process = Start-Process -FilePath $setup -ArgumentList $arguments -PassThru
        # Windows PowerShell 5.1 has no ExitCode unless the handle was read.
        $null = $process.Handle
        $process.WaitForExit()
        if ($process.ExitCode -ne 0) {
            if (Test-Path $Record) {
                $State.Done = $true
                $saved = @(Get-Content $Record | Where-Object { $_ -match '^(step|code)=' }) -join ', '
                throw (T 'install-failed' @{ app = $App; reason = (T 'install-installer-exit' @{ number = $process.ExitCode }) + " ($saved)" })
            }
            Fail 'installer-failed' (T 'install-installer-exit' @{ number = $process.ExitCode }) $process.ExitCode
        }
        Write-Host (T 'install-done-windows' @{ app = $App; version = $info.version })
    } finally {
        Remove-Item -Recurse -Force -Path $temp -ErrorAction SilentlyContinue
    }
} catch {
    if (-not $State.Done) {
        Save-Failure 'unexpected' ([string]$_.Exception.HResult)
        Write-Host (T 'install-failed-unexpected' @{ app = $App; step = $State.Step })
    }
    throw
}
