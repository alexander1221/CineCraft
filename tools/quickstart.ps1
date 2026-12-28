# SPEC-001, T019. Only JSON data is read from the documentation.
$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $false  # CLI exit 1 is expected for 0 mm.
Set-StrictMode -Version Latest
$repo = Split-Path -Parent $PSScriptRoot
$cli = Join-Path $repo 'target/debug/cinecraft-cli'
if ($IsWindows) {
    Add-Type -AssemblyName System.Drawing
    $cli += '.exe'
}
$root = Join-Path $repo "target/Мои планы $([guid]::NewGuid())"
Write-Host "PowerShell $($PSVersionTable.PSVersion) | $root"

function Get-JsonExamples([string]$Path) {
    $text = Get-Content -LiteralPath (Join-Path $repo $Path) -Raw -Encoding utf8
    foreach ($block in [regex]::Matches($text, '(?ms)^~~~json\r?\n(.+?)\r?\n~~~\r?$')) {
        $block.Groups[1].Value
    }
}

function Invoke-Example([string]$Directory, [string]$Name, [string[]]$Lines, [int]$ExitCode) {
    $rows = @($Lines | & $cli --root $Directory)
    $actual = $LASTEXITCODE
    $rows | Set-Content -LiteralPath (Join-Path $Directory "$Name.jsonl") -Encoding utf8
    if ($actual -ne $ExitCode -or $rows.Count -ne $Lines.Count) {
        throw "$Name exit=$actual, rows=$($rows.Count)"
    }
    foreach ($row in $rows) { ConvertFrom-Json -InputObject $row }
}

function Test-Frame([string]$Path) {
    if (!(Test-Path -LiteralPath $Path -PathType Leaf)) { throw "Missing $Path" }
    if (!$IsWindows) { return }
    $image = [System.Drawing.Bitmap]::new($Path)
    try {
        if ($image.Width -ne 640 -or $image.Height -ne 360) { throw "Size $Path" }
        for ($y = 0; $y -lt 360; $y++) {
            for ($x = 0; $x -lt 640; $x++) {
                $white = $x -ge 240 -and $x -lt 400 -and $y -ge 100 -and $y -lt 260
                $expected = if ($white) { -1 } else { -16777216 } # opaque ARGB
                if ($image.GetPixel($x,$y).ToArgb() -ne $expected) { throw "$Path ($x,$y)" }
            }
        }
    } finally { $image.Dispose() }
}

$readme = @(Get-JsonExamples 'README.md')
$examples = @(Get-JsonExamples 'specs/001-scene-roundtrip/quickstart.md')
if ($readme.Count -ne 1 -or $examples.Count -ne 2) { throw 'Unexpected example count' }
$first = $examples[0] -split '\r?\n'
$again = $examples[1] -split '\r?\n'
if ($first.Count -ne 6 -or $again.Count -ne 3) { throw 'Unexpected command count' }

foreach ($case in @('US1','README','restart')) {
    $dir = (New-Item -ItemType Directory -Path (Join-Path $root $case) -Force).FullName
    if ($case -eq 'US1') {
        $rows = Invoke-Example $dir 'first' $first[0..2] 0
    } elseif ($case -eq 'README') {
        $rows = Invoke-Example $dir 'first' ($readme[0] -split '\r?\n') 0
    } else {
        $rows = Invoke-Example $dir 'first' $first 1
        if ($rows[4].error.code -cne 'validation' -or $rows[4].error.field -cne 'focal_mm') {
            throw 'Unexpected diagnostic'
        }
        if (($rows[1] | ConvertTo-Json -Depth 10) -cne ($rows[5] | ConvertTo-Json -Depth 10)) {
            throw 'Rejected edit changed the scene'
        }
    }
    $view = $rows[1].result
    if ($view.scene.camera.focal_mm -ne 18 -or $view.scene.camera.id -ceq $view.scene.cube.id -or
        ($view.center_px -join ',') -ne '320,180' -or [math]::Abs($view.horizontal_fov_deg - 90) -gt 6e-14) {
        throw "Unexpected inspection in $case"
    }
    Test-Frame (Join-Path $dir 'first.png')
    if ($case -eq 'US1') { continue }
    $reopened = Invoke-Example $dir 'again' $again 0
    foreach ($i in 0,1) {
        if (($rows[$i] | ConvertTo-Json -Depth 10) -cne ($reopened[$i] | ConvertTo-Json -Depth 10)) {
            throw "Changed state after restart in $case"
        }
    }
    Test-Frame (Join-Path $dir 'again.png')
}
Write-Host 'PASS US1, README, validation, restart'
