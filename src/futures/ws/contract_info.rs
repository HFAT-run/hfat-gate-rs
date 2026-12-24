//! [`ContractInfo`], the data of `futures.contract_info`.

use hfat_core::ws::Field;
use rust_decimal::Decimal;
use serde::Deserialize;

/// The precision and the risk limits of one contract, on
/// [`Channel::ContractInfo`](super::Channel::ContractInfo).
///
/// - [`PushEvent::All`](super::PushEvent::All): the state at the subscription. Gate sends it only
///   for a contract whose state it holds in its cache.
/// - [`PushEvent::Update`](super::PushEvent::Update): the state after a change.
///
/// verify: the fields are those of the vendor's table
/// <https://www.gate.com/docs/developers/futures/ws/en/#contract-info-notification>.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(any(test, feature = "deny-unknown-fields"), serde(deny_unknown_fields))]
#[non_exhaustive]
pub struct ContractInfo {
    /// The contract, for example `BTC_USDT`.
    pub contract: String,
    /// The amount of the base currency that one contract represents.
    pub quanto_multiplier: Field<Decimal>,
    /// The smallest step of an order price.
    pub order_price_round: Field<Decimal>,
    /// The smallest step of the mark price.
    pub mark_price_round: Field<Decimal>,
    /// The tiers of the risk limit. A value that is not a list of objects fails the message.
    ///
    /// - none: Gate states that it can leave the tiers out when only the precision changed.
    pub risk_limit_tiers: Option<Vec<ContractRiskLimitTier>>,
}

/// One tier of the risk limit of a [`ContractInfo`].
///
/// - unit: a rate is a fraction, so `0.04` is 4 %.
///
/// verify: the fields are those of the second table of the section that [`ContractInfo`] names.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(any(test, feature = "deny-unknown-fields"), serde(deny_unknown_fields))]
#[non_exhaustive]
pub struct ContractRiskLimitTier {
    /// The number of the tier, from 1.
    pub tier: Field<u64>,
    /// The risk limit.
    pub risk_limit: Field<Decimal>,
    /// The initial margin rate.
    pub initial_rate: Field<Decimal>,
    /// The maintenance margin rate.
    pub maintenance_rate: Field<Decimal>,
    /// The highest leverage.
    pub leverage_max: Field<Decimal>,
    /// The contract.
    ///
    /// - none: a recorded message lacks the key (sourced 2026-12-23), and
    ///   [`ContractInfo::contract`] names the contract.
    pub contract: Field<String>,
    /// The deduction from the maintenance margin.
    pub deduction: Field<Decimal>,
}
