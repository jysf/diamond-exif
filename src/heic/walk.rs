//! The HEIC walk (SPEC-060, DEC-025). RED STUB: every input is "not ISOBMFF".

use super::Heic;
use crate::error::Error;

pub(super) fn parse(data: &[u8]) -> Result<Heic<'_>, Error> {
    let mark = data
        .get(4..8)
        .and_then(|b| <[u8; 4]>::try_from(b).ok())
        .unwrap_or([0; 4]);
    Err(Error::NotIsobmff { mark })
}
