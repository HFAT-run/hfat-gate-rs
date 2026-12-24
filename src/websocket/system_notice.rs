//! [`SystemNotice`], the content of a message of `futures.system` and of `spot.system`.

use hfat_core::unknown_token_enum;
use hfat_core::ws::Field;
use serde::Deserialize;

/// A message of Gate about the connection. It arrives without a subscription.
///
/// After [`SystemNoticeType::Upgrade`] Gate closes the connection soon and asks the program to open
/// a new one.
///
/// verify: the fields are those of the vendor's table
/// <https://www.gate.com/docs/developers/futures/ws/en/#service-upgrade-notification> and of the
/// channel `spot.system` on <https://www.gate.com/docs/developers/apiv4/ws/en/>.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(any(test, feature = "deny-unknown-fields"), serde(deny_unknown_fields))]
#[non_exhaustive]
pub struct SystemNotice {
    /// The kind of the message.
    pub r#type: Field<SystemNoticeType>,
    /// The message in Gate's words.
    pub msg: Field<String>,
    /// Extra data. Gate does not state what it holds.
    pub data: Option<serde_json::Value>,
}

unknown_token_enum! {
    /// The kind of a [`SystemNotice`].
    ///
    /// verify: the examples of the vendor's page <https://www.gate.com/docs/developers/futures/ws/en/>
    /// for the channel `futures.system`.
    pub enum SystemNoticeType {
        /// Gate closes the connection soon for an upgrade of the service.
        Upgrade = "upgrade",
        /// The address of the connection names a version of the SBE format (Simple Binary Encoding)
        /// that does not exist, and Gate uses the latest one.
        InvalidSbeSchemaId = "invalid_sbe_schema_id",
        /// The address of the connection names an old version of the SBE format, which Gate still
        /// uses.
        OutdatedSbeSchemaId = "outdated_sbe_schema_id",
    }
}
