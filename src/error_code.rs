//! The codes of the envelope `{"code": ..., "message": ..., "data": ..., "timestamp": ...}`, and
//! what each says about the fate of the request.
//!
//! The trail orders of the futures section answer with this envelope, and not with the
//! `{"label": ..., "message": ...}` body of the rest of API v4. Gate states only that the code `0`
//! means success, and it documents no other code and no failure body for these routes.

use hfat_core::Outcome;

hfat_core::unknown_code_enum! {
    /// A `code` other than `0` in the envelope of the trail order routes.
    ///
    /// Gate states only "Status code, 0 means success" and publishes no other code, so the
    /// variants are the codes that answers of these routes carried. A code that this release does
    /// not name arrives as [`ErrorCode::Unknown`] with its number.
    ///
    /// verify: Gate's documentation of the trail order routes of the futures section
    /// (<https://www.gate.com/docs/developers/apiv4/en/#futures>) describes `code` and lists no
    /// value but `0`.
    pub enum ErrorCode {
        /// `-1`. Gate gives the code no meaning, and the `message` says why the request failed.
        ///
        /// Answers with HTTP 200 carried it on the second stop of a trail order that was already
        /// stopped, with the message "Failed to terminate", and on the creation of a reduce-only
        /// trail order without an open position, with the message "Reducing or closing is not
        /// allowed as there is no corresponding open position." (sourced 2026-10-30).
        Code1 = -1,
    }
}

impl ErrorCode {
    /// Whether the request could have taken effect.
    ///
    /// - [`Outcome::Unknown`]: every code. Gate states no meaning for any code but `0`, and one
    ///   code carries several messages, so a code alone does not prove that nothing changed.
    ///
    /// invariant: the match names every variant and has no wildcard, so a code that a later
    /// release names does not compile until its outcome is chosen.
    pub(crate) fn outcome(self) -> Outcome {
        match self {
            Self::Code1 | Self::Unknown(_) => Outcome::Unknown,
        }
    }

    /// What the caller can do about this code.
    ///
    /// invariant: the match names every variant and has no wildcard, as in
    /// [`outcome`](Self::outcome).
    pub(crate) fn hint(self) -> &'static str {
        match self {
            Self::Code1 | Self::Unknown(_) => {
                "Gate states no meaning for this code, and the message says why the request \
                 failed. Read the trail order with get_futures_trail_order_detail or \
                 list_futures_trail_orders before you send again."
            }
        }
    }
}
