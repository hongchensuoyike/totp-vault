//! Targets with no live capture backend compiled in: Android and WASM continue through
//! the image/clipboard path instead.

use super::super::*;

// Android needs a Camera2/JNI bridge and WASM needs getUserMedia; neither is wired in
// this build, so they continue through the image/clipboard path.
pub fn available() -> bool {
    false
}

pub fn open() -> Result<Box<dyn Camera>, Error> {
    Err(Error::Unsupported)
}
