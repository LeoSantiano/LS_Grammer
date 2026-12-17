#Requires -Version 7.0
param(
    [switch]$LocalTest,
    [string]$ExecutablePath,
    [string]$SigningDir = $env:WRITIQ_SIGNING_DIR
)

$ErrorActionPreference = 'Stop'
if (-not $IsWindows) { throw 'MSIX packaging requires Windows and the Windows SDK.' }

$repo = Split-Path -Parent $PSScriptRoot
$desktop = Join-Path $repo 'apps/desktop'
if (-not $SigningDir) { $SigningDir = Join-Path (Split-Path -Parent $repo) '.signing' }
$SigningDir = (Resolve-Path -LiteralPath $SigningDir).Path

$config = Get-Content -Raw -LiteralPath (Join-Path $desktop 'src-tauri/tauri.conf.json') | ConvertFrom-Json
[xml]$manifest = Get-Content -Raw -LiteralPath (Join-Path $desktop 'windows-store/AppxManifest.xml')
$manifest.Package.Identity.Version = [version]::Parse("$($config.version).0").ToString(4)

if ($LocalTest) {
    $pfx = (Resolve-Path -LiteralPath (Join-Path $SigningDir 'windows-test.pfx')).Path
    $passwordFile = Join-Path $SigningDir 'passwords.env'
    $testPassword = (Get-Content -Raw -LiteralPath $passwordFile | ConvertFrom-StringData).WRITIQ_WINDOWS_TEST_PFX_PASSWORD
    if (-not $testPassword) { throw 'WRITIQ_WINDOWS_TEST_PFX_PASSWORD is missing from passwords.env.' }
    $password = ConvertTo-SecureString $testPassword -AsPlainText -Force
    Remove-Variable -Name testPassword
    $testCert = (Get-PfxData -FilePath $pfx -Password $password).EndEntityCertificates
    if (@($testCert).Count -ne 1) { throw 'windows-test.pfx must contain one signing certificate.' }
    $manifest.Package.Identity.Publisher = $testCert.Subject
    $packageName = "Writiq-$($config.version)-x64-local-test.msix"
} else {
    $identityPath = Join-Path $SigningDir 'windows-store.properties'
    $identity = @{}
    foreach ($line in Get-Content -LiteralPath $identityPath) {
        if ($line -match '^\s*(identityName|publisher|publisherDisplayName)\s*=(.*)$') {
            $identity[$Matches[1]] = $Matches[2].Trim()
        }
    }
    foreach ($key in 'identityName', 'publisher', 'publisherDisplayName') {
        if (-not $identity[$key]) { throw "Set $key from Partner Center in $identityPath." }
    }
    $manifest.Package.Identity.Name = $identity.identityName
    $manifest.Package.Identity.Publisher = $identity.publisher
    $manifest.Package.Properties.PublisherDisplayName = $identity.publisherDisplayName
    $packageName = "Writiq-$($config.version)-x64-store.msix"
}

$sdk = Get-ChildItem -LiteralPath "${env:ProgramFiles(x86)}\Windows Kits\10\bin" -Directory |
    Where-Object { $_.Name -match '^10\.\d+\.\d+\.\d+$' } |
    Sort-Object { [version]$_.Name } -Descending |
    ForEach-Object { Join-Path $_.FullName 'x64' } |
    Where-Object { (Test-Path -LiteralPath (Join-Path $_ 'makeappx.exe')) -and
        (-not $LocalTest -or (Test-Path -LiteralPath (Join-Path $_ 'signtool.exe'))) } |
    Select-Object -First 1
if (-not $sdk) { throw 'Install the Windows SDK with MakeAppx and SignTool.' }

if ($ExecutablePath) {
    $ExecutablePath = (Resolve-Path -LiteralPath $ExecutablePath).Path
} else {
    $target = 'x86_64-pc-windows-msvc'
    $targetDir = Join-Path $repo 'target'
    $previousTargetDir = $env:CARGO_TARGET_DIR
    Push-Location -LiteralPath $desktop
    try {
        $env:CARGO_TARGET_DIR = $targetDir
        pnpm tauri build --ci --no-bundle --target $target
        if ($LASTEXITCODE -ne 0) { throw 'The Tauri desktop build failed.' }
    } finally {
        $env:CARGO_TARGET_DIR = $previousTargetDir
        Pop-Location
    }
    $ExecutablePath = Join-Path $targetDir "$target/release/writiq-desktop.exe"
}

$outDir = (New-Item -ItemType Directory -Path (Join-Path $repo 'target/msix') -Force).FullName
$stage = Join-Path $outDir ('stage-' + [guid]::NewGuid().ToString('N'))
$payload = Join-Path $stage 'payload'
$package = Join-Path $stage 'package.msix'
try {
    $assets = (New-Item -ItemType Directory -Path (Join-Path $payload 'Assets')).FullName
    foreach ($logo in 'StoreLogo.png', 'Square44x44Logo.png', 'Square150x150Logo.png') {
        Copy-Item -LiteralPath (Join-Path $desktop "src-tauri/icons/$logo") -Destination $assets
    }
    Copy-Item -LiteralPath $ExecutablePath -Destination (Join-Path $payload 'writiq-desktop.exe')
    $manifest.Save((Join-Path $payload 'AppxManifest.xml'))
    & (Join-Path $sdk 'makeappx.exe') pack /d $payload /p $package /h SHA256
    if ($LASTEXITCODE -ne 0) { throw 'MakeAppx could not pack the MSIX.' }

    if ($LocalTest) {
        $certPath = "Cert:\CurrentUser\My\$($testCert.Thumbprint)"
        $lock = [Threading.Mutex]::new($false, 'Local\WritiqMsixTestSigning')
        $locked = $false
        $imported = $false
        try {
            try {
                $locked = $lock.WaitOne([TimeSpan]::FromSeconds(30))
            } catch [Threading.AbandonedMutexException] {
                $locked = $true
            }
            if (-not $locked) { throw 'Another Writiq MSIX build is using the test certificate.' }
            if (-not (Test-Path -LiteralPath $certPath)) {
                $imported = $true
                Import-PfxCertificate -FilePath $pfx -Password $password -CertStoreLocation 'Cert:\CurrentUser\My' | Out-Null
            }
            & (Join-Path $sdk 'signtool.exe') sign /fd SHA256 /s My /sha1 $testCert.Thumbprint $package
            if ($LASTEXITCODE -ne 0) { throw 'SignTool could not sign the local-test MSIX.' }
        } finally {
            try {
                if ($imported -and (Test-Path -LiteralPath $certPath)) {
                    Remove-Item -LiteralPath $certPath -DeleteKey
                }
            } finally {
                if ($locked) { $lock.ReleaseMutex() }
                $lock.Dispose()
            }
        }
    }

    $destination = Join-Path $outDir $packageName
    Move-Item -LiteralPath $package -Destination $destination -Force
    Write-Output $destination
} finally {
    if (Test-Path -LiteralPath $stage) {
        $resolvedStage = (Resolve-Path -LiteralPath $stage).Path
        if ((Split-Path -Parent $resolvedStage) -eq $outDir -and (Split-Path -Leaf $resolvedStage) -match '^stage-[0-9a-f]{32}$') {
            Remove-Item -LiteralPath $resolvedStage -Recurse -Force
        }
    }
}
