//! macOS screen capture through the built-in `/usr/sbin/screencapture`.

use super::super::*;
use std::ffi::OsString;

pub fn capture() -> Result<Vec<u8>, Error> {
    let path = temp_path();
    let mut args: Vec<OsString> = ["-x", "-t", "png"].iter().map(OsString::from).collect();
    args.push(path.as_os_str().to_owned());
    // Full path first: a Finder-launched app may not have /usr/sbin on PATH.
    let mut full = std::process::Command::new("/usr/sbin/screencapture");
    full.args(&args);
    let mut bare = std::process::Command::new("screencapture");
    bare.args(&args);
    let ok = matches!(run(full, Duration::from_secs(8)), Ran::Exited(true))
        || matches!(run(bare, Duration::from_secs(8)), Ran::Exited(true));
    if !ok {
        let _ = std::fs::remove_file(&path);
        return Err(Error::Unavailable);
    }
    read_shot(&path)
}
