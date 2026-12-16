//! Targets without a screen-capture backend (phones/tablets) fail closed.

use super::super::*;

pub fn capture() -> Result<Vec<u8>, Error> {
    Err(Error::Unsupported)
}
