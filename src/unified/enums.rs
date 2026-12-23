//! The value sets of the unified account answers. Each enum keeps a value that this release does
//! not name as `Unknown` with the text that Gate sent, so a new value never fails an answer.
//!
//! Vendor page: <https://www.gate.com/docs/developers/apiv4/en/#unified-account>, the response
//! tables of the unified account section.

hfat_core::unknown_token_enum! {
    /// The mode of the account, in `mode` of a [`UnifiedModeSet`](super::UnifiedModeSet) and of a
    /// [`UnifiedAccount`](super::UnifiedAccount).
    ///
    /// values: `classic`, `multi_currency`, `portfolio`, `single_currency`.
    pub enum UnifiedMode {
        /// Gate's "Classic account mode".
        Classic = "classic",
        /// Gate's "Multi-currency margin mode", which Gate also calls cross-currency margin mode.
        MultiCurrency = "multi_currency",
        /// Gate's "Portfolio margin mode".
        Portfolio = "portfolio",
        /// Gate's "Single-currency margin mode".
        SingleCurrency = "single_currency",
    }
}
