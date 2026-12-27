param(
    [Parameter(Mandatory = $true)]
    [ValidateSet("add", "remove")]
    [string]$Action,

    [Parameter(Mandatory = $true)]
    [string]$Dir
)

$ErrorActionPreference = "Stop"
$normDir = $Dir.Trim().TrimEnd('\')
if ([string]::IsNullOrWhiteSpace($normDir)) {
    exit 0
}

$current = [Environment]::GetEnvironmentVariable("Path", "User")
$parts = @()
if (-not [string]::IsNullOrWhiteSpace($current)) {
    $parts = @($current -split ';' | Where-Object {
        -not [string]::IsNullOrWhiteSpace($_) -and ($_.Trim().TrimEnd('\') -ine $normDir)
    })
}

if ($Action -eq "add") {
    $parts += $normDir
}

$newPath = ($parts -join ';')
[Environment]::SetEnvironmentVariable("Path", $newPath, "User")
Write-Host "User PATH updated ($Action): $normDir"
