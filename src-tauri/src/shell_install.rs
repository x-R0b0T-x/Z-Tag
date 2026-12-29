use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::process::Command;

const SHELL_DLL: &[u8] = include_bytes!("../embedded/ztag_shell_ext.dll");
const STUB_EXE: &[u8] = include_bytes!("../embedded/ztag-stub.exe");
const APPX_MANIFEST: &[u8] = include_bytes!("../../packaging/sparse-msix/AppxManifest.xml");
const STORE_LOGO: &[u8] = include_bytes!("../../packaging/sparse-msix/Assets/StoreLogo.png");
const SQ44_LOGO: &[u8] = include_bytes!("../../packaging/sparse-msix/Assets/Square44x44Logo.png");
const SQ150_LOGO: &[u8] = include_bytes!("../../packaging/sparse-msix/Assets/Square150x150Logo.png");

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExplorerIntegrationStatus {
    pub classic_menu_installed: bool,
    pub infotip_installed: bool,
    pub win11_sparse_msix_installed: bool,
    pub dll_present: bool,
    pub manifest_present: bool,
    pub app_dir: String,
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScriptActionResult {
    pub ok: bool,
    pub output: String,
}

pub fn shell_support_dir() -> PathBuf {
    let base = std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir);
    base.join("Z-Tag").join("shell")
}

fn current_exe_path() -> PathBuf {
    std::env::current_exe().unwrap_or_else(|_| PathBuf::from("Z-Tag.exe"))
}

fn run_ps(script: &str) -> ScriptActionResult {
    let out = Command::new("powershell")
        .args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", script])
        .output();

    match out {
        Ok(o) => ScriptActionResult {
            ok: o.status.success(),
            output: format!(
                "{}{}",
                String::from_utf8_lossy(&o.stdout),
                String::from_utf8_lossy(&o.stderr)
            )
            .trim()
            .to_string(),
        },
        Err(e) => ScriptActionResult {
            ok: false,
            output: e.to_string(),
        },
    }
}

fn ps_quote(path: &Path) -> String {
    path.to_string_lossy().replace('\'', "''")
}

pub fn get_status() -> ExplorerIntegrationStatus {
    let shell_dir = shell_support_dir();
    let dll_present = shell_dir.join("ztag_shell_ext.dll").exists();
    let manifest_present = shell_dir.join("AppxManifest.xml").exists();

    let ps = r#"
$classic = Test-Path 'HKCU:\Software\Classes\Directory\shell\ZTag'
$infotip = Test-Path 'HKCU:\Software\Classes\CLSID\{E7A94B10-6D2C-4F8B-9A31-7C5E8F2B1002}'
$msix = $null -ne (Get-AppxPackage -Name 'ZTag.ShellExt' -ErrorAction SilentlyContinue)
Write-Output "$classic|$infotip|$msix"
"#;
    let res = run_ps(ps);
    let (classic, infotip, msix, message) = if res.ok {
        let parts: Vec<&str> = res.output.lines().last().unwrap_or("").split('|').collect();
        (
            parts.first().copied().unwrap_or("") == "True",
            parts.get(1).copied().unwrap_or("") == "True",
            parts.get(2).copied().unwrap_or("") == "True",
            String::new(),
        )
    } else {
        (false, false, false, res.output)
    };

    ExplorerIntegrationStatus {
        classic_menu_installed: classic,
        infotip_installed: infotip,
        win11_sparse_msix_installed: msix,
        dll_present,
        manifest_present,
        app_dir: shell_dir.to_string_lossy().to_string(),
        message,
    }
}

