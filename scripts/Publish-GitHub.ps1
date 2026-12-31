#requires -Version 7.4
[CmdletBinding()]
param([Parameter(Mandatory)][ValidateSet('Draft','Publish')][string]$Stage)
$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
Set-StrictMode -Version Latest
if ($env:GITHUB_EVENT_NAME -cne 'workflow_dispatch' -or $env:GITHUB_REF -cne 'refs/heads/main') {
    throw 'Run the Release workflow on main.'
}

$dir = 'target/publication'
$p = & ./scripts/Package.ps1 -Verify -Directory $dir
$tag = "v$($p.version)"
$repo = "repos/$env:GITHUB_REPOSITORY"
function Test-ReleaseRefs {
    $main = gh api "$repo/git/ref/heads/main" --jq .object.sha
    if ($p.commit -cne $env:GITHUB_SHA -or $p.commit -cne $main) { throw 'main moved.' }
    $refs = gh api "$repo/git/matching-refs/tags/$tag" | ConvertFrom-Json
    foreach ($ref in $refs) {
        if ($ref.ref -ceq "refs/tags/$tag") {
            if ($ref.object.type -cne 'commit' -or $ref.object.sha -cne $p.commit) {
                throw 'Release tag does not match this CI commit.'
            }
            return $true
        }
    }
    return $false
}

$hasTag = Test-ReleaseRefs
# 1.2.0 shipped through Quicker before the first CI release.
$latest = gh api "$repo/releases/latest" --jq .tag_name
if ([version]$p.version -le [version]'1.2.0' -or [version]$p.version -lt [version]$latest.TrimStart('v')) {
    throw 'Refusing to publish a pre-CI version or downgrade the latest release.'
}
$existing = @(gh release list --limit 100 --json tagName --jq '.[].tagName')
$files = @(Get-ChildItem -LiteralPath $dir -File)
if ($tag -cnotin $existing) {
    if ($Stage -ne 'Draft' -or $hasTag) { throw 'Expected a new tag and draft.' }
    $attachments = $files.FullName
    $notes = @('--generate-notes')
    $path = "release-notes/$($p.version).md"
    if (Test-Path -LiteralPath $path -PathType Leaf) { $notes = @('--notes-file', $path) }
    gh release create $tag --draft --target $p.commit --title "桌面宠物 $($p.version)" `
        @notes @attachments
}
# A later attempt can resume only from the exact same four files.
$info = gh release view $tag --json isDraft,isPrerelease,targetCommitish,assets,url | ConvertFrom-Json
if ($info.isPrerelease -or (!$hasTag -and $info.targetCommitish -cne $p.commit) -or $info.assets.Count -ne $files.Count) {
    throw 'Unexpected release target or assets. Inspect the draft before retrying.'
}
$check = Join-Path $env:RUNNER_TEMP "readback-$Stage"
gh release download $tag --dir $check
foreach ($file in $files) {
    $copy = Join-Path $check $file.Name
    if ((Get-FileHash -LiteralPath $copy).Hash -cne (Get-FileHash -LiteralPath $file.FullName).Hash) {
        throw "Remote file differs: $($file.Name)"
    }
}
if ($Stage -eq 'Publish') {
    $null = Test-ReleaseRefs
    if ($info.isDraft) { gh release edit $tag --draft=false --latest }
    if (!(Test-ReleaseRefs)) { throw 'Release tag missing.' }
    $public = gh release view $tag --json isDraft,isPrerelease,url | ConvertFrom-Json
    if ($public.isDraft -or $public.isPrerelease) { throw 'Expected a public stable release.' }
    "[GitHub Release]($($public.url))" >> $env:GITHUB_STEP_SUMMARY
}
