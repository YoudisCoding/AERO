param(
    [string]$OutFile = ""
)

$ErrorActionPreference = "Stop"
Add-Type -AssemblyName System.IO.Compression
Add-Type -AssemblyName System.IO.Compression.FileSystem

$extDir = $PSScriptRoot
$pkgPath = Join-Path $extDir "package.json"
$pkg = Get-Content $pkgPath -Raw | ConvertFrom-Json

$publisher = $pkg.publisher
$name      = $pkg.name
$version   = $pkg.version
$dispName  = $pkg.displayName
$desc      = $pkg.description

if ([string]::IsNullOrWhiteSpace($OutFile)) {
    $OutFile = Join-Path $extDir "$name-$version.vsix"
}

if (Test-Path $OutFile) {
    Remove-Item $OutFile -Force
}

function Escape-Xml([string]$s) {
    return [System.Security.SecurityElement]::Escape($s)
}

$contentTypesXml = @"
<?xml version="1.0" encoding="utf-8"?>
<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types">
  <Default Extension=".json" ContentType="application/json" />
  <Default Extension=".js" ContentType="application/javascript" />
  <Default Extension=".md" ContentType="text/markdown" />
  <Default Extension=".png" ContentType="image/png" />
  <Default Extension=".vsixmanifest" ContentType="text/xml" />
</Types>
"@

$dispEsc = Escape-Xml $dispName
$descEsc = Escape-Xml $desc

$manifestXml = @"
<?xml version="1.0" encoding="utf-8"?>
<PackageManifest Version="2.0.0" xmlns="http://schemas.microsoft.com/developer/vsx-schema/2011" xmlns:d="http://schemas.microsoft.com/developer/vsx-schema-design/2011">
  <Metadata>
    <Identity Language="en-US" Id="$name" Version="$version" Publisher="$publisher" />
    <DisplayName>$dispEsc</DisplayName>
    <Description xml:space="preserve">$descEsc</Description>
    <Tags>aero,arc,compiler,llvm,language</Tags>
    <Categories>Programming Languages,Snippets,Linters,Debuggers</Categories>
    <GalleryFlags>Public</GalleryFlags>
    <Properties>
      <Property Id="Microsoft.VisualStudio.Code.Engine" Value="^1.85.0" />
      <Property Id="Microsoft.VisualStudio.Code.ExtensionDependencies" Value="" />
      <Property Id="Microsoft.VisualStudio.Code.ExtensionPack" Value="" />
      <Property Id="Microsoft.VisualStudio.Code.ExtensionKind" Value="workspace" />
    </Properties>
  </Metadata>
  <Installation>
    <InstallationTarget Id="Microsoft.VisualStudio.Code" />
  </Installation>
  <Dependencies />
  <Assets>
    <Asset Type="Microsoft.VisualStudio.Code.Manifest" Path="extension/package.json" Addressable="true" />
    <Asset Type="Microsoft.VisualStudio.Services.Content.Details" Path="extension/README.md" Addressable="true" />
    <Asset Type="Microsoft.VisualStudio.Services.Icons.Default" Path="extension/icon.png" Addressable="true" />
  </Assets>
</PackageManifest>
"@

$filesToInclude = @(
    "package.json",
    "README.md",
    "language-configuration.json",
    "arc-language-configuration.json",
    "src/extension.js",
    "src/aero_predictor.js",
    "syntaxes/aero.tmLanguage.json",
    "syntaxes/arc.tmLanguage.json",
    "snippets/aero.json",
    "snippets/arc.json",
    "icons/aero-file.png",
    "icons/aero-icon-theme.json"
)

# Include official logo if user has placed icon.png inside aero-studio
if (Test-Path (Join-Path $extDir "icon.png")) {
    $filesToInclude += "icon.png"
}

$zip = [System.IO.Compression.ZipFile]::Open($OutFile, [System.IO.Compression.ZipArchiveMode]::Create)
try {
    function Add-StringEntry($archive, [string]$entryName, [string]$text) {
        $entry = $archive.CreateEntry($entryName, [System.IO.Compression.CompressionLevel]::Optimal)
        $utf8NoBom = New-Object System.Text.UTF8Encoding($false)
        $writer = New-Object System.IO.StreamWriter($entry.Open(), $utf8NoBom)
        try {
            $writer.Write($text)
        } finally {
            $writer.Dispose()
        }
    }

    Add-StringEntry $zip "[Content_Types].xml" $contentTypesXml
    Add-StringEntry $zip "extension.vsixmanifest" $manifestXml

    foreach ($rel in $filesToInclude) {
        $full = Join-Path $extDir ($rel -replace '/', '\')
        if (Test-Path $full) {
            $entryName = "extension/$rel"
            [System.IO.Compression.ZipFileExtensions]::CreateEntryFromFile($zip, $full, $entryName, [System.IO.Compression.CompressionLevel]::Optimal) | Out-Null
        } else {
            throw "Missing required extension file: $full"
        }
    }
} finally {
    $zip.Dispose()
}

$size = (Get-Item $OutFile).Length
Write-Host "VSIX packaged successfully: $OutFile ($size bytes)"
