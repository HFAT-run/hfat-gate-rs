//! [`AdlWarning`], the data of `futures.adl_warning`.

use hfat_core::ws::Field;
use serde::Deserialize;

use crate::futures::enums::AdlRiskState;

/// The auto-deleveraging risk of one contract market, on
/// [`Channel::AdlWarning`](super::Channel::AdlWarning).
///
/// - before the acknowledgement: Gate sends the state of each contract of the subscription that is
///   not [`Normal`](AdlRiskState::Normal), with [`PushEvent::All`](super::PushEvent::All). A
///   contract without such a message is normal at the acknowledgement.
/// - later: Gate repeats `warning` and `adl_risk` every second and sends the return to `normal` once.
///
/// The state belongs to the market and not to a position or an account.
///
/// verify: the fields are those of the vendor's table
/// <https://www.gate.com/docs/developers/futures/ws/en/#adl-risk-warning-notification>.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(any(test, feature = "deny-unknown-fields"), serde(deny_unknown_fields))]
#[non_exhaustive]
pub struct AdlWarning {
    /// The contract, for example `BTC_USDT`.
    pub contract: String,
    /// The risk state. The message says nothing without it, so it is not a [`Field`].
    pub state: AdlRiskState,
    /// The settlement currency in lowercase, for example `usdt`.
    pub settle: Field<String>,
    /// The time at which Gate calculated the state.
    ///
    /// - unit: milliseconds since 1970-01-01 UTC.
    pub update_time: Field<u64>,
}
