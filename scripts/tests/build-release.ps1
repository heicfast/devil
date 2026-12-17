# Run with Windows PowerShell and Python 3.10+. No Cargo, DXC, NSIS or network required.
$ErrorActionPreference = 'Stop'
$temp = [IO.Path]::GetTempPath()
$fixture = Join-Path $temp ('vodka-package-[local]-' + [guid]::NewGuid().ToString('N'))
$packager = Join-Path $fixture 'scripts\build-release.ps1'
$mirror = Join-Path $PSScriptRoot '..\publish-mirror.ps1'
$mirrorArgs = @{ Tag = 'v1.2.3'; Dist = Join-Path $fixture 'dist'; CheckAssets = $true }
$target = Join-Path $fixture 'target'

function Set-FixtureFile([string]$Name, [string]$Content) {
    $path = Join-Path $fixture $Name
    [void][IO.Directory]::CreateDirectory([IO.Path]::GetDirectoryName($path))
    [IO.File]::WriteAllText($path, $Content)
}

# No commits needed. Leave status to Git so the test exercises its real porcelain output.
function git {
    if ($args[2] -eq 'rev-parse') { return 'a' * 40 }
    & git.exe @args
}

function Assert-MirrorFailure([string]$Pattern) {
    try {
        & $mirror @mirrorArgs
    } catch {
        if ($_.Exception.Message -notmatch $Pattern) { throw }
        return
    }
    throw "Expected mirror asset validation to fail with '$Pattern'."
}

function Assert-PackageFailure([string]$Pattern) {
    try {
        & $packager -TargetDir $target -SkipBuild -SkipInstaller
    } catch {
        if ($_.Exception.Message -notmatch $Pattern) { throw }
        return
    }
    throw "Expected packaging to fail with '$Pattern'."
}

