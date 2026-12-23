//! The value sets of the account answers. Each enum keeps a number that this release does not
//! name as `Unknown`, so a new value never fails an answer.
//!
//! Vendor page: <https://www.gate.com/docs/developers/apiv4/en/>, the response tables of the
//! account section.

hfat_core::unknown_code_enum! {
    /// The mode of the API key, in `mode` of the `key` of an
    /// [`AccountDetail`](super::AccountDetail), and in `mode` of an
    /// [`AccountKeyInfo`](super::AccountKeyInfo) and of its `key` object.
    ///
    /// - values: Gate lists `1` classic mode and `2` legacy unified mode. Gate writes the number
    ///   bare, and the enum reads only a JSON integer.
    pub enum KeyMode {
        /// Gate's "Classic mode".
        Classic = 1,
        /// Gate's "Legacy unified mode".
        LegacyUnified = 2,
    }
}

hfat_core::unknown_code_enum! {
    /// The status of an API key, in `state` of an [`AccountKeyInfo`](super::AccountKeyInfo).
    ///
    /// - values: Gate lists `1` normal, `2` locked and `3` frozen. Gate writes the number bare,
    ///   and the enum reads only a JSON integer.
    pub enum KeyState {
        /// Gate's "Normal".
        Normal = 1,
        /// Gate's "Locked".
        Locked = 2,
        /// Gate's "Frozen". Gate adds "can only be modified".
        Frozen = 3,
    }
}

hfat_core::unknown_token_enum! {
    /// The permission function name of an API key, in `name` of a
    /// [`KeyPermission`](super::KeyPermission).
    ///
    /// - values: `wallet`, `spot`, `futures`, `delivery`, `earn`, `custody`, `options`, `account`,
    ///   `loan`, `margin`, `unified`, `copy`, `pilot`, `otc`, `alpha`, `crossx`, `tradfi_spot`,
    ///   `cfd`, `cfd_copy`, `stock_copy`, `sub_accounts`. A live answer also carried `rebate`
    ///   (sourced 2026-10-30), which Gate's table does not list.
    pub enum KeyPermissionName {
        /// Gate's "wallet".
        Wallet = "wallet",
        /// Gate's "spot/margin".
        Spot = "spot",
        /// Gate's "perpetual contract".
        Futures = "futures",
        /// Gate's "delivery contract".
        Delivery = "delivery",
        /// Gate's "earn".
        Earn = "earn",
        /// Gate's "custody".
        Custody = "custody",
        /// Gate's "options".
        Options = "options",
        /// Gate's "account information".
        Account = "account",
        /// Gate's "lending".
        Loan = "loan",
        /// Gate's "margin".
        Margin = "margin",
        /// Gate's "unified account".
        Unified = "unified",
        /// Gate's "copy trading".
        Copy = "copy",
        /// Gate's "pilot".
        Pilot = "pilot",
        /// Gate's "otc".
        Otc = "otc",
        /// Gate's "alpha".
        Alpha = "alpha",
        /// Gate's "cross-exchange".
        Crossx = "crossx",
        /// Gate's "stocks".
        TradfiSpot = "tradfi_spot",
        /// Gate's "CFD".
        Cfd = "cfd",
        /// Gate's "CFD lead trading".
        CfdCopy = "cfd_copy",
        /// Gate's "stock lead trading".
        StockCopy = "stock_copy",
        /// Gate's "sub-accounts".
        SubAccounts = "sub_accounts",
        /// A group that Gate's table does not list and does not gloss. A live answer carried
        /// it (sourced 2026-10-30).
        Rebate = "rebate",
    }
}

hfat_core::unknown_code_enum! {
    /// The copy trading role of the user, in `copy_trading_role` of an
    /// [`AccountDetail`](super::AccountDetail).
    ///
    /// - values: Gate lists `0` normal user, `1` copy trading leader, `2` copy trading follower
    ///   and `3` both. Gate writes the number bare, and the enum reads only a JSON integer.
    pub enum CopyTradingRole {
        /// Gate's "Normal user".
        NormalUser = 0,
        /// Gate's "Copy trading leader".
        Leader = 1,
        /// Gate's "Copy trading follower".
        Follower = 2,
        /// Gate's "Both leader and follower".
        LeaderAndFollower = 3,
    }
}
