//! The value sets of the margin answers. Each enum keeps a value that this release does not name
//! as `Unknown` with the text that Gate sent, so a new value never fails an answer.
//!
//! Vendor page: <https://www.gate.com/docs/developers/apiv4/en/>, the response tables of the
//! margin section.

hfat_core::unknown_token_enum! {
    /// The type of an isolated margin account, in `account_type` of a
    /// [`MarginAccount`](super::MarginAccount).
    ///
    /// - values: Gate lists `mmr` and `inactive`. Gate's changelog of version 4.106 records that
    ///   the former value `risk` left this list, and an answer that still carries it reads as
    ///   `Unknown`.
    pub enum MarginAccountType {
        /// Gate's "maintenance margin rate account".
        Mmr = "mmr",
        /// Gate's "market not activated".
        Inactive = "inactive",
    }
}
