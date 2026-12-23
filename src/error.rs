//! The error that every call returns, and the two bodies in which Gate explains a refusal.
//!
//! Gate has two refusal bodies. API v4 refuses with `{"label": "...", "message": "..."}`
//! (<https://www.gate.com/docs/developers/apiv4/en/#error-handling>), and states a success as a
//! 2xx answer whose body has no `label`, so the client reads a body with a `label` as
//! [`ApiError::Label`] whatever the status. The trail orders of the futures section answer with the
//! envelope `{"code": ..., "message": ..., "data": ..., "timestamp": ...}`, where `code` `0` is the
//! success, and the client reads any other `code` as [`ApiError::Code`].

use std::fmt;

use hfat_core::http::StatusCode;
use hfat_core::{Outcome, VendorError};
use serde::Deserialize;

use crate::{ErrorCode, Label, RateLimits};

/// The error of a call.
pub type Error = hfat_core::Error<ApiError, RateLimits>;

/// The body in which Gate explains why it refused a request.
///
/// verify: the vendor's error page shows the JSON shape of [`ApiError::Label`] and lists the
/// labels. The trail order routes of the futures section document only the code `0` of the
/// envelope of [`ApiError::Code`].
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum ApiError {
    /// The error body of API v4, `{"label": "...", "message": "..."}`.
    #[non_exhaustive]
    Label {
        /// The label. [`Label::as_str`] gives the text that Gate sent.
        label: Label,
        /// The message that Gate sent.
        ///
        /// - none: Gate sent no `message`. Some labels come without one, for example
        ///   `CONTRACT_NOT_FOUND`.
        message: Option<String>,
    },
    /// The envelope of a trail order route with a `code` other than `0`, for example
    /// `{"code": -1, "message": "Failed to terminate", "timestamp": 1761314123000}`.
    #[non_exhaustive]
    Code {
        /// The code.
        code: ErrorCode,
        /// The message that Gate sent.
        ///
        /// - none: Gate sent no `message`.
        message: Option<String>,
    },
}

impl ApiError {
    /// An error body with a label, for a [`Transport`](hfat_core::Transport) or a test that builds
    /// one.
    #[must_use]
    pub fn from_label(label: Label, message: Option<String>) -> Self {
        Self::Label { label, message }
    }

    /// An envelope with a code other than `0`, for a [`Transport`](hfat_core::Transport) or a test
    /// that builds one.
    #[must_use]
    pub fn from_code(code: ErrorCode, message: Option<String>) -> Self {
        Self::Code { code, message }
    }

    /// The label, when the body is [`ApiError::Label`].
    #[must_use]
    pub fn label(&self) -> Option<&Label> {
        match self {
            Self::Label { label, .. } => Some(label),
            Self::Code { .. } => None,
        }
    }

    /// The message that Gate sent, from either body.
    #[must_use]
    pub fn message(&self) -> Option<&str> {
        match self {
            Self::Label { message, .. } | Self::Code { message, .. } => message.as_deref(),
        }
    }
}

impl fmt::Display for ApiError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Label { label, .. } => write!(formatter, "{label}")?,
            Self::Code { code, .. } => write!(formatter, "code {code}")?,
        }
        match self.message() {
            Some(message) => write!(formatter, ": {message}"),
            None => Ok(()),
        }
    }
}

impl std::error::Error for ApiError {}

impl VendorError for ApiError {
    fn outcome(&self, _status: StatusCode) -> Outcome {
        match self {
            Self::Label { label, .. } => label.outcome(),
            Self::Code { code, .. } => code.outcome(),
        }
    }

    fn hint(&self) -> Option<&str> {
        match self {
            Self::Label { label, .. } => label.hint(),
            Self::Code { code, .. } => Some(code.hint()),
        }
    }
}

/// The two keys of the error body of API v4. Any other key is ignored, because an error body is
/// not a response that the canary checks.
#[derive(Deserialize)]
pub(crate) struct LabelBody {
    label: Label,
    message: Option<String>,
}

impl From<LabelBody> for ApiError {
    fn from(body: LabelBody) -> Self {
        Self::Label {
            label: body.label,
            message: body.message,
        }
    }
}
