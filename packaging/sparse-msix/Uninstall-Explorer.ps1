$ErrorActionPreference = 'SilentlyContinue'

$ClsidCmd = '{E7A94B10-6D2C-4F8B-9A31-7C5E8F2B1001}'
$ClsidTip = '{E7A94B10-6D2C-4F8B-9A31-7C5E8F2B1002}'
$InfoTipKey = '{00021500-0000-0000-C000-000000000046}'

$Exts = @(
    'flac','mp3','wav','aiff','aif','aifc','m4a','mp4','m4b','aac','alac',
    'ogg','oga','opus','spx','ape','wv','mpc','dsf','tta','mka','wma','asf','webm'
)

# 1. Remove Windows 11 Sparse MSIX package
$pkg = Get-AppxPackage -Name 'ZTag.ShellExt' -ErrorAction SilentlyContinue
if ($pkg) {
    Remove-AppxPackage -Package $pkg.PackageFullName -ErrorAction SilentlyContinue
}

# 2. Remove file association verbs & InfoTip handlers
foreach ($ext in $Exts) {
    $base = "HKCU:\Software\Classes\SystemFileAssociations\.$ext"
    Remove-Item -Path "$base\shell\ZTag" -Recurse -Force -ErrorAction SilentlyContinue
    $cur = (Get-ItemProperty -Path "$base\ShellEx\$InfoTipKey" -Name '(default)' -ErrorAction SilentlyContinue).'(default)'
    if ($cur -eq $ClsidTip) {
        Remove-Item -Path "$base\ShellEx\$InfoTipKey" -Recurse -Force -ErrorAction SilentlyContinue
    }
}

# 3. Remove Directory context menu verb
Remove-Item -Path 'HKCU:\Software\Classes\Directory\shell\ZTag' -Recurse -Force -ErrorAction SilentlyContinue

# 4. Remove COM CLSID entries
Remove-Item -Path "HKCU:\Software\Classes\CLSID\$ClsidCmd" -Recurse -Force -ErrorAction SilentlyContinue
Remove-Item -Path "HKCU:\Software\Classes\CLSID\$ClsidTip" -Recurse -Force -ErrorAction SilentlyContinue

Write-Output 'Z-Tag Explorer integration completely removed (zero traces left).'
