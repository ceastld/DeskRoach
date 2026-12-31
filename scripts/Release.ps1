#requires -Version 7.4
<#
.SYNOPSIS
Promote a Windows CI build with the existing local gh and quicker sessions.
Check is read-only. Publish dispatches GitHub and then distributes its verified
ZIP locally. Verify only compares an existing release to Quicker.
#>
[CmdletBinding()]
param(
    [Parameter(Mandatory)][ValidatePattern('^\d+\.\d+\.\d+$')][string]$Version,
    [ValidateSet('Check','Publish','Verify')][string]$Mode = 'Check'
)
Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
$repo = 'ceastld/DeskRoach'
$tag = "v$Version"
$work = "target/local-release/$([guid]::NewGuid().ToString('N'))"

function Test-Candidate([string]$Directory, $Expected) {
    $actual = & ./scripts/Package.ps1 -Directory $Directory -Verify
    if ($actual.version -cne $Version -or $actual.commit -cne $head -or
        ($Expected -and ($actual.exeSha256 -cne $Expected.exeSha256 -or
                         $actual.zipSha256 -cne $Expected.zipSha256))) {
        throw 'Version, revision or bytes differ from the selected CI build.'
    }
    return $actual
}

function Invoke-LocalQuicker([string]$Action, [string]$Directory, $Package) {
    $exe = Join-Path $Directory $Package.exe
    $result = & ./quicker/Publish-QuickerDependency.ps1 -Mode $Action -Exe $exe `
        -OutputDirectory $Directory -ExpectedSha256 $Package.exeSha256 | ConvertFrom-Json
    if ($result.version -cne $Version -or $result.zipSha256 -cne $Package.zipSha256 -or
        $result.exeSha256 -cne $Package.exeSha256 -or
        (!$result.verified -and !($Action -eq 'Check' -and $result.status -eq 'dry-run'))) {
        throw 'Unexpected Quicker receipt. Verify the remote package before retrying.'
    }
    $receipt = Join-Path $work "quicker-$Action.json"
    $result | ConvertTo-Json | Set-Content -LiteralPath $receipt -Encoding utf8NoBOM
    Write-Host "Quicker $Action receipt: $receipt"
    return $result
}

Push-Location (Join-Path $PSScriptRoot '..')
try {
    $head = git rev-parse HEAD
    $candidate = $null
    if ($Mode -ne 'Verify') {
        $dir = Join-Path $work 'package'
        $download = & ./scripts/Get-CiPackage.ps1 -Version $Version -Directory $dir
        $candidate = Test-Candidate $dir $download
        $preflight = Invoke-LocalQuicker 'Check' $dir $candidate
        if ($Mode -eq 'Check') { return $preflight }
    }

    if ($Mode -eq 'Publish') {
        $main = gh api "repos/$repo/git/ref/heads/main" --jq .object.sha
        if ($main -cne $head -or [version]$Version -le [version]'1.2.0') {
            throw 'Publish a new version above 1.2.0 from the current main commit.'
        }
        $tags = @(gh release list --repo $repo --exclude-drafts --limit 100 --json tagName --jq '.[].tagName')
        if ($tag -cnotin $tags) {
            # Bind this dispatch to the checked commit even if main advances.
            $run = gh api "repos/$repo/actions/workflows/release.yml/dispatches" -X POST `
                -H 'X-GitHub-Api-Version: 2026-03-10' -f 'ref=main' -f 'inputs[mode]=github' `
                -f "inputs[version]=$Version" -f "inputs[expected_commit]=$head" | ConvertFrom-Json
            Write-Host "GitHub Release: $($run.html_url)"
            gh run watch $run.workflow_run_id --repo $repo --compact --exit-status --interval 5 | Out-Host
        }
    }

    # Download the published files even on recovery, without rebuilding.
    $release = gh release view $tag --repo $repo --json isDraft,isPrerelease,assets | ConvertFrom-Json
    $ref = gh api "repos/$repo/git/ref/tags/$tag" | ConvertFrom-Json
    if ($release.isDraft -or $release.isPrerelease -or $release.assets.Count -ne 4 -or
        $ref.object.type -cne 'commit' -or $ref.object.sha -cne $head) {
        throw 'Expected a public release with four files and the exact local tag commit.'
    }
    $published = Join-Path $work 'published'
    gh release download $tag --repo $repo --dir $published
    $package = Test-Candidate $published $candidate
    if ($Mode -eq 'Publish' -and (gh api "repos/$repo/git/ref/heads/main" --jq .object.sha) -cne $head) {
        throw 'main moved. Quicker upload stopped.'
    }
    Invoke-LocalQuicker $Mode $published $package
} finally {
    Pop-Location
}