pub fn install() -> ScriptActionResult {
    let shell_dir = shell_support_dir();
    let assets_dir = shell_dir.join("Assets");
    let exe_path = current_exe_path();

    if let Err(e) = std::fs::create_dir_all(&assets_dir) {
        return ScriptActionResult {
            ok: false,
            output: format!("Failed to create shell folder: {}", e),
        };
    }

    let write_pair = [
        (shell_dir.join("ztag_shell_ext.dll"), SHELL_DLL),
        (shell_dir.join("ztag-stub.exe"), STUB_EXE),
        (shell_dir.join("AppxManifest.xml"), APPX_MANIFEST),
        (assets_dir.join("StoreLogo.png"), STORE_LOGO),
        (assets_dir.join("Square44x44Logo.png"), SQ44_LOGO),
        (assets_dir.join("Square150x150Logo.png"), SQ150_LOGO),
    ];

    for (dest, bytes) in write_pair {
        if let Err(e) = std::fs::write(&dest, bytes) {
            // If DLL is currently locked by Explorer, keep existing file if identical/present
            if !dest.exists() {
                return ScriptActionResult {
                    ok: false,
                    output: format!("Failed to write {}: {}", dest.display(), e),
                };
            }
        }
    }

    if let Err(e) = std::fs::write(
        shell_dir.join("ztag_exe_path.txt"),
        exe_path.to_string_lossy().as_bytes(),
    ) {
        return ScriptActionResult {
            ok: false,
            output: format!("Failed to write ztag_exe_path.txt: {}", e),
        };
    }

    let dir_q = ps_quote(&shell_dir);
    let exe_q = ps_quote(&exe_path);
    let dll_q = ps_quote(&shell_dir.join("ztag_shell_ext.dll"));
    let manifest_q = ps_quote(&shell_dir.join("AppxManifest.xml"));

    let ps = format!(
        r#"
$ErrorActionPreference = 'Stop'
$Dir = '{dir_q}'
$Exe = '{exe_q}'
$Dll = '{dll_q}'
$Manifest = '{manifest_q}'

$ClsidCmd = '{{E7A94B10-6D2C-4F8B-9A31-7C5E8F2B1001}}'
$ClsidTip = '{{E7A94B10-6D2C-4F8B-9A31-7C5E8F2B1002}}'
$InfoTipKey = '{{00021500-0000-0000-C000-000000000046}}'
$Exts = @(
    'flac','mp3','wav','aiff','aif','aifc','m4a','mp4','m4b','aac','alac',
    'ogg','oga','opus','spx','ape','wv','mpc','dsf','tta','mka','wma','asf','webm'
)

New-Item -Path "HKCU:\Software\Classes\CLSID\$ClsidCmd\InprocServer32" -Force | Out-Null
Set-ItemProperty -Path "HKCU:\Software\Classes\CLSID\$ClsidCmd" -Name '(default)' -Value 'Z-Tag Explorer Command'
Set-ItemProperty -Path "HKCU:\Software\Classes\CLSID\$ClsidCmd\InprocServer32" -Name '(default)' -Value $Dll
Set-ItemProperty -Path "HKCU:\Software\Classes\CLSID\$ClsidCmd\InprocServer32" -Name 'ThreadingModel' -Value 'Apartment'

New-Item -Path "HKCU:\Software\Classes\CLSID\$ClsidTip\InprocServer32" -Force | Out-Null
Set-ItemProperty -Path "HKCU:\Software\Classes\CLSID\$ClsidTip" -Name '(default)' -Value 'Z-Tag Audio InfoTip Handler'
Set-ItemProperty -Path "HKCU:\Software\Classes\CLSID\$ClsidTip\InprocServer32" -Name '(default)' -Value $Dll
Set-ItemProperty -Path "HKCU:\Software\Classes\CLSID\$ClsidTip\InprocServer32" -Name 'ThreadingModel' -Value 'Apartment'

foreach ($ext in $Exts) {{
    $base = "HKCU:\Software\Classes\SystemFileAssociations\.$ext"
    New-Item -Path "$base\shell\ZTag\command" -Force | Out-Null
    Set-ItemProperty -Path "$base\shell\ZTag" -Name '(default)' -Value 'Z-Tag'
    Set-ItemProperty -Path "$base\shell\ZTag" -Name 'Icon' -Value "$Exe,0"
    Set-ItemProperty -Path "$base\shell\ZTag\command" -Name '(default)' -Value "`"$Exe`" `"%1`""

    New-Item -Path "$base\ShellEx\$InfoTipKey" -Force | Out-Null
    Set-ItemProperty -Path "$base\ShellEx\$InfoTipKey" -Name '(default)' -Value $ClsidTip
}}

New-Item -Path 'HKCU:\Software\Classes\Directory\shell\ZTag\command' -Force | Out-Null
Set-ItemProperty -Path 'HKCU:\Software\Classes\Directory\shell\ZTag' -Name '(default)' -Value 'Z-Tag'
Set-ItemProperty -Path 'HKCU:\Software\Classes\Directory\shell\ZTag' -Name 'Icon' -Value "$Exe,0"
Set-ItemProperty -Path 'HKCU:\Software\Classes\Directory\shell\ZTag\command' -Name '(default)' -Value "`"$Exe`" `"%1`""

try {{
    $existing = Get-AppxPackage -Name 'ZTag.ShellExt' -ErrorAction SilentlyContinue
    if ($existing) {{
        Remove-AppxPackage -Package $existing.PackageFullName -ErrorAction SilentlyContinue
    }}
    Add-AppxPackage -Register $Manifest -ExternalLocation $Dir
    Write-Output 'Windows 11 Explorer integration installed.'
}} catch {{
    Write-Output "Classic menu + tooltips installed (MSIX note: $($_.Exception.Message))."
}}
"#
    );

    run_ps(&ps)
}

