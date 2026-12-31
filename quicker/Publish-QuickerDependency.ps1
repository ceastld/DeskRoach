#requires -Version 7.4
<#
Package the signed-off DeskRoach build for Quicker. Only -Mode Publish
can write to the service. Uses the installed Quicker CLI session.
#>
[CmdletBinding()]
param(
    [ValidateSet('Pack', 'Check', 'Publish', 'Verify')]
    [string]$Mode = 'Pack',
    [string]$Exe = 'target/release/deskroach.exe',
    [string]$OutputDirectory = 'target/quicker-dep',
    [ValidatePattern('^[0-9a-fA-F]{64}$')]
    [string]$ExpectedSha256
)

$ErrorActionPreference = 'Stop'
$name = 'cea.deskroach'
$entryName = 'DeskRoach.exe'
if ($Mode -eq 'Publish' -and !$ExpectedSha256) {
    throw 'Pass the approved EXE hash with -ExpectedSha256 before publishing.'
}

function Get-DeskRoachLocalFile([string]$Path) {
    $file = Get-Item -LiteralPath $Path
    if ($file.PSIsContainer -or ($file.Attributes -band 0x441400) -or
        $file.FullName -match '[\\/](?:OneDrive[^\\/]*|Dropbox|iCloud[^\\/]*)[\\/]') {
        throw 'Expected a local file, not a cloud placeholder or reparse point.'
    }
    return $file
}

function Get-DeskRoachHash([IO.Stream]$Stream) {
    return (Get-FileHash -InputStream $Stream -Algorithm SHA256).Hash.ToLowerInvariant()
}

function Invoke-DeskRoachCli([string[]]$Arguments) {
    $path = (Get-Command quicker -CommandType Application | Select-Object -First 1).Source
    $cli = [Diagnostics.Process]::new()
    try {
        $cli.StartInfo = [Diagnostics.ProcessStartInfo]::new((Get-DeskRoachLocalFile $path).FullName)
        $cli.StartInfo.UseShellExecute = $false
        $cli.StartInfo.CreateNoWindow = $true
        $cli.StartInfo.RedirectStandardOutput = $true
        $cli.StartInfo.RedirectStandardError = $true
        $cli.StartInfo.StandardOutputEncoding = [Text.Encoding]::UTF8
        foreach ($arg in $Arguments) { $cli.StartInfo.ArgumentList.Add($arg) }
        [void]$cli.Start()
        $out = $cli.StandardOutput.ReadToEndAsync()
        $err = $cli.StandardError.ReadToEndAsync()
        if (!$cli.WaitForExit(180000)) {
            $cli.Kill($true)
            throw 'Quicker timed out. Use Verify to check the remote state before retrying.'
        }
        [void]$err.GetAwaiter().GetResult()
        if ($cli.ExitCode -ne 0) {
            throw "quicker dep $($Arguments[1]) failed ($($cli.ExitCode)). Check login and use Verify before another publish."
        }
        return $out.GetAwaiter().GetResult()
    } finally { $cli.Dispose() }
}

function Find-DeskRoachPackage {
    $json = Invoke-DeskRoachCli @('dep', 'find', '--name', $name, '--version', $version)
    try { $result = $json | ConvertFrom-Json -AsHashtable }
    catch { throw 'Invalid Quicker lookup response.' }
    if ($result.isSuccess -eq $false -and $result.errorCode -eq 1 -and $null -eq $result.data -and
        $result.message -cin @('未找到符合条件的包', '未找到符合版本要求的包。')) {
        return $null
    }
    # A minimum-version lookup may return a different, newer build.
    if ($result.isSuccess -ne $true -or $result.data.name -cne $name -or
        $result.data.version -cne $version -or !$result.data.downloadLinks[0]) {
        throw "Could not confirm exact package identity for $name $version. No changes made by this lookup."
    }
    $uri = [Uri]::new($result.data.downloadLinks[0], [UriKind]::Absolute)
    if ($uri.Scheme -ne 'https' -or $uri.UserInfo -or $uri.Host -ne 'files.getquicker.net') {
        throw 'Unexpected Quicker package download URL.'
    }
    return $uri
}

