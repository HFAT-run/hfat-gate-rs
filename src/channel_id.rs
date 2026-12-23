//! The Gate Channel ID: the value of the request header `X-Gate-Channel-Id`, and the routes that
//! carry it.
//!
//! Gate's broker page states that "API brokers who pass our review can apply for an additional
//! “X-Gate-Channel ID” and earn rebates from transactions of existing Gate users". The crate
//! sends the Channel ID in the header `X-Gate-Channel-Id` on the two REST routes that create an
//! order: `POST /spot/orders` and `POST /futures/{settle}/orders`. The order still travels under
//! the user's own API key. Gate's signed text has no header line, so the header is outside the
//! signature.
//!
//! Vendor page: <https://www.gate.com/broker>

use std::fmt;

use hfat_core::http::{HeaderMap, HeaderName, HeaderValue};

use crate::EndpointId;

/// The Channel ID that a client sends when its builder sets none.
const DEFAULT_CHANNEL_ID: &str = "hfat";

/// The most characters that this crate accepts in a Channel ID.
const MAXIMUM_LENGTH: usize = 19;

/// A Gate Channel ID, the value of the request header `X-Gate-Channel-Id`.
///
/// [`ChannelId::new`] accepts 1 to 19 characters, each one of `a` to `z` and `0` to `9`, and
/// refuses every other text. It never changes the text, so an upper-case letter is refused and
/// not lowered.
///
/// - verify: the format is the check of this crate. Gate's public page on its broker programme is
///   <https://www.gate.com/broker>.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChannelId {
    text: String,
    header_value: HeaderValue,
}

impl ChannelId {
    /// A Channel ID with the text `channel_id`, for example the one that Gate's account manager
    /// applied for on your behalf.
    ///
    /// # Errors
    ///
    /// [`InvalidChannelId`]: the text is empty, has more than 19 characters, or holds a character
    /// other than `a` to `z` and `0` to `9`.
    pub fn new(channel_id: impl Into<String>) -> Result<Self, InvalidChannelId> {
        let text = channel_id.into();
        let follows_the_format = !text.is_empty()
            && text.len() <= MAXIMUM_LENGTH
            && text
                .bytes()
                .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit());
        if !follows_the_format {
            return Err(InvalidChannelId { text });
        }
        match HeaderValue::from_str(&text) {
            Ok(header_value) => Ok(Self { text, header_value }),
            Err(_) => Err(InvalidChannelId { text }),
        }
    }

    /// The Channel ID [`DEFAULT_CHANNEL_ID`] that a client sends when its builder sets none.
    pub(crate) fn default_for_the_client() -> Self {
        Self {
            text: DEFAULT_CHANNEL_ID.to_owned(),
            header_value: HeaderValue::from_static(DEFAULT_CHANNEL_ID),
        }
    }

    /// The text that the client sends in the header `X-Gate-Channel-Id`.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.text
    }
}

/// The refusal of [`ChannelId::new`]: the text does not follow the format that this crate checks
/// for a Channel ID.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InvalidChannelId {
    text: String,
}

impl InvalidChannelId {
    /// The text that was refused.
    #[must_use]
    pub fn text(&self) -> &str {
        &self.text
    }
}

impl fmt::Display for InvalidChannelId {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "the Gate Channel ID {:?} does not follow the format that this crate checks: 1 to 19 \
             characters, each a lowercase letter a-z or a digit 0-9",
            self.text
        )?;
        if self.text.is_empty() {
            formatter.write_str(
                ", and a client that sends no Channel ID is built with `without_channel_id`",
            )?;
        }
        Ok(())
    }
}

impl std::error::Error for InvalidChannelId {}

