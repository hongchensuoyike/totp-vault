//! Linux screen capture: XDG desktop portal Screenshot over D-Bus, with local desktop tools as fallback.

use super::super::*;
use std::collections::HashMap;
use std::ffi::OsString;

/// A whole-desktop shot is fast; this only stops a hung portal from holding the worker
/// forever. (The local tools below get their own per-command deadline.)
const CAPTURE_TIMEOUT: Duration = Duration::from_secs(15);

/// The portal is the one backend that works on both Wayland and X11. The desktop's own
/// screenshot service may still be missing (a bare WM without xdg-desktop-portal), so the
/// local tools below are tried when the portal itself cannot be reached.
pub fn capture() -> Result<Vec<u8>, Error> {
    match portal_capture() {
        Ok(bytes) => Ok(bytes),
        Err(Error::Denied) => Err(Error::Denied),
        Err(portal_error) => commands_capture().map_err(|_| portal_error),
    }
}

/// Run the portal call with a hard deadline. zbus' blocking iterator has no timeout of its
/// own, so the call runs on a helper thread and we stop waiting after a few seconds; the
/// abandoned thread drops its connection when the backend finally answers.
fn portal_capture() -> Result<Vec<u8>, Error> {
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::Builder::new()
        .name("portal-shot".into())
        .spawn(move || {
            let _ = tx.send(portal_capture_inner());
        })
        .map_err(|_| Error::Unavailable)?;
    match rx.recv_timeout(CAPTURE_TIMEOUT) {
        Ok(result) => result,
        Err(_) => Err(Error::Timeout),
    }
}

fn portal_capture_inner() -> Result<Vec<u8>, Error> {
    use zbus::blocking::{Connection, MessageIterator, Proxy};
    use zbus::zvariant::{OwnedObjectPath, OwnedValue, Value};

    let conn = Connection::session().map_err(|_| Error::Unavailable)?;
    // Subscribe before calling: the Response signal is emitted on the request object the
    // call returns, and a fast backend can answer before the call reply reaches us.
    let rule = zbus::MatchRule::builder()
        .msg_type(zbus::message::Type::Signal)
        .sender("org.freedesktop.portal.Desktop")
        .map_err(|_| Error::Unavailable)?
        .interface("org.freedesktop.portal.Request")
        .map_err(|_| Error::Unavailable)?
        .member("Response")
        .map_err(|_| Error::Unavailable)?
        .build();
    let mut responses =
        MessageIterator::for_match_rule(rule, &conn, Some(16)).map_err(|_| Error::Unavailable)?;

    let proxy = Proxy::new(
        &conn,
        "org.freedesktop.portal.Desktop",
        "/org/freedesktop/portal/desktop",
        "org.freedesktop.portal.Screenshot",
    )
    .map_err(|_| Error::Unavailable)?;
    let mut options: HashMap<&str, Value<'_>> = HashMap::new();
    // A plain shot of the whole desktop: no picker, no extra user step.
    options.insert("interactive", Value::from(false));
    options.insert("modal", Value::from(false));
    let request: OwnedObjectPath = proxy
        .call("Screenshot", &("", options))
        .map_err(|_| Error::Unavailable)?;

    for message in responses.by_ref() {
        let Ok(message) = message else {
            return Err(Error::Failed);
        };
        if message.header().path().map(|p| p.as_str()) != Some(request.as_str()) {
            continue;
        }
        let (code, results): (u32, HashMap<String, OwnedValue>) =
            message.body().deserialize().map_err(|_| Error::Failed)?;
        match code {
            0 => {}
            1 => return Err(Error::Denied),
            _ => return Err(Error::Failed),
        }
        let uri = results.get("uri").ok_or(Error::Failed)?;
        let uri = String::try_from(uri.clone()).map_err(|_| Error::Failed)?;
        let path = file_uri_to_path(&uri).ok_or(Error::Failed)?;
        return read_shot(&path);
    }
    Err(Error::Failed)
}

/// Local fallbacks for a desktop without a working portal. Ordered from the most common
/// Wayland tool to X11-only ones; the first one that writes a file wins.
fn commands_capture() -> Result<Vec<u8>, Error> {
    let path = temp_path();
    let deadline = std::time::Instant::now() + Duration::from_secs(8);
    let candidates: &[(&str, &[&str])] = &[
        ("grim", &[]),
        ("gnome-screenshot", &["-f"]),
        ("spectacle", &["-b", "-n", "-f", "-o"]),
        ("import", &["-window", "root"]),
        ("scrot", &["-o"]),
        ("xfce4-screenshooter", &["-f", "-s"]),
    ];
    for (program, prefix) in candidates {
        let left = deadline.saturating_duration_since(std::time::Instant::now());
        if left.is_zero() {
            break;
        }
        let mut cmd = std::process::Command::new(program);
        cmd.args(prefix.iter().map(OsString::from));
        cmd.arg(&path);
        if matches!(
            run(cmd, left.min(Duration::from_secs(5))),
            Ran::Exited(true)
        ) {
            if let Ok(bytes) = read_shot(&path) {
                return Ok(bytes);
            }
        }
        let _ = std::fs::remove_file(&path);
    }
    Err(Error::Unavailable)
}

/// `file:///path` from the portal, percent-encoded for non-ASCII directory names.
fn file_uri_to_path(uri: &str) -> Option<PathBuf> {
    let rest = uri.strip_prefix("file://")?;
    Some(PathBuf::from(percent_decode(rest)?))
}

fn percent_decode(text: &str) -> Option<String> {
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' {
            let hi = hex(*bytes.get(i + 1)?)?;
            let lo = hex(*bytes.get(i + 2)?)?;
            out.push(hi << 4 | lo);
            i += 3;
        } else {
            out.push(bytes[i]);
            i += 1;
        }
    }
    String::from_utf8(out).ok()
}

fn hex(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn portal_file_uri_decodes_non_ascii_paths() {
        let uri = "file:///home/alice/%E5%9B%BE%E7%89%87/Screenshot-4.png";
        assert_eq!(
            file_uri_to_path(uri).unwrap(),
            PathBuf::from("/home/alice/图片/Screenshot-4.png")
        );
        assert_eq!(file_uri_to_path("https://example.com/x.png"), None);
        assert_eq!(file_uri_to_path("file:///bad%zz"), None);
    }
}