function Test-DeskRoachDownload([Uri]$Uri) {
    $client = [Net.Http.HttpClient]::new()
    $client.Timeout = [TimeSpan]::FromSeconds(90)
    $client.MaxResponseContentBufferSize = $frozen.Length
    try { $bytes = $client.GetByteArrayAsync($Uri).GetAwaiter().GetResult() }
    catch { throw 'Cannot retrieve the expected package. Use Verify before another publish.' }
    finally { $client.Dispose() }
    $remote = [IO.MemoryStream]::new($bytes, $false)
    try {
        if ((Get-DeskRoachHash $remote) -cne $zipHash) {
            throw 'The published ZIP differs. Do not overwrite it. Use a new version for changed bytes.'
        }
        $remote.Position = 0
        $archive = [IO.Compression.ZipArchive]::new($remote, 'Read', $true)
        try {
            $entry = $archive.Entries[0]
            if ($archive.Entries.Count -ne 1 -or $entry.FullName -cne $entryName -or $entry.Length -ne $file.Length) {
                throw 'Unexpected package layout.'
            }
            $member = $entry.Open()
            try {
                if ((Get-DeskRoachHash $member) -cne $exeHash) { throw 'Downloaded executable hash mismatch.' }
            } finally { $member.Dispose() }
        } finally { $archive.Dispose() }
    } finally { $remote.Dispose() }
}

$file = Get-DeskRoachLocalFile $Exe
$source = [IO.File]::Open($file.FullName, 'Open', 'Read', 'Read')
$buffer = [IO.MemoryStream]::new()
try {
    $version = $file.VersionInfo.FileVersion
    if ($version -notmatch '^\d+\.\d+\.\d+$' -or $file.VersionInfo.OriginalFilename -cne $entryName) {
        throw 'The EXE must have DeskRoach.exe as its original filename and a three-part file version.'
    }
    $pe = [Reflection.PortableExecutable.PEReader]::new($source, 'LeaveOpen')
    try {
        if (!$pe.PEHeaders.IsExe -or $pe.PEHeaders.CoffHeader.Machine -ne 'Amd64') {
            throw 'Expected a Windows x64 executable.'
        }
    } finally { $pe.Dispose() }
    $source.Position = 0
    $exeHash = Get-DeskRoachHash $source
    if ($ExpectedSha256 -and $exeHash -ne $ExpectedSha256) { throw 'The approved EXE hash does not match.' }

    # Fix the timestamp and use the ZIP store method for repeatable bytes.
    $source.Position = 0
    $archive = [IO.Compression.ZipArchive]::new($buffer, 'Create', $true)
    try {
        $entry = $archive.CreateEntry($entryName, [IO.Compression.CompressionLevel]::NoCompression)
        $entry.LastWriteTime = [DateTimeOffset]::new(2000, 1, 1, 0, 0, 0, [TimeSpan]::Zero)
        $entry.ExternalAttributes = 0
        $member = $entry.Open()
        try { $source.CopyTo($member) } finally { $member.Dispose() }
    } finally { $archive.Dispose() }
    $buffer.Position = 0
    $zipHash = Get-DeskRoachHash $buffer
    $folder = [IO.Directory]::CreateDirectory($ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($OutputDirectory))
    $zip = Join-Path $folder.FullName "$name.$version.zip"
    if (!(Test-Path -LiteralPath $zip)) {
        $target = [IO.File]::Open($zip, 'CreateNew', 'Write', 'None')
        try { $buffer.WriteTo($target) } finally { $target.Dispose() }
    }
} finally { $source.Dispose(); $buffer.Dispose() }

# Hold the exact file open for reading until publication and readback finish.
$frozen = [IO.File]::Open((Get-DeskRoachLocalFile $zip).FullName, 'Open', 'Read', 'Read')
try {
    if ((Get-DeskRoachHash $frozen) -cne $zipHash) {
        throw 'The output directory has another build of this version. Choose a clean staging folder.'
    }
    $status = 'packed'
    $url = $null
    if ($Mode -ne 'Pack') {
        $uri = Find-DeskRoachPackage
        $status = 'already-present'
        if (!$uri) {
            if ($Mode -eq 'Verify') { throw "No remote package for $name $version." }
            $upload = @('dep','upload','--file',$zip,'--name',$name,'--version',$version,
                '--description','桌面小强 · DeskRoach 桌面动画，Windows x64。','--public')
            if ($Mode -eq 'Check') {
                [void](Invoke-DeskRoachCli ($upload + '--dry-run'))
                $status = 'dry-run'
            } elseif ($Mode -eq 'Publish') {
                # Exactly one upload. Never retry a write after an uncertain result.
                [void](Invoke-DeskRoachCli $upload)
                $uri = Find-DeskRoachPackage
                if (!$uri) { throw 'Upload not confirmed. Use Verify before publishing again.' }
                $status = 'uploaded'
            }
        }
        if ($uri) {
            Test-DeskRoachDownload $uri
            $url = $uri.GetLeftPart([UriPartial]::Path)
        }
    }
    [ordered]@{
        packageName = $name; version = $version; status = $status
        entry = $entryName; exeBytes = $file.Length; exeSha256 = $exeHash
        zipBytes = $frozen.Length; zipSha256 = $zipHash; downloadUrl = $url
        verified = [bool]$url
    } | ConvertTo-Json
} finally { $frozen.Dispose() }