pub fn uninstall() -> ScriptActionResult {
    let root_dir = shell_support_dir()
        .parent()
        .map(|p| p.to_path_buf())
        .unwrap_or_else(shell_support_dir);
    let root_q = ps_quote(&root_dir);

    let ps = format!(
        r#"
$ErrorActionPreference = 'SilentlyContinue'
$ClsidCmd = '{{E7A94B10-6D2C-4F8B-9A31-7C5E8F2B1001}}'
$ClsidTip = '{{E7A94B10-6D2C-4F8B-9A31-7C5E8F2B1002}}'
$InfoTipKey = '{{00021500-0000-0000-C000-000000000046}}'
$Exts = @(
    'flac','mp3','wav','aiff','aif','aifc','m4a','mp4','m4b','aac','alac',
    'ogg','oga','opus','spx','ape','wv','mpc','dsf','tta','mka','wma','asf','webm'
)

$pkg = Get-AppxPackage -Name 'ZTag.ShellExt' -ErrorAction SilentlyContinue
if ($pkg) {{
    Remove-AppxPackage -Package $pkg.PackageFullName -ErrorAction SilentlyContinue
}}

foreach ($ext in $Exts) {{
    $base = "HKCU:\Software\Classes\SystemFileAssociations\.$ext"
    Remove-Item -Path "$base\shell\ZTag" -Recurse -Force -ErrorAction SilentlyContinue
    $cur = (Get-ItemProperty -Path "$base\ShellEx\$InfoTipKey" -Name '(default)' -ErrorAction SilentlyContinue).'(default)'
    if ($cur -eq $ClsidTip) {{
        Remove-Item -Path "$base\ShellEx\$InfoTipKey" -Recurse -Force -ErrorAction SilentlyContinue
    }}
}}

Remove-Item -Path 'HKCU:\Software\Classes\Directory\shell\ZTag' -Recurse -Force -ErrorAction SilentlyContinue
Remove-Item -Path "HKCU:\Software\Classes\CLSID\$ClsidCmd" -Recurse -Force -ErrorAction SilentlyContinue
Remove-Item -Path "HKCU:\Software\Classes\CLSID\$ClsidTip" -Recurse -Force -ErrorAction SilentlyContinue

if (Test-Path '{root_q}') {{
    Remove-Item -Path '{root_q}' -Recurse -Force -ErrorAction SilentlyContinue
}}
Write-Output 'Z-Tag Explorer integration removed.'
"#
    );

    run_ps(&ps)
}
