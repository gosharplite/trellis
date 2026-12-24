//! `trellis bg` and the connection to the running trellis.

use std::ffi::OsString;

use crate::Refusal;

pub fn request(_command: Vec<OsString>) -> Result<(), Refusal> {
    Ok(())
}
