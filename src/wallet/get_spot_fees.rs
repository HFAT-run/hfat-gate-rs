//! The trading fee rates of the account: `GET /api/v4/wallet/fee`.

use hfat_core::http::Method;
use hfat_core::lenient::{decimal_from_str_or_number, option_decimal_from_str_or_number};
use hfat_core::{AuthKind, Endpoint, Transport};
use rust_decimal::Decimal;
use serde::Deserialize;

use crate::query::Query;
use crate::wallet::{self, Wallet};
use crate::{EndpointId, Error, Response};
use hfat_core::lenient::{option_whole_number_from_str_or_number, whole_number_from_str_or_number};

const ENDPOINT: Endpoint<EndpointId> = Endpoint::new(
    EndpointId::Wallet(wallet::EndpointId::GetSpotFees),
    Method::GET,
    "/api/v4/wallet/fee",
    AuthKind::Signed,
);

/// The parameters of [`Wallet::get_spot_fees`].
///
/// A parameter that is not set is not sent. Gate states that the fee settings are usually the same
/// for every currency pair and every settlement currency.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct GetSpotFees {
    currency_pair: Option<String>,
    settle: Option<String>,
}

impl GetSpotFees {
    /// Asks for the fee rates of the account.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Names a currency pair, for example `BTC_USDT`. Gate states that the pair makes the fee
    /// settings more accurate.
    #[must_use]
    pub fn currency_pair(mut self, currency_pair: impl Into<String>) -> Self {
        self.currency_pair = Some(currency_pair.into());
        self
    }

    /// Names the settlement currency of a contract. Gate states that it makes the futures fee
    /// settings more accurate.
    ///
    /// - values: Gate lists `BTC`, `USDT` and `USD`, in upper case.
    /// - verify: a request with `settle=usdt`, in lower case, was answered with HTTP 500 on every
    ///   call (sourced 2026-04-17). The futures section has a fee route of its own,
    ///   `GET /api/v4/futures/{settle}/fee`.
    #[must_use]
    pub fn settle(mut self, settle: impl Into<String>) -> Self {
        self.settle = Some(settle.into());
        self
    }

    fn query(&self) -> Query {
        let mut query = Query::new();
        query.push_option("currency_pair", self.currency_pair.as_ref());
        query.push_option("settle", self.settle.as_ref());
        query
    }
}

/// The fee rates of the account, the answer of [`Wallet::get_spot_fees`].
///
/// Every value except `user_id`, `gt_discount`, `point_type`, `debit_fee`, `rpi_mm` and
/// `future_rpi_mm` is a rate, and Gate writes each rate as decimal text.
///
/// verify: the field names are those of the vendor's model `TradeFee`, the response table of the
/// operation that returns the personal trading fee rates on the vendor's page
/// <https://www.gate.com/docs/developers/apiv4/en/>, the wallet section. Gate marks `user_id`,
/// `taker_fee`, `maker_fee` and `gt_discount` as required.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(any(test, feature = "deny-unknown-fields"), serde(deny_unknown_fields))]
#[non_exhaustive]
pub struct TradeFee {
    /// The user id of the account.
    #[serde(deserialize_with = "whole_number_from_str_or_number")]
    pub user_id: u64,
    /// Gate's "spot taker fee rate".
    #[serde(deserialize_with = "decimal_from_str_or_number")]
    pub taker_fee: Decimal,
    /// Gate's "spot maker fee rate".
    #[serde(deserialize_with = "decimal_from_str_or_number")]
    pub maker_fee: Decimal,
    /// Whether GT deduction is enabled for the account. Gate's text: "Whether GT deduction
    /// discount is enabled".
    pub gt_discount: bool,
    /// Gate's "Taker fee rate if using GT deduction. It will be 0 if GT deduction is disabled".
    ///
    /// It is a rate. The spot order and trade objects carry a field of the same name that is an
    /// amount of GT.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub gt_taker_fee: Option<Decimal>,
    /// Gate's "Maker fee rate with GT deduction. Returns 0 if GT deduction is disabled".
    ///
    /// It is a rate. The spot order and trade objects carry a field of the same name that is an
    /// amount of GT.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub gt_maker_fee: Option<Decimal>,
    /// Gate's "Loan fee rate of margin lending".
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub loan_fee: Option<Decimal>,
    /// A value that Gate's response table lists without a description. Gate writes it as text,
    /// for example `"1"`.
    pub point_type: Option<String>,
    /// The deduction under which the account is charged.
    ///
    /// - values: Gate lists `1` for GT deduction, `2` for point card deduction and `3` for VIP
    ///   rates.
    #[serde(default, deserialize_with = "option_whole_number_from_str_or_number")]
    pub debit_fee: Option<u64>,
    /// Gate's "Perpetual contract taker fee rate".
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub futures_taker_fee: Option<Decimal>,
    /// Gate's "Perpetual contract maker fee rate".
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub futures_maker_fee: Option<Decimal>,
    /// Gate's "spot RPI MM maker fee rate".
    ///
    /// none: Gate sends an empty text when the account has no such rate, and the empty text
    /// reads as `None`.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub rpi_maker_fee: Option<Decimal>,
    /// Gate's "contract RPI MM maker fee rate".
    ///
    /// none: Gate sends an empty text when the account has no such rate, and the empty text
    /// reads as `None`.
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub futures_rpi_maker_fee: Option<Decimal>,
    /// Gate's "Delivery contract taker fee rate".
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub delivery_taker_fee: Option<Decimal>,
    /// Gate's "Delivery contract maker fee rate".
    #[serde(default, deserialize_with = "option_decimal_from_str_or_number")]
    pub delivery_maker_fee: Option<Decimal>,
    /// Gate's "RPI MM Level" of the spot market.
    #[serde(default, deserialize_with = "option_whole_number_from_str_or_number")]
    pub rpi_mm: Option<u64>,
    /// A value that Gate's response table does not list. Recorded answers carried it as a whole
    /// number beside `rpi_mm` (sourced 2026-10-28), and Gate does not state its meaning.
    #[serde(default, deserialize_with = "option_whole_number_from_str_or_number")]
    pub future_rpi_mm: Option<u64>,
}