try {
    [void][IO.Directory]::CreateDirectory((Split-Path -Parent $packager))
    Copy-Item -LiteralPath (Join-Path $PSScriptRoot '..\build-release.ps1') -Destination $packager
    foreach ($file in @('LICENSE', 'README.md', 'scripts/get-runtimes.ps1', 'crates/larp-ultrawide/CREDITS.txt',
        'crates/larp-gpu/d3d12ma/LICENSE.txt', 'crates/larp-gpu/d3d12ma/NOTICES.txt')) {
        Set-FixtureFile $file 'fixture'
    }
    $package = 'name = "larp-launcher"' + "`n" + 'version = "1.2.3"'
    $lock = 'launcher/src-tauri/Cargo.lock'
    Set-FixtureFile 'launcher/src-tauri/Cargo.toml' "[package]`n$package"
    Set-FixtureFile $lock "version = 4`n[[package]]`n$package"
    Set-FixtureFile 'launcher/package.json' '{"version":"1.2.3"}'
    Set-FixtureFile 'launcher/src-tauri/tauri.conf.json' '{"version":"1.2.3"}'
    Set-FixtureFile 'CHANGELOG.md' "## Unreleased`n## 1.2.3 - Example"
    $rust = 'crates/larp-gpu/src/retired_shaders.rs'
    $list = 'const RETIRED: &[&str] = &['
    Set-FixtureFile $rust ($list + " // ignored`n" + '"aaaaaaaaaaaaaaaa.pixel",];')
    $shadow = '191ecaed66eea3b1.compute'
    $odName = "shader-replace/nvidia-od/$shadow.dxil"
    # Two sources take the view heap layout (one with inline ray queries, so
    # its tier markers ship beside its wide build); the third is agnostic.
    $fixtureShaders = @(
        @{ Stem = 'aaaaaaaaaaaaaaaa.pixel'; Content = 'fixture' },
        @{ Stem = 'bbbbbbbbbbbbbbbb.compute'; Content = "#include `"view_heap_layout.hlsli`"`nRayQuery" },
        @{ Stem = $shadow; Content = "#include `"view_heap_layout.hlsli`"" }
    )
    foreach ($shader in $fixtureShaders) {
        Set-FixtureFile "shaders/replace/$($shader.Stem).hlsl" $shader.Content
        Set-FixtureFile "target/shader-replace/$($shader.Stem).dxil" ('0' * 32)
        if ($shader.Stem -ne 'aaaaaaaaaaaaaaaa.pixel') {
            Set-FixtureFile "target/shader-replace/heap-2097152/$($shader.Stem).dxil" ('3' * 32)
            Set-FixtureFile "target/shader-replace/$($shader.Stem).heapwide" ''
        }
    }
    foreach ($marker in 'bbbbbbbbbbbbbbbb.compute.rtq', 'heap-2097152/bbbbbbbbbbbbbbbb.compute.rtq') {
        Set-FixtureFile "target/shader-replace/$marker" ''
    }
    $sidecars = foreach ($suffix in 'cbvs', 'srvs', 'tsrvs', 'tuavs') {
        $name = "bbbbbbbbbbbbbbbb.compute.$suffix"
        Set-FixtureFile "shaders/replace/$name" $suffix
        Set-FixtureFile "target/shader-replace/$name" $suffix
        "shader-replace/$name"
    }
    Set-FixtureFile "target/$odName" ('2' * 32)
    Set-FixtureFile "target/shader-replace/nvidia-od/heap-2097152/$shadow.dxil" ('5' * 32)
    Set-FixtureFile 'target/shader-replace/nvidia-od/bbbbbbbbbbbbbbbb.compute.dxil' 'unrelated'
    $id = 'VODKA-BUILD-ID:aaaaaaaaaaaa-20260101000000;'
    Set-FixtureFile 'target/x86_64-pc-windows-msvc/release/vodka.exe' $id
    Set-FixtureFile 'target/launcher/release/larp-launcher.exe' $id
    & git.exe init --quiet $fixture
    if ($LASTEXITCODE) { throw 'Fixture git init failed.' }
    # Ignore only the baseline files and outputs. New inputs must remain visible.
    $baseline = Get-ChildItem -LiteralPath $fixture -Recurse -File |
        ForEach-Object { $_.FullName.Substring($fixture.Length).Replace('\', '/') }
    Set-FixtureFile '.git/info/exclude' (($baseline + '/dist/') -join "`n")
    foreach ($i in 1..7) { Set-FixtureFile "launcher/src-tauri/icons/icon-$i.png" 'draft' }
    Set-FixtureFile 'dist/VODKA-Setup.exe' 'old installer'
    Set-FixtureFile 'dist/vodka-win64.zip' 'old zip'
    Set-FixtureFile 'dist/vodka-win64/README.md' 'old folder'
    $setup = Join-Path $fixture 'dist\VODKA-Setup.exe'
    $zip = Join-Path $fixture 'dist\vodka-win64.zip'
    # A missing installer tool must be diagnosed before checking an absent
    # binary, even in a checkout whose name contains wildcard characters.
    $oldNsis = $env:MAKENSIS
    try {
        $env:MAKENSIS = 'missing-' + [guid]::NewGuid().ToString('N') + '.exe'
        try {
            & $packager -TargetDir (Join-Path $fixture 'missing') -SkipBuild
            throw 'Expected the installer preflight to fail.'
        } catch {
            if ($_.Exception.Message -notmatch 'MAKENSIS points to') { throw }
        }
    } finally {
        if ($null -eq $oldNsis) { Remove-Item -LiteralPath Env:MAKENSIS -ErrorAction SilentlyContinue }
        else { $env:MAKENSIS = $oldNsis }
    }

    $handle = [IO.File]::Open($setup, 'Open', 'Read', 'None')
    try { Assert-PackageFailure 'VODKA-Setup\.exe' } finally { $handle.Dispose() }
    if ([IO.File]::ReadAllText($zip) -ne 'old zip') { throw 'Published zip with locked installer.' }
    if ([IO.File]::ReadAllText((Join-Path $fixture 'dist\vodka-win64\README.md')) -ne 'old folder') {
        throw 'Did not restore the previous folder with locked installer.'
    }
    & {
        # Dot-source only the fixture copy, in an isolated scope, to exercise
        # the real environment helper without invoking cargo, pnpm or NSIS.
        . $packager -TargetDir $target -SkipBuild -SkipInstaller
        $key = 'VODKA_FIXTURE_' + [guid]::NewGuid().ToString('N')
        try {
            Invoke-Build $fixture @{ $key = '1' } {
                if ([Environment]::GetEnvironmentVariable($key) -ne '1') { throw 'Variable not set.' }
                $LASTEXITCODE = 0
            }
            if ($null -ne [Environment]::GetEnvironmentVariable($key)) { throw 'Absent variable became empty.' }
            [Environment]::SetEnvironmentVariable($key, 'prior')
            try {
                Invoke-Build $fixture @{ $key = $null } {
                    if ($null -ne [Environment]::GetEnvironmentVariable($key)) { throw 'Variable not removed.' }
                    throw 'Simulated command failure.'
                }
                throw 'Ignored command failure.'
            } catch {
                if ($_.Exception.Message -ne 'Simulated command failure.') { throw }
            }
            if ([Environment]::GetEnvironmentVariable($key) -ne 'prior') { throw 'Variable not restored.' }
        } finally {
            Remove-Item -LiteralPath "Env:$key" -ErrorAction SilentlyContinue
        }
    }
    if (Test-Path -LiteralPath $setup) { throw 'Stale installer survived.' }
    $sums = [IO.File]::ReadAllText((Join-Path $fixture 'dist\SHA256SUMS.txt')).Trim()
    if ($sums -ne "$((Get-FileHash -LiteralPath $zip).Hash)  vodka-win64.zip") { throw 'Incorrect sums.' }
    $archive = [IO.Compression.ZipFile]::OpenRead($zip)
    try {
        $shaders = @($archive.Entries.FullName -like 'shader-replace/*')
        $expected = @('shader-replace/bbbbbbbbbbbbbbbb.compute.dxil', "shader-replace/$shadow.dxil", $odName) + $sidecars + @(
            'shader-replace/heap-2097152/bbbbbbbbbbbbbbbb.compute.dxil',
            'shader-replace/heap-2097152/191ecaed66eea3b1.compute.dxil',
            'shader-replace/nvidia-od/heap-2097152/191ecaed66eea3b1.compute.dxil',
            'shader-replace/bbbbbbbbbbbbbbbb.compute.rtq',
            'shader-replace/heap-2097152/bbbbbbbbbbbbbbbb.compute.rtq',
            'shader-replace/bbbbbbbbbbbbbbbb.compute.heapwide',
            'shader-replace/191ecaed66eea3b1.compute.heapwide'
        )
        if (Compare-Object $expected $shaders) {
            throw "Unexpected packaged shaders: $shaders"
        }
        $reader = [IO.StreamReader]::new($archive.GetEntry($odName).Open())
        try {
            if ($reader.ReadToEnd() -ne ('2' * 32)) { throw 'Wrong Blackwell shader in ZIP.' }
        } finally { $reader.Dispose() }
        $wide = [IO.StreamReader]::new($archive.GetEntry('shader-replace/heap-2097152/191ecaed66eea3b1.compute.dxil').Open())
        try {
            if ($wide.ReadToEnd() -ne ('3' * 32)) { throw 'Wrong wide shader in ZIP.' }
        } finally { $wide.Dispose() }
    } finally { $archive.Dispose() }

    $assets = @(& $mirror @mirrorArgs)
    if (Compare-Object @('vodka-win64.zip', 'SHA256SUMS.txt') $assets) { throw "Unexpected Windows assets: $assets" }

    $odPath = Join-Path $fixture "target/$odName"
    Remove-Item -LiteralPath $odPath
    Assert-PackageFailure 'Missing shader output .*nvidia-od'
    Set-FixtureFile "target/$odName" 'short'
    Assert-PackageFailure 'nvidia-od.*incomplete or stale'
    Set-FixtureFile "target/$odName" ('0' * 32)
    Assert-PackageFailure 'identical to the optimized shader'
    Set-FixtureFile "target/$odName" ('2' * 32)
    [IO.File]::SetLastWriteTimeUtc($odPath, [DateTime]::UtcNow.AddDays(-1))
    Assert-PackageFailure 'nvidia-od.*incomplete or stale'
    Set-FixtureFile "target/$odName" ('2' * 32)
    # The wide Blackwell shadow must be its own build too.
    $odWidePath = "target/shader-replace/nvidia-od/heap-2097152/$shadow.dxil"
    Remove-Item -LiteralPath (Join-Path $fixture $odWidePath)
    Assert-PackageFailure 'Missing shader output .*heap-2097152'
    Set-FixtureFile "target/shader-replace/nvidia-od/heap-2097152/$shadow.dxil" ('3' * 32)
    Assert-PackageFailure 'identical to the wide optimized shader'
    Set-FixtureFile "target/shader-replace/nvidia-od/heap-2097152/$shadow.dxil" ('5' * 32)
    # A missing ray-query marker is a missing tier guard, not a rebuild nicety.
    Remove-Item -LiteralPath (Join-Path $fixture 'target/shader-replace/bbbbbbbbbbbbbbbb.compute.rtq')
    Assert-PackageFailure 'Missing shader marker .*rtq'
    Set-FixtureFile 'target/shader-replace/bbbbbbbbbbbbbbbb.compute.rtq' ''
    # A missing heap-wide marker serves the wrong bytes on a wide host.
    Remove-Item -LiteralPath (Join-Path $fixture 'target/shader-replace/191ecaed66eea3b1.compute.heapwide')
    Assert-PackageFailure 'Missing shader marker .*heapwide'
    Set-FixtureFile 'target/shader-replace/191ecaed66eea3b1.compute.heapwide' ''
    # A wide build that is not its own bytes is the portable slot math misread.
    Remove-Item -LiteralPath (Join-Path $fixture 'target/shader-replace/heap-2097152/bbbbbbbbbbbbbbbb.compute.dxil')
    Assert-PackageFailure 'Missing shader output .*heap-2097152'
    Set-FixtureFile 'target/shader-replace/heap-2097152/bbbbbbbbbbbbbbbb.compute.dxil' ('3' * 32)
    $extra = 'dist/vodka-win64/shader-replace/nvidia-od/bbbbbbbbbbbbbbbb.compute.dxil'
    Set-FixtureFile $extra 'user file'
    Assert-PackageFailure 'Move .*nvidia-od.*bbbbbbbbbbbbbbbb'
    Remove-Item -LiteralPath (Join-Path $fixture $extra)
    & $packager -TargetDir $target -SkipBuild -SkipInstaller

    Set-FixtureFile $lock ("[[package]]`n$package" -replace '1\.2\.3', '1.2.4')
    Assert-PackageFailure 'Versions disagree: .*Cargo\.lock=1\.2\.4'
    Set-FixtureFile $lock ("[[package]]`n$package" -replace 'larp-launcher', 'other')
    Assert-PackageFailure 'Expected one larp-launcher package'
    Set-FixtureFile $lock "[[package]]`n$package"
    Set-FixtureFile 'launcher/package.json' '{}'
    Assert-PackageFailure 'Versions disagree'
    Set-FixtureFile 'launcher/package.json' '{"version":"1.2.3"}'
    foreach ($bad in 'missing', "$list];", ($list + '"aaaaaaaaaaaaaaaa.pixel", UNKNOWN];')) {
        Set-FixtureFile $rust $bad
        Assert-PackageFailure 'RETIRED'
    }
    Set-FixtureFile $rust ($list + '"aaaaaaaaaaaaaaaa.pixel"];')
    Set-FixtureFile 'launcher/src-tauri/icons/icon-8.png' 'unexpected'
    Assert-PackageFailure '\?\? launcher/src-tauri/icons/icon-8\.png'
    Remove-Item -LiteralPath (Join-Path $fixture 'launcher/src-tauri/icons/icon-8.png')
    Set-FixtureFile 'shaders/replace/local.hlsli' 'untracked'
    Assert-PackageFailure '\?\? shaders/replace/local\.hlsli'
    Set-FixtureFile 'target/shader-replace/bbbbbbbbbbbbbbbb.compute.dxil' ('1' * 32)
    Set-FixtureFile "target/shader-replace/$shadow.dxil" ('0' * 32)
    Set-FixtureFile "target/$odName" ('2' * 32)
    # The whole build tree must be as fresh as its sources: the wide-heap
    # builds, the ray-query markers and the heap-wide markers count too.
    Set-FixtureFile 'target/shader-replace/heap-2097152/bbbbbbbbbbbbbbbb.compute.dxil' ('3' * 32)
    Set-FixtureFile "target/shader-replace/heap-2097152/$shadow.dxil" ('3' * 32)
    Set-FixtureFile "target/shader-replace/nvidia-od/heap-2097152/$shadow.dxil" ('5' * 32)
    Set-FixtureFile 'target/shader-replace/bbbbbbbbbbbbbbbb.compute.rtq' ''
    Set-FixtureFile 'target/shader-replace/heap-2097152/bbbbbbbbbbbbbbbb.compute.rtq' ''
    Set-FixtureFile 'target/shader-replace/bbbbbbbbbbbbbbbb.compute.heapwide' ''
    Set-FixtureFile "target/shader-replace/$shadow.heapwide" ''
    & $packager -TargetDir $target -SkipBuild -SkipInstaller -AllowDirty
    Write-Host 'Release packaging checks passed.'
} finally {
    if ((Test-Path -LiteralPath $fixture) -and (Resolve-Path -LiteralPath $fixture).ProviderPath -eq $fixture -and
        $fixture.StartsWith($temp, [StringComparison]::OrdinalIgnoreCase)) {
        Remove-Item -LiteralPath $fixture -Recurse -Force
    }
}