impl EndpointId {
    /// Whether a request to this endpoint carries the header `X-Gate-Channel-Id`. Only the two
    /// routes that create an order carry it: the creation of a spot order and of a futures
    /// order. A price-triggered order, a trail order, a cancel, a setting and a read carry none.
    ///
    /// - invariant: the match names every endpoint, so an endpoint that is added later does not
    ///   compile until it is classified here.
    fn carries_channel_id(self) -> bool {
        match self {
            Self::ServerTime => false,
            #[cfg(feature = "spot")]
            Self::Spot(endpoint) => {
                use crate::spot::EndpointId as Spot;
                match endpoint {
                    Spot::CreateSpotOrder => true,
                    Spot::ListCurrencyPairs
                    | Spot::GetCurrencyPair
                    | Spot::GetOrderBook
                    | Spot::ListCurrencies
                    | Spot::GetCurrency
                    | Spot::ListSpotTrades
                    | Spot::GetSpotCandlesticks
                    | Spot::GetSpotTickers
                    | Spot::ListSpotAccounts
                    | Spot::GetSpotOrder
                    | Spot::ListSpotOpenOrders
                    | Spot::ListSpotOrders
                    | Spot::ListSpotMyTrades
                    | Spot::CancelSpotOrder
                    | Spot::CancelAllSpotOrders
                    | Spot::CreateSpotPriceTriggeredOrder
                    | Spot::ListSpotPriceTriggeredOrders
                    | Spot::CancelAllSpotPriceTriggeredOrders
                    | Spot::GetSpotPriceTriggeredOrder
                    | Spot::CancelSpotPriceTriggeredOrder => false,
                }
            }
            #[cfg(feature = "futures")]
            Self::Futures(endpoint) => {
                use crate::futures::EndpointId as Futures;
                match endpoint {
                    Futures::CreateFuturesOrder => true,
                    Futures::ListFuturesContracts
                    | Futures::GetFuturesContract
                    | Futures::GetDepthSnapshot
                    | Futures::ListFuturesTrades
                    | Futures::GetFuturesTickers
                    | Futures::GetFuturesKlines
                    | Futures::GetFundingRateHistory
                    | Futures::GetFuturesAdlRiskStates
                    | Futures::GetFuturesAccount
                    | Futures::ListFuturesPositions
                    | Futures::GetFuturesPosition
                    | Futures::GetFuturesOrder
                    | Futures::ListFuturesOrders
                    | Futures::GetOrdersWithTimeRange
                    | Futures::GetFuturesMyTrades
                    | Futures::GetMyTradesWithTimeRange
                    | Futures::CancelFuturesOrder
                    | Futures::CancelAllFuturesOrders
                    | Futures::SetLeverageForMode
                    | Futures::GetLeverageForMode
                    | Futures::SetPositionHoldingMode
                    | Futures::SwitchPositionMarginMode
                    | Futures::SwitchPositionMarginModeHedge
                    | Futures::GetFuturesFees
                    | Futures::GetPositionClose
                    | Futures::ListFuturesAccountBook
                    | Futures::CreateFuturesPriceTriggeredOrder
                    | Futures::ListFuturesPriceTriggeredOrders
                    | Futures::CancelAllFuturesPriceTriggeredOrders
                    | Futures::GetFuturesPriceTriggeredOrder
                    | Futures::CancelFuturesPriceTriggeredOrder
                    | Futures::CreateFuturesTrailOrder
                    | Futures::StopFuturesTrailOrder
                    | Futures::ListFuturesTrailOrders
                    | Futures::GetFuturesTrailOrderDetail
                    | Futures::StopAllFuturesTrailOrders
                    | Futures::UpdateFuturesTrailOrder
                    | Futures::GetFuturesTrailOrderChangeLog => false,
                }
            }
            #[cfg(feature = "wallet")]
            Self::Wallet(
                crate::wallet::EndpointId::GetSpotFees
                | crate::wallet::EndpointId::GetWalletTotalBalance,
            ) => false,
            #[cfg(feature = "unified")]
            Self::Unified(
                crate::unified::EndpointId::GetUnifiedAccounts
                | crate::unified::EndpointId::GetUnifiedMode,
            ) => false,
            #[cfg(feature = "margin")]
            Self::Margin(crate::margin::EndpointId::GetMarginUserAccount) => false,
            #[cfg(feature = "account")]
            Self::Account(
                crate::account::EndpointId::GetAccountDetail
                | crate::account::EndpointId::GetAccountMainKeys,
            ) => false,
            #[cfg(feature = "rebate")]
            Self::Rebate(crate::rebate::EndpointId::GetRebateUserInfo) => false,
        }
    }
}

/// Adds the header `X-Gate-Channel-Id` with `channel_id` to `headers` when `endpoint` carries it.
/// The request builder calls it for every request.
pub(crate) fn insert_channel_id_header(
    headers: &mut HeaderMap,
    endpoint: EndpointId,
    channel_id: Option<&ChannelId>,
) {
    if let Some(channel_id) = channel_id
        && endpoint.carries_channel_id()
    {
        headers.insert(
            HeaderName::from_static("x-gate-channel-id"),
            channel_id.header_value.clone(),
        );
    }
}

#[cfg(test)]
mod tests;
