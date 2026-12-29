$ErrorActionPreference = 'Stop'
$Dir = Split-Path -Parent $MyInvocation.MyCommand.Path
$Exe = Join-Path $Dir 'z-tag.exe'
$Dll = Join-Path $Dir 'ztag_shell_ext.dll'
$Manifest = Join-Path $Dir 'AppxManifest.xml'

$ClsidCmd = '{E7A94B10-6D2C-4F8B-9A31-7C5E8F2B1001}'
$ClsidTip = '{E7A94B10-6D2C-4F8B-9A31-7C5E8F2B1002}'
$InfoTipKey = '{00021500-0000-0000-C000-000000000046}'

$Exts = @(
    'flac','mp3','wav','aiff','aif','aifc','m4a','mp4','m4b','aac','alac',
    'ogg','oga','opus','spx','ape','wv','mpc','dsf','tta','mka','wma','asf','webm'
)

if (-not (Test-Path $Exe)) { throw "Missing z-tag.exe in $Dir" }
if (-not (Test-Path $Dll)) { throw "Missing ztag_shell_ext.dll in $Dir" }

# 1. Register COM classes under HKCU (no admin required)
New-Item -Path "HKCU:\Software\Classes\CLSID\$ClsidCmd\InprocServer32" -Force | Out-Null
Set-ItemProperty -Path "HKCU:\Software\Classes\CLSID\$ClsidCmd" -Name '(default)' -Value 'Z-Tag Explorer Command'
Set-ItemProperty -Path "HKCU:\Software\Classes\CLSID\$ClsidCmd\InprocServer32" -Name '(default)' -Value $Dll
Set-ItemProperty -Path "HKCU:\Software\Classes\CLSID\$ClsidCmd\InprocServer32" -Name 'ThreadingModel' -Value 'Apartment'

New-Item -Path "HKCU:\Software\Classes\CLSID\$ClsidTip\InprocServer32" -Force | Out-Null
Set-ItemProperty -Path "HKCU:\Software\Classes\CLSID\$ClsidTip" -Name '(default)' -Value 'Z-Tag Audio InfoTip Handler'
Set-ItemProperty -Path "HKCU:\Software\Classes\CLSID\$ClsidTip\InprocServer32" -Name '(default)' -Value $Dll
Set-ItemProperty -Path "HKCU:\Software\Classes\CLSID\$ClsidTip\InprocServer32" -Name 'ThreadingModel' -Value 'Apartment'

# 2. Register classic Explorer context menu + Explorer hover InfoTip for every supported format
foreach ($ext in $Exts) {
    $base = "HKCU:\Software\Classes\SystemFileAssociations\.$ext"
    New-Item -Path "$base\shell\ZTag\command" -Force | Out-Null
    Set-ItemProperty -Path "$base\shell\ZTag" -Name '(default)' -Value 'Z-Tag'
    Set-ItemProperty -Path "$base\shell\ZTag" -Name 'Icon' -Value "$Exe,0"
    Set-ItemProperty -Path "$base\shell\ZTag\command" -Name '(default)' -Value "`"$Exe`" `"%1`""

    New-Item -Path "$base\ShellEx\$InfoTipKey" -Force | Out-Null
    Set-ItemProperty -Path "$base\ShellEx\$InfoTipKey" -Name '(default)' -Value $ClsidTip
}

# 3. Classic Directory context menu
New-Item -Path 'HKCU:\Software\Classes\Directory\shell\ZTag\command' -Force | Out-Null
Set-ItemProperty -Path 'HKCU:\Software\Classes\Directory\shell\ZTag' -Name '(default)' -Value 'Z-Tag'
Set-ItemProperty -Path 'HKCU:\Software\Classes\Directory\shell\ZTag' -Name 'Icon' -Value "$Exe,0"
Set-ItemProperty -Path 'HKCU:\Software\Classes\Directory\shell\ZTag\command' -Name '(default)' -Value "`"$Exe`" `"%1`""

# 4. Register Windows 11 Sparse MSIX package for top-level modern context menu
if (Test-Path $Manifest) {
    try {
        $existing = Get-AppxPackage -Name 'ZTag.ShellExt' -ErrorAction SilentlyContinue
        if ($existing) {
            Remove-AppxPackage -Package $existing.PackageFullName -ErrorAction SilentlyContinue
        }
        Add-AppxPackage -Register $Manifest -ExternalLocation $Dir
        Write-Output 'Windows 11 top-level context menu registered.'
    } catch {
        Write-Output "Note: Sparse MSIX registration skipped ($($_.Exception.Message)). Classic menu and hover tooltips are active."
    }
}

Write-Output 'Z-Tag Explorer integration installed cleanly.'
