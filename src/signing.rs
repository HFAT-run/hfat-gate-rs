//! How Gate wants a signature written.
//!
//! The signed text has five lines: the method, the path, the query exactly as the request sends
//! it, the SHA-512 of the body as lowercase hexadecimal, and the timestamp in seconds. The
//! signature is HMAC with SHA-512 over that text, as lowercase hexadecimal.
//!
//! Vendor page: <https://www.gate.com/docs/developers/apiv4/en/#apiv4-signed-request-requirements>

use hfat_core::{Credentials, KeyKind, SignError, sha512_hex};

/// Signs one request and returns the value of the `SIGN` header.
///
/// `path` starts with `/api/v4/` and has no query. `query` is the text after the `?`, empty when
/// the request has none. `body` is the exact bytes that the request sends, empty when it has none.
///
/// # Errors
///
/// [`SignError`]: the key is not an HMAC key with SHA-512, or it cannot sign. The check precedes the
/// signing, so a refused key signs nothing.
pub(crate) fn signature(
    credentials: &Credentials,
    method: &str,
    path: &str,
    query: &str,
    body: &[u8],
    timestamp: u64,
) -> Result<String, SignError> {
    check_key_kind(credentials)?;
    let body_hash = sha512_hex(body);
    let signed_text = format!("{method}\n{path}\n{query}\n{body_hash}\n{timestamp}");
    Ok(credentials.sign(signed_text.as_bytes())?.to_hex())
}

/// Signs one WebSocket request and returns the value of `auth.SIGN`.
///
/// The signed text is `channel=<channel>&event=<event>&time=<time>`, where `time` is the one that
/// the request carries, in seconds.
///
/// Vendor page: <https://www.gate.com/docs/developers/futures/ws/en/#authentication>
///
/// # Errors
///
/// As for [`signature`].
#[cfg(all(feature = "ws", any(feature = "spot", feature = "futures")))]
pub(crate) fn websocket_signature(
    credentials: &Credentials,
    channel: &str,
    event: &str,
    time: u64,
) -> Result<String, SignError> {
    check_key_kind(credentials)?;
    let signed_text = format!("channel={channel}&event={event}&time={time}");
    Ok(credentials.sign(signed_text.as_bytes())?.to_hex())
}

fn check_key_kind(credentials: &Credentials) -> Result<(), SignError> {
    let kind = credentials.key_kind();
    if kind == KeyKind::HmacSha512 {
        return Ok(());
    }
    Err(SignError::new(format!(
        "Gate signs with HMAC and SHA-512 only, so a key of the type {kind:?} cannot sign a Gate \
         request. Build the credentials with Credentials::hmac_sha512"
    )))
}
