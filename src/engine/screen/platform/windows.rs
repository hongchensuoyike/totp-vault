//! Windows screen capture through Windows PowerShell (`CopyFromScreen`).

use super::super::*;

/// Copy the whole virtual desktop (all monitors) into a PNG through .NET. PowerShell ships
/// with Windows, so this needs no native crate or build-time library.
const SCRIPT: &str = r#"
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Windows.Forms
Add-Type -AssemblyName System.Drawing
$b = [System.Windows.Forms.SystemInformation]::VirtualScreen
$bmp = New-Object System.Drawing.Bitmap $b.Width, $b.Height
try {
  $g = [System.Drawing.Graphics]::FromImage($bmp)
  try {
$g.CopyFromScreen($b.Left, $b.Top, 0, 0, $bmp.Size)
  } finally { $g.Dispose() }
  $bmp.Save($env:TOTP_VAULT_SCREEN_PATH, [System.Drawing.Imaging.ImageFormat]::Png)
} finally { $bmp.Dispose() }
"#;

pub fn capture() -> Result<Vec<u8>, Error> {
    let path = temp_path();
    let mut cmd = std::process::Command::new("powershell.exe");
    cmd.args([
        "-NoProfile",
        "-NonInteractive",
        "-ExecutionPolicy",
        "Bypass",
        "-Command",
        SCRIPT,
    ])
    .env("TOTP_VAULT_SCREEN_PATH", &path);
    // CREATE_NO_WINDOW: no console flashes over the desktop being captured.
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000);
    }
    if !matches!(run(cmd, Duration::from_secs(10)), Ran::Exited(true)) {
        let _ = std::fs::remove_file(&path);
        return Err(Error::Unavailable);
    }
    read_shot(&path)
}