impl<T: Transport<EndpointId>> Wallet<'_, T> {
    /// Returns the personal fee rates of the account: the spot rates, the GT deduction rates, the
    /// perpetual and delivery contract rates and the margin lending rate.
    ///
    /// Gate states the rates of the account. It does not state which of them a given fill is
    /// charged.
    ///
    /// - request: `GET /api/v4/wallet/fee`, with the parameters of [`GetSpotFees`] in the query.
    /// - rate limit: Gate publishes no weight. Its frequency limit rule allows 200 requests per
    ///   10 seconds per account on each wallet endpoint that it does not name, and
    ///   [`RateLimits`](crate::RateLimits) carries what the answer reports.
    /// - security: signed, with the headers `KEY`, `SIGN` and `Timestamp`.
    /// - vendor page: <https://www.gate.com/docs/developers/apiv4/en/>, the wallet section, the
    ///   operation that returns the personal trading fee rates.
    ///
    /// # Errors
    ///
    /// - [`Error::Sign`](hfat_core::Error::Sign): the client holds no credentials, and nothing
    ///   was sent.
    /// - [`Error`]: [`Error::outcome`](hfat_core::Error::outcome) says whether the request can
    ///   have reached Gate.
    pub async fn get_spot_fees(&self, request: GetSpotFees) -> Result<Response<TradeFee>, Error> {
        self.call(&ENDPOINT, ENDPOINT.path_template, request.query())
            .await
    }
}

#[cfg(all(test, feature = "hmac"))]
mod tests {
    use rust_decimal::Decimal;

    use super::GetSpotFees;
    use crate::test_support::signed::{Signature, assert_signed_get, signing_client};
    use crate::test_support::{Answer, MockTransport};

    /// The answer is built from the response table of Gate's documentation, so its values are
    /// test data. The signed canary replaces it with a recorded answer. It carries the empty text that Gate sends for an
    /// unset RPI rate, and the two RPI levels as bare whole numbers.
    #[tokio::test]
    async fn a_signed_request_has_the_expected_uri_and_the_answer_decodes_into_exact_values() {
        let transport = MockTransport::replying(Answer::json(
            include_str!("../../tests/fixtures/wallet/constructed/get_spot_fees.json"),
            &[],
        ));

        let answer = signing_client(transport.clone())
            .wallet()
            .get_spot_fees(GetSpotFees::new().currency_pair("BTC_USDT").settle("USDT"))
            .await
            .unwrap();

        assert_signed_get(
            &transport.only_request(),
            "https://api.gateio.ws/api/v4/wallet/fee?currency_pair=BTC_USDT&settle=USDT",
            Signature::Masked,
        );
        let fee = answer.data;
        assert_eq!(fee.user_id, 10_001);
        assert_eq!(fee.taker_fee, Decimal::new(2, 3));
        assert!(fee.gt_discount);
        assert_eq!(fee.gt_taker_fee, Some(Decimal::new(15, 4)));
        assert_eq!(fee.point_type.as_deref(), Some("1"));
        assert_eq!(fee.debit_fee, Some(2));
        assert_eq!(fee.futures_maker_fee, Some(Decimal::new(-1, 4)));
        assert_eq!(fee.rpi_maker_fee, None);
        assert_eq!(fee.futures_rpi_maker_fee, Some(Decimal::new(-5, 5)));
        assert_eq!(fee.delivery_taker_fee, Some(Decimal::new(3, 4)));
        assert_eq!(fee.rpi_mm, Some(0));
        assert_eq!(fee.future_rpi_mm, Some(1));
    }
}
