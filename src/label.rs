//! The error labels of Gate, and what each says about the fate of the request.
//!
//! Gate answers a refusal with a JSON object `{"label": "INVALID_PARAM_VALUE", "message": "..."}`
//! and publishes one list of labels for all its products
//! (<https://www.gate.com/docs/developers/apiv4/en/#label-list>). Its sections on RPI liquidity
//! access name further labels. The `message` can be absent. A label that [`Label`] does not name
//! arrives as [`Label::Unknown`] with its text. The meaning of a label is decided by the label
//! alone, because the HTTP status does not identify it.

use hfat_core::Outcome;

hfat_core::unknown_token_enum! {
    /// A label of Gate's error list, spelled as Gate spells it, including its typos.
    ///
    /// Compare the text through [`Label::as_str`] when a later release must not change the result.
    /// A release can name a label that is now an [`Label::Unknown`], and a `match` on
    /// `Unknown(text)` then stops matching without a compile error.
    ///
    /// Gate gives seven labels two meanings in different sections of its list. A variant doc
    /// quotes one of them, and the message of the answer says which one applies.
    ///
    /// verify: each variant has the label and the description of one row of the vendor's list.
    /// `INVALID_UNIFIED_ACCOUNT` and `LEVERAGE_EXCEEDED` are the exceptions, because the list does
    /// not name them. A label of the RPI liquidity access sections quotes its section and links it.
    pub enum Label {
        /// Gate's label list describes `INTERNAL` as "Internal server error".
        ///
        /// Vendor page: <https://www.gate.com/docs/developers/apiv4/en/#label-list>
        Internal = "INTERNAL",
        /// Gate's label list describes `SERVER_ERROR` as "Internal server error".
        ///
        /// Vendor page: <https://www.gate.com/docs/developers/apiv4/en/#label-list>
        ServerError = "SERVER_ERROR",
        /// Gate's label list describes `INTERNAL_SERVER_ERROR` as "Operation failed, please try
        /// again later. (same as `SERVER_ERROR`)".
        ///
        /// Vendor page: <https://www.gate.com/docs/developers/apiv4/en/#label-list>
        InternalServerError = "INTERNAL_SERVER_ERROR",
        /// Gate's label list describes `TOO_BUSY` as "Server is too busy at the moment".
        ///
        /// Vendor page: <https://www.gate.com/docs/developers/apiv4/en/#label-list>
        TooBusy = "TOO_BUSY",
        /// Gate's label list describes `TOO_MANY_REQUESTS` as "Request rate exceeds limits".
        ///
        /// Vendor page: <https://www.gate.com/docs/developers/apiv4/en/#label-list>
        TooManyRequests = "TOO_MANY_REQUESTS",
        /// Gate's label list describes `INVALID_PARAM_VALUE` as "Invalid request parameter".
        ///
        /// Vendor page: <https://www.gate.com/docs/developers/apiv4/en/#label-list>
        InvalidParamValue = "INVALID_PARAM_VALUE",
        /// Gate's label list describes `INVALID_PROTOCOL` as "Invalid parameter value".
        ///
        /// Vendor page: <https://www.gate.com/docs/developers/apiv4/en/#label-list>
        InvalidProtocol = "INVALID_PROTOCOL",
        /// Gate's label list describes `INVALID_ARGUMENT` as "Invalid argument".
        ///
        /// Vendor page: <https://www.gate.com/docs/developers/apiv4/en/#label-list>
        InvalidArgument = "INVALID_ARGUMENT",
        /// Gate's label list describes `INVALID_REQUEST_BODY` as "Invalid request body".
        ///
        /// Vendor page: <https://www.gate.com/docs/developers/apiv4/en/#label-list>
        InvalidRequestBody = "INVALID_REQUEST_BODY",
        /// Gate's label list describes `MISSING_REQUIRED_PARAM` as "Missing required parameter".
        ///
        /// Vendor page: <https://www.gate.com/docs/developers/apiv4/en/#label-list>
        MissingRequiredParam = "MISSING_REQUIRED_PARAM",
        /// Gate's label list describes `BAD_REQUEST` as "Invalid request".
        ///
        /// Vendor page: <https://www.gate.com/docs/developers/apiv4/en/#label-list>
        BadRequest = "BAD_REQUEST",
        /// Gate's label list describes `INVALID_CONTENT_TYPE` as "Invalid `Content-Type` header".
        ///
        /// Vendor page: <https://www.gate.com/docs/developers/apiv4/en/#label-list>
        InvalidContentType = "INVALID_CONTENT_TYPE",
        /// Gate's label list describes `NOT_ACCEPTABLE` as "Invalid `Accept-` Header".
        ///
        /// Vendor page: <https://www.gate.com/docs/developers/apiv4/en/#label-list>
        NotAcceptable = "NOT_ACCEPTABLE",
        /// Gate's label list describes `METHOD_NOT_ALLOWED` as "Request method is not allowed".
        ///
        /// Vendor page: <https://www.gate.com/docs/developers/apiv4/en/#label-list>
        MethodNotAllowed = "METHOD_NOT_ALLOWED",
        /// Gate's label list describes `NOT_FOUND` as "Request URL not exists".
        ///
        /// Vendor page: <https://www.gate.com/docs/developers/apiv4/en/#label-list>
        NotFound = "NOT_FOUND",
        /// Gate's label list describes `INVALID_CREDENTIALS` as "Invalid credentials provided".
        ///
        /// Vendor page: <https://www.gate.com/docs/developers/apiv4/en/#label-list>
        InvalidCredentials = "INVALID_CREDENTIALS",
        /// Gate's label list describes `INVALID_KEY` as "Invalid API Key".
        ///
        /// Vendor page: <https://www.gate.com/docs/developers/apiv4/en/#label-list>
        InvalidKey = "INVALID_KEY",
        /// Gate's label list describes `IP_FORBIDDEN` as "Request IP not in whitelist".
        ///
        /// Vendor page: <https://www.gate.com/docs/developers/apiv4/en/#label-list>
        IpForbidden = "IP_FORBIDDEN",
        /// Gate's label list describes `READ_ONLY` as "API key is read-only".
        ///
        /// Vendor page: <https://www.gate.com/docs/developers/apiv4/en/#label-list>
        ReadOnly = "READ_ONLY",
        /// Gate's label list describes `INVALID_SIGNATURE` as "Invalid signature".
        ///
        /// Vendor page: <https://www.gate.com/docs/developers/apiv4/en/#label-list>
        InvalidSignature = "INVALID_SIGNATURE",
        /// Gate's label list describes `MISSING_REQUIRED_HEADER` as "Missing required
        /// authentication header".
        ///
        /// Vendor page: <https://www.gate.com/docs/developers/apiv4/en/#label-list>
        MissingRequiredHeader = "MISSING_REQUIRED_HEADER",
        /// Gate's label list describes `REQUEST_EXPIRED` as "Request `Timestamp` is far from the
        /// server time".
        ///
        /// Vendor page: <https://www.gate.com/docs/developers/apiv4/en/#label-list>
        RequestExpired = "REQUEST_EXPIRED",
        /// Gate's label list describes `ACCOUNT_LOCKED` as "Account is locked".
        ///
        /// Vendor page: <https://www.gate.com/docs/developers/apiv4/en/#label-list>
        AccountLocked = "ACCOUNT_LOCKED",
        /// Gate's label list describes `FORBIDDEN` as "Account has no permission to request
        /// operation".
        ///
        /// Vendor page: <https://www.gate.com/docs/developers/apiv4/en/#label-list>
        Forbidden = "FORBIDDEN",
        /// Gate's label list describes `SUB_ACCOUNT_NOT_FOUND` as "Sub account not found".
        ///
        /// Vendor page: <https://www.gate.com/docs/developers/apiv4/en/#label-list>
        SubAccountNotFound = "SUB_ACCOUNT_NOT_FOUND",
        /// Gate's label list describes `SUB_ACCOUNT_LOCKED` as "Sub account is locked".
        ///
        /// Vendor page: <https://www.gate.com/docs/developers/apiv4/en/#label-list>
        SubAccountLocked = "SUB_ACCOUNT_LOCKED",
        /// Gate's label list describes `MARGIN_BALANCE_EXCEPTION` as "Abnormal margin account".
        ///
        /// Vendor page: <https://www.gate.com/docs/developers/apiv4/en/#label-list>
        MarginBalanceException = "MARGIN_BALANCE_EXCEPTION",
        /// Gate's label list describes `MARGIN_TRANSFER_FAILED` as "Failed to transfer with margin
        /// account".
        ///
        /// Vendor page: <https://www.gate.com/docs/developers/apiv4/en/#label-list>
        MarginTransferFailed = "MARGIN_TRANSFER_FAILED",
        /// Gate's label list describes `TOO_MUCH_FUTURES_AVAILABLE` as "Futures balance exceeds max
        /// allowed".
        ///
        /// Vendor page: <https://www.gate.com/docs/developers/apiv4/en/#label-list>
        TooMuchFuturesAvailable = "TOO_MUCH_FUTURES_AVAILABLE",
        /// Gate's label list describes `FUTURES_BALANCE_NOT_ENOUGH` as "Futures balance not
        /// enough".
        ///
        /// Vendor page: <https://www.gate.com/docs/developers/apiv4/en/#label-list>
        FuturesBalanceNotEnough = "FUTURES_BALANCE_NOT_ENOUGH",
        /// Gate's label list describes `ACCOUNT_EXCEPTION` as "Abnormal account".
        ///
        /// Vendor page: <https://www.gate.com/docs/developers/apiv4/en/#label-list>
        AccountException = "ACCOUNT_EXCEPTION",
        /// Gate's label list describes `SUB_ACCOUNT_TRANSFER_FAILED` as "Failed to transfer with
        /// sub account".
        ///
        /// Vendor page: <https://www.gate.com/docs/developers/apiv4/en/#label-list>
        SubAccountTransferFailed = "SUB_ACCOUNT_TRANSFER_FAILED",
        /// Gate's label list describes `ADDRESS_NOT_USED` as "Address never being used in web
        /// console".
        ///
        /// Vendor page: <https://www.gate.com/docs/developers/apiv4/en/#label-list>
        AddressNotUsed = "ADDRESS_NOT_USED",
        /// Gate's label list describes `TOO_FAST` as "Withdrawing request exceeds frequency limit".
        ///
        /// Vendor page: <https://www.gate.com/docs/developers/apiv4/en/#label-list>
        TooFast = "TOO_FAST",
        /// Gate's label list describes `WITHDRAWAL_OVER_LIMIT` as "Withdrawal limit exceeded".
        ///
        /// Vendor page: <https://www.gate.com/docs/developers/apiv4/en/#label-list>
        WithdrawalOverLimit = "WITHDRAWAL_OVER_LIMIT",
        /// Gate's label list describes `API_WITHDRAW_DISABLED` as "API withdrawal operation is
        /// disabled temporarily".
        ///
        /// Vendor page: <https://www.gate.com/docs/developers/apiv4/en/#label-list>
        ApiWithdrawDisabled = "API_WITHDRAW_DISABLED",
        /// Gate's label list describes `INVALID_WITHDRAW_ID` as "Invalid withdraw ID".
        ///
        /// Vendor page: <https://www.gate.com/docs/developers/apiv4/en/#label-list>
        InvalidWithdrawId = "INVALID_WITHDRAW_ID",
        /// Gate's label list describes `INVALID_WITHDRAW_CANCEL_STATUS` as "Cancelling withdrawal
        /// not allowed with current status".
        ///
        /// Vendor page: <https://www.gate.com/docs/developers/apiv4/en/#label-list>
        InvalidWithdrawCancelStatus = "INVALID_WITHDRAW_CANCEL_STATUS",
        /// Gate's label list describes `DUPLICATE_REQUEST` as "Duplicate request".
        ///
        /// Vendor page: <https://www.gate.com/docs/developers/apiv4/en/#label-list>
        DuplicateRequest = "DUPLICATE_REQUEST",
        /// Gate's label list describes `ORDER_EXISTS` as "Order already exists, do not resubmit".
        ///
        /// Vendor page: <https://www.gate.com/docs/developers/apiv4/en/#label-list>
        OrderExists = "ORDER_EXISTS",
        /// Gate's label list describes `INVALID_CLIENT_ORDER_ID` as "The `client_order_id` is
        /// invalid".
        ///
        /// Vendor page: <https://www.gate.com/docs/developers/apiv4/en/#label-list>
        InvalidClientOrderId = "INVALID_CLIENT_ORDER_ID",
        /// Gate's label list describes `INVALID_PRECISION` as "Invalid precision".
        ///
        /// Vendor page: <https://www.gate.com/docs/developers/apiv4/en/#label-list>
        InvalidPrecision = "INVALID_PRECISION",
        /// Gate's label list describes `INVALID_CURRENCY` as "Invalid currency".
        ///
        /// Vendor page: <https://www.gate.com/docs/developers/apiv4/en/#label-list>
        InvalidCurrency = "INVALID_CURRENCY",
        /// Gate's label list describes `INVALID_CURRENCY_PAIR` as "Invalid currency pair".
        ///
        /// Vendor page: <https://www.gate.com/docs/developers/apiv4/en/#label-list>
        InvalidCurrencyPair = "INVALID_CURRENCY_PAIR",
        /// Gate's label list describes `POC_FILL_IMMEDIATELY` as "Order would match and take
        /// immediately so it's cancelled".
        ///
        /// Vendor page: <https://www.gate.com/docs/developers/apiv4/en/#label-list>
        PocFillImmediately = "POC_FILL_IMMEDIATELY",
        /// Gate's label list describes `ORDER_NOT_FOUND` as "Order not found".
        ///
        /// Vendor page: <https://www.gate.com/docs/developers/apiv4/en/#label-list>
        OrderNotFound = "ORDER_NOT_FOUND",
        /// Gate's label list describes `ORDER_CLOSED` as "Order already closed".
        ///
        /// Vendor page: <https://www.gate.com/docs/developers/apiv4/en/#label-list>
        OrderClosed = "ORDER_CLOSED",
        /// Gate's label list describes `ORDER_CANCELLED` as "Order already cancelled".
        ///
        /// Vendor page: <https://www.gate.com/docs/developers/apiv4/en/#label-list>
        OrderCancelled = "ORDER_CANCELLED",
        /// Gate's label list describes `QUANTITY_NOT_ENOUGH` as "Amount is not enough".
        ///
        /// Vendor page: <https://www.gate.com/docs/developers/apiv4/en/#label-list>
        QuantityNotEnough = "QUANTITY_NOT_ENOUGH",
        /// Gate's label list describes `BALANCE_NOT_ENOUGH` as "Not enough balance/balance transfer
        /// fail".
        ///
        /// Vendor page: <https://www.gate.com/docs/developers/apiv4/en/#label-list>
        BalanceNotEnough = "BALANCE_NOT_ENOUGH",
        /// Gate's label list describes `MARGIN_NOT_SUPPORTED` as "Request currency pair doesn't
        /// provide margin trading".
        ///
        /// Vendor page: <https://www.gate.com/docs/developers/apiv4/en/#label-list>
        MarginNotSupported = "MARGIN_NOT_SUPPORTED",
        /// Gate's label list describes `MARGIN_BALANCE_NOT_ENOUGH` as "Margin balance is not
        /// enough".
        ///
        /// Vendor page: <https://www.gate.com/docs/developers/apiv4/en/#label-list>
        MarginBalanceNotEnough = "MARGIN_BALANCE_NOT_ENOUGH",
        /// Gate's label list describes `AMOUNT_TOO_LITTLE` as "Under minimum transaction amount".
        ///
        /// Vendor page: <https://www.gate.com/docs/developers/apiv4/en/#label-list>
        AmountTooLittle = "AMOUNT_TOO_LITTLE",
        /// Gate's label list describes `AMOUNT_TOO_MUCH` as "Over maximum transaction amount".
        ///
        /// Vendor page: <https://www.gate.com/docs/developers/apiv4/en/#label-list>
        AmountTooMuch = "AMOUNT_TOO_MUCH",
        /// Gate's label list describes `REPEATED_CREATION` as "Repeated creation".
        ///
        /// Vendor page: <https://www.gate.com/docs/developers/apiv4/en/#label-list>
        RepeatedCreation = "REPEATED_CREATION",
        /// Gate's label list describes `LOAN_NOT_FOUND` as "Margin loan is not found".
        ///
        /// Vendor page: <https://www.gate.com/docs/developers/apiv4/en/#label-list>
        LoanNotFound = "LOAN_NOT_FOUND",
        /// Gate's label list describes `LOAN_RECORD_NOT_FOUND` as "Margin loan record is not
        /// found".
        ///
        /// Vendor page: <https://www.gate.com/docs/developers/apiv4/en/#label-list>
        LoanRecordNotFound = "LOAN_RECORD_NOT_FOUND",
        /// Gate's label list describes `NO_MATCHED_LOAN` as "No loan can match request borrow
        /// requirement".
        ///
        /// Vendor page: <https://www.gate.com/docs/developers/apiv4/en/#label-list>
        NoMatchedLoan = "NO_MATCHED_LOAN",
        /// Gate's label list describes `NOT_MERGEABLE` as "Request loans cannot be merged".
        ///
        /// Vendor page: <https://www.gate.com/docs/developers/apiv4/en/#label-list>
        NotMergeable = "NOT_MERGEABLE",
        /// Gate's label list describes `NO_CHANGE` as "No change is made".
        ///
        /// Vendor page: <https://www.gate.com/docs/developers/apiv4/en/#label-list>
        NoChange = "NO_CHANGE",
        /// Gate's label list describes `REPAY_TOO_MUCH` as "Repay more than required".
        ///
        /// Vendor page: <https://www.gate.com/docs/developers/apiv4/en/#label-list>
        RepayTooMuch = "REPAY_TOO_MUCH",
        /// Gate's label list describes `TOO_MANY_CURRENCY_PAIRS` as "Too many currency pairs in
        /// batch orders creation".
        ///
        /// Vendor page: <https://www.gate.com/docs/developers/apiv4/en/#label-list>
        TooManyCurrencyPairs = "TOO_MANY_CURRENCY_PAIRS",
        /// Gate's label list describes `TOO_MANY_ORDERS` as "Too many open orders".
        ///
        /// Vendor page: <https://www.gate.com/docs/developers/apiv4/en/#label-list>
        TooManyOrders = "TOO_MANY_ORDERS",
        /// Gate's label list describes `MIXED_ACCOUNT_TYPE` as "More than one account type is used
        /// in batch orders creation".
        ///
        /// Vendor page: <https://www.gate.com/docs/developers/apiv4/en/#label-list>
        MixedAccountType = "MIXED_ACCOUNT_TYPE",
        /// Gate's label list describes `AUTO_BORROW_TOO_MUCH` as "Auto borrow exceeds maximum
        /// allowed".
        ///
        /// Vendor page: <https://www.gate.com/docs/developers/apiv4/en/#label-list>
        AutoBorrowTooMuch = "AUTO_BORROW_TOO_MUCH",
        /// Gate's label list describes `TRADE_RESTRICTED` as "Trading is restricted due to high
        /// debt ratio".
        ///
        /// Vendor page: <https://www.gate.com/docs/developers/apiv4/en/#label-list>
        TradeRestricted = "TRADE_RESTRICTED",
        /// Gate's label list describes `FOK_NOT_FILL` as "FOK order cannot be filled completely".
        ///
        /// Vendor page: <https://www.gate.com/docs/developers/apiv4/en/#label-list>
        FokNotFill = "FOK_NOT_FILL",
        /// Gate's label list describes `INITIAL_MARGIN_TOO_LOW` as "User's total initial margin
        /// rate is too low".
        ///
        /// Vendor page: <https://www.gate.com/docs/developers/apiv4/en/#label-list>
        InitialMarginTooLow = "INITIAL_MARGIN_TOO_LOW",
        /// Gate's label list describes `NO_MERGEABLE_ORDERS` as "Orders can be merged not found".
        ///
        /// Vendor page: <https://www.gate.com/docs/developers/apiv4/en/#label-list>
        NoMergeableOrders = "NO_MERGEABLE_ORDERS",
        /// Gate's label list describes `ORDER_BOOK_NOT_FOUND` as "Order book not found".
        ///
        /// Vendor page: <https://www.gate.com/docs/developers/apiv4/en/#label-list>
        OrderBookNotFound = "ORDER_BOOK_NOT_FOUND",
        /// Gate's label list describes `FAILED_RETRIEVE_ASSETS` as "Failed to retrieve account
        /// assets".
        ///
        /// Vendor page: <https://www.gate.com/docs/developers/apiv4/en/#label-list>
        FailedRetrieveAssets = "FAILED_RETRIEVE_ASSETS",
        /// Gate's label list describes `CANCEL_FAIL` as "Order cancel failed".
        ///
        /// Vendor page: <https://www.gate.com/docs/developers/apiv4/en/#label-list>
        CancelFail = "CANCEL_FAIL",
        /// The label `INVALID_UNIFIED_ACCOUNT`. Gate's label list does not name it. Gate answered
        /// the placement of a spot order with this label and the message "Unified Account is not
        /// activated." on one account between 2026-08-22 and 2026-08-26.
        InvalidUnifiedAccount = "INVALID_UNIFIED_ACCOUNT",
        /// The label `LEVERAGE_EXCEEDED`. Gate's label list does not name it, and the vendor
        /// documents no meaning for it. Gate answered the margin-mode switch of a futures position
        /// (`POST /api/v4/futures/usdt/positions/cross_mode`) with this label and the message
        /// "limit [1, 5]" (sourced 2026-09-15).
        ///
        /// Vendor page: <https://www.gate.com/docs/developers/apiv4/en/#label-list>
        LeverageExceeded = "LEVERAGE_EXCEEDED",
        /// Gate's label list describes `USER_NOT_FOUND` as "User has no futures account".
        ///
        /// Vendor page: <https://www.gate.com/docs/developers/apiv4/en/#label-list>
        UserNotFound = "USER_NOT_FOUND",
        /// Gate's label list describes `CONTRACT_NO_COUNTER` as "No counter order found".
        ///
        /// Vendor page: <https://www.gate.com/docs/developers/apiv4/en/#label-list>
        ContractNoCounter = "CONTRACT_NO_COUNTER",
        /// Gate's label list describes `CONTRACT_NOT_FOUND` as "Contract not found".
        ///
        /// Vendor page: <https://www.gate.com/docs/developers/apiv4/en/#label-list>
        ContractNotFound = "CONTRACT_NOT_FOUND",
        /// Gate's label list describes `RISK_LIMIT_EXCEEDED` as "Risk limit exceeded".
        ///
        /// Vendor page: <https://www.gate.com/docs/developers/apiv4/en/#label-list>
        RiskLimitExceeded = "RISK_LIMIT_EXCEEDED",
        /// Gate's label list describes `INSUFFICIENT_AVAILABLE` as "Balance is not enough".
        ///
        /// Vendor page: <https://www.gate.com/docs/developers/apiv4/en/#label-list>
        InsufficientAvailable = "INSUFFICIENT_AVAILABLE",
        /// Gate's label list describes `LIQUIDATE_IMMEDIATELY` as "Operation may cause
        /// liquidation".
        ///
        /// Vendor page: <https://www.gate.com/docs/developers/apiv4/en/#label-list>
        LiquidateImmediately = "LIQUIDATE_IMMEDIATELY",
        /// Gate's label list describes `LEVERAGE_TOO_HIGH` as "leverage too high".
        ///
        /// Vendor page: <https://www.gate.com/docs/developers/apiv4/en/#label-list>
        LeverageTooHigh = "LEVERAGE_TOO_HIGH",
        /// Gate's label list describes `LEVERAGE_TOO_LOW` as "leverage too low".
        ///
        /// Vendor page: <https://www.gate.com/docs/developers/apiv4/en/#label-list>
        LeverageTooLow = "LEVERAGE_TOO_LOW",
        /// Gate's label list describes `ORDER_NOT_OWNED` as "Order not owned".
        ///
        /// Vendor page: <https://www.gate.com/docs/developers/apiv4/en/#label-list>
        OrderNotOwned = "ORDER_NOT_OWNED",
        /// Gate's label list describes `ORDER_FINISHED` as "Order already finished".
        ///
        /// Vendor page: <https://www.gate.com/docs/developers/apiv4/en/#label-list>
        OrderFinished = "ORDER_FINISHED",
        /// Gate's label list describes `POSITION_CROSS_MARGIN` as "margin updating is not allowed
        /// in cross margin".
        ///
        /// Vendor page: <https://www.gate.com/docs/developers/apiv4/en/#label-list>
        PositionCrossMargin = "POSITION_CROSS_MARGIN",
        /// Gate's label list describes `POSITION_IN_LIQUIDATION` as "Position is being liquidated".
        ///
        /// Vendor page: <https://www.gate.com/docs/developers/apiv4/en/#label-list>
        PositionInLiquidation = "POSITION_IN_LIQUIDATION",
        /// Gate's label list describes `POSITION_IN_CLOSE` as "Position is closing".
        ///
        /// Vendor page: <https://www.gate.com/docs/developers/apiv4/en/#label-list>
        PositionInClose = "POSITION_IN_CLOSE",
        /// Gate's label list describes `POSITION_EMPTY` as "Position is empty".
        ///
        /// Vendor page: <https://www.gate.com/docs/developers/apiv4/en/#label-list>
        PositionEmpty = "POSITION_EMPTY",
        /// Gate's label list describes `REMOVE_TOO_MUCH` as "Changed margin exceeds allowed".
        ///
        /// Vendor page: <https://www.gate.com/docs/developers/apiv4/en/#label-list>
        RemoveTooMuch = "REMOVE_TOO_MUCH",
        /// Gate's label list describes `RISK_LIMIT_NOT_MULTIPLE` as "Risk limit is not a multiple
        /// of step".
        ///
        /// Vendor page: <https://www.gate.com/docs/developers/apiv4/en/#label-list>
        RiskLimitNotMultiple = "RISK_LIMIT_NOT_MULTIPLE",
        /// Gate's label list describes `RISK_LIMIT_TOO_HIGH` as "Risk limit too high".
        ///
        /// Vendor page: <https://www.gate.com/docs/developers/apiv4/en/#label-list>
        RiskLimitTooHigh = "RISK_LIMIT_TOO_HIGH",
        /// Gate's label list describes `RISK_LIMIT_TOO_lOW` as "Risk limit too low".
        ///
        /// Vendor page: <https://www.gate.com/docs/developers/apiv4/en/#label-list>
        RiskLimitTooLow = "RISK_LIMIT_TOO_lOW",
        /// Gate's label list describes `PRICE_TOO_DEVIATED` as "Order price deviates too much from
        /// mark price".
        ///
        /// Vendor page: <https://www.gate.com/docs/developers/apiv4/en/#label-list>
        PriceTooDeviated = "PRICE_TOO_DEVIATED",
        /// Gate's label list describes `SIZE_TOO_LARGE` as "Order size exceeds maximum".
        ///
        /// Vendor page: <https://www.gate.com/docs/developers/apiv4/en/#label-list>
        SizeTooLarge = "SIZE_TOO_LARGE",
        /// Gate's label list describes `SIZE_TOO_SMALL` as "Order size does not reach minimum".
        ///
        /// Vendor page: <https://www.gate.com/docs/developers/apiv4/en/#label-list>
        SizeTooSmall = "SIZE_TOO_SMALL",
        /// Gate's label list describes `PRICE_OVER_LIQUIDATION` as "Price to increase position can
        /// not exceeds liquidation price".
        ///
        /// Vendor page: <https://www.gate.com/docs/developers/apiv4/en/#label-list>
        PriceOverLiquidation = "PRICE_OVER_LIQUIDATION",
        /// Gate's label list describes `PRICE_OVER_BANKRUPT` as "Price to decrease position cannot
        /// exceeds bankrupting price".
        ///
        /// Vendor page: <https://www.gate.com/docs/developers/apiv4/en/#label-list>
        PriceOverBankrupt = "PRICE_OVER_BANKRUPT",
        /// Gate's label list describes `ORDER_POC_IMMEDIATE` as "POC order will be finished
        /// immediately".
        ///
        /// Vendor page: <https://www.gate.com/docs/developers/apiv4/en/#label-list>
        OrderPocImmediate = "ORDER_POC_IMMEDIATE",
        /// Gate's label list describes `INCREASE_POSITION` as "POC order will increase position".
        ///
        /// Vendor page: <https://www.gate.com/docs/developers/apiv4/en/#label-list>
        IncreasePosition = "INCREASE_POSITION",
        /// Gate's label list describes `CONTRACT_IN_DELISTING` as "Contract is delisting, only
        /// reduce-only order or close order is allowed".
        ///
        /// Vendor page: <https://www.gate.com/docs/developers/apiv4/en/#label-list>
        ContractInDelisting = "CONTRACT_IN_DELISTING",
        /// Gate's label list describes `POSITION_NOT_FOUND` as "Position not found".
        ///
        /// Vendor page: <https://www.gate.com/docs/developers/apiv4/en/#label-list>
        PositionNotFound = "POSITION_NOT_FOUND",
        /// Gate's label list describes `POSITION_DUAL_MODE` as "Operation forbidden in dual-mode".
        ///
        /// Vendor page: <https://www.gate.com/docs/developers/apiv4/en/#label-list>
        PositionDualMode = "POSITION_DUAL_MODE",
        /// Gate's label list describes `ORDER_PENDING` as "Operation forbidden with pending
        /// orders".
        ///
        /// Vendor page: <https://www.gate.com/docs/developers/apiv4/en/#label-list>
        OrderPending = "ORDER_PENDING",
        /// Gate's label list describes `POSITION_HOLDING` as "Operation forbidden with holding
        /// position".
        ///
        /// Vendor page: <https://www.gate.com/docs/developers/apiv4/en/#label-list>
        PositionHolding = "POSITION_HOLDING",
        /// Gate's label list describes `REDUCE_EXCEEDED` as "Reduce order would exceed position in
        /// dual-mode".
        ///
        /// Vendor page: <https://www.gate.com/docs/developers/apiv4/en/#label-list>
        ReduceExceeded = "REDUCE_EXCEEDED",
        /// Gate's label list describes `AMEND_WITH_STOP` as "Amend forbidden with stop order".
        ///
        /// Vendor page: <https://www.gate.com/docs/developers/apiv4/en/#label-list>
        AmendWithStop = "AMEND_WITH_STOP",
        /// Gate's label list describes `ORDER_FOK` as "Killed for FOK".
        ///
        /// Vendor page: <https://www.gate.com/docs/developers/apiv4/en/#label-list>
        OrderFok = "ORDER_FOK",
        /// Gate's label list describes `COL_NOT_ENOUGH` as "Collateral balance not enough".
        ///
        /// Vendor page: <https://www.gate.com/docs/developers/apiv4/en/#label-list>
        ColNotEnough = "COL_NOT_ENOUGH",
        /// Gate's label list describes `COL_TOO_MUCH` as "Exceed collateral currency quota".
        ///
        /// Vendor page: <https://www.gate.com/docs/developers/apiv4/en/#label-list>
        ColTooMuch = "COL_TOO_MUCH",
        /// Gate's label list describes `INIT_LTV_TOO_HIGH` as "Init ltv too high".
        ///
        /// Vendor page: <https://www.gate.com/docs/developers/apiv4/en/#label-list>
        InitLtvTooHigh = "INIT_LTV_TOO_HIGH",
        /// Gate's label list describes `REDEEMED_LTV_TOO_HIGH` as "Ltv too high after redeem".
        ///
        /// Vendor page: <https://www.gate.com/docs/developers/apiv4/en/#label-list>
        RedeemedLtvTooHigh = "REDEEMED_LTV_TOO_HIGH",
        /// Gate's label list describes `BORROWABLE_NOT_ENOUGH` as "Left borrowable not enough".
        ///
        /// Vendor page: <https://www.gate.com/docs/developers/apiv4/en/#label-list>
        BorrowableNotEnough = "BORROWABLE_NOT_ENOUGH",
        /// Gate's label list describes `ORDER_TOO_MANY_TOTAL` as "Exceed platform order count one
        /// day".
        ///
        /// Vendor page: <https://www.gate.com/docs/developers/apiv4/en/#label-list>
        OrderTooManyTotal = "ORDER_TOO_MANY_TOTAL",
        /// Gate's label list describes `ORDER_TOO_MANY_DAILY` as "Exceed single user order count
        /// one day".
        ///
        /// Vendor page: <https://www.gate.com/docs/developers/apiv4/en/#label-list>
        OrderTooManyDaily = "ORDER_TOO_MANY_DAILY",
        /// Gate's label list describes `ORDER_TOO_MANY_USER` as "Exceed single user order count
        /// total".
        ///
        /// Vendor page: <https://www.gate.com/docs/developers/apiv4/en/#label-list>
        OrderTooManyUser = "ORDER_TOO_MANY_USER",
        /// Gate's label list describes `ORDER_NOT_EXIST` as "Order id not exist".
        ///
        /// Vendor page: <https://www.gate.com/docs/developers/apiv4/en/#label-list>
        OrderNotExist = "ORDER_NOT_EXIST",
        /// Gate's label list describes `ORDER_NO_PAY` as "Order unpaid amount is zero".
        ///
        /// Vendor page: <https://www.gate.com/docs/developers/apiv4/en/#label-list>
        OrderNoPay = "ORDER_NO_PAY",
        /// Gate's label list describes `ORDER_EXIST` as "Order exist".
        ///
        /// Vendor page: <https://www.gate.com/docs/developers/apiv4/en/#label-list>
        OrderExist = "ORDER_EXIST",
        /// Gate's label list describes `ORDER_HISTORY_EXIST` as "Order history exist".
        ///
        /// Vendor page: <https://www.gate.com/docs/developers/apiv4/en/#label-list>
        OrderHistoryExist = "ORDER_HISTORY_EXIST",
        /// Gate's label list describes `ORDER_REPAYING` as "Order is repaying".
        ///
        /// Vendor page: <https://www.gate.com/docs/developers/apiv4/en/#label-list>
        OrderRepaying = "ORDER_REPAYING",
        /// Gate's label list describes `ORDER_LIQUIDATING` as "Order is liquidating".
        ///
        /// Vendor page: <https://www.gate.com/docs/developers/apiv4/en/#label-list>
        OrderLiquidating = "ORDER_LIQUIDATING",
        /// Gate's label list describes `BORROW_TOO_LITTLE` as "Less than currency min borrow
        /// amount".
        ///
        /// Vendor page: <https://www.gate.com/docs/developers/apiv4/en/#label-list>
        BorrowTooLittle = "BORROW_TOO_LITTLE",
        /// Gate's label list describes `BORROW_TOO_LARGE` as "Greater than total max borrow amount
        /// quantity".
        ///
        /// Vendor page: <https://www.gate.com/docs/developers/apiv4/en/#label-list>
        BorrowTooLarge = "BORROW_TOO_LARGE",
        /// Gate's label list describes `REPAY_AMOUNT_INVALID` as "Repay request amount invalid".
        ///
        /// Vendor page: <https://www.gate.com/docs/developers/apiv4/en/#label-list>
        RepayAmountInvalid = "REPAY_AMOUNT_INVALID",
        /// Gate's label list describes `REPAY_GREATER_THAN_AVAILABLE` as "Repay greater than
        /// available".
        ///
        /// Vendor page: <https://www.gate.com/docs/developers/apiv4/en/#label-list>
        RepayGreaterThanAvailable = "REPAY_GREATER_THAN_AVAILABLE",
        /// Gate's label list describes `POOL_BALANCE_NOT_ENOUGH` as "Pool balance not enough".
        ///
        /// Vendor page: <https://www.gate.com/docs/developers/apiv4/en/#label-list>
        PoolBalanceNotEnough = "POOL_BALANCE_NOT_ENOUGH",
        /// Gate's label list describes `CURRENCY_SETTLING` as "Currency settlement in progress".
        ///
        /// Vendor page: <https://www.gate.com/docs/developers/apiv4/en/#label-list>
        CurrencySettling = "CURRENCY_SETTLING",
        /// Gate's label list describes `RISK_REJECT` as "Risk reject, please try again later".
        ///
        /// Vendor page: <https://www.gate.com/docs/developers/apiv4/en/#label-list>
        RiskReject = "RISK_REJECT",
        /// Gate's label list describes `LOAN_FAILED` as "Loan failed, you can borrow again".
        ///
        /// Vendor page: <https://www.gate.com/docs/developers/apiv4/en/#label-list>
        LoanFailed = "LOAN_FAILED",
        /// Gate's label list describes `USER_LIAB` as "User has liab".
        ///
        /// Vendor page: <https://www.gate.com/docs/developers/apiv4/en/#label-list>
        UserLiab = "USER_LIAB",
        /// Gate's label list describes `USER_PENDING_ORDERS` as "User has pending orders".
        ///
        /// Vendor page: <https://www.gate.com/docs/developers/apiv4/en/#label-list>
        UserPendingOrders = "USER_PENDING_ORDERS",
        /// Gate's label list describes `MODE_SET` as "already set `portfolio_margin` mode".
        ///
        /// Vendor page: <https://www.gate.com/docs/developers/apiv4/en/#label-list>
        ModeSet = "MODE_SET",
        /// Gate's label list describes `ERR_BALANCE_NOT_ENOUGH` as "balance not enough".
        ///
        /// Vendor page: <https://www.gate.com/docs/developers/apiv4/en/#label-list>
        ErrBalanceNotEnough = "ERR_BALANCE_NOT_ENOUGH",
        /// Gate's label list describes `ERR_PRODUCT_SELL_OUT` as "Target quota reached".
        ///
        /// Vendor page: <https://www.gate.com/docs/developers/apiv4/en/#label-list>
        ErrProductSellOut = "ERR_PRODUCT_SELL_OUT",
        /// Gate's label list describes `ERR_PRODUCT_BUY` as "The project is not yet open for
        /// purchase".
        ///
        /// Vendor page: <https://www.gate.com/docs/developers/apiv4/en/#label-list>
        ErrProductBuy = "ERR_PRODUCT_BUY",
        /// Gate's label list describes `ERR_CREATE_ORDER` as "Put order fail".
        ///
        /// Vendor page: <https://www.gate.com/docs/developers/apiv4/en/#label-list>
        ErrCreateOrder = "ERR_CREATE_ORDER",
        /// Gate's label list describes `ERR_QUOTA_LOWER_LIMIT` as "Not meeting the minimum order
        /// amount".
        ///
        /// Vendor page: <https://www.gate.com/docs/developers/apiv4/en/#label-list>
        ErrQuotaLowerLimit = "ERR_QUOTA_LOWER_LIMIT",
        /// Gate's label list describes `ERR_QUOTA_SUPERIOR_LIMIT` as "The maximum order limit has
        /// been reached".
        ///
        /// Vendor page: <https://www.gate.com/docs/developers/apiv4/en/#label-list>
        ErrQuotaSuperiorLimit = "ERR_QUOTA_SUPERIOR_LIMIT",
        /// Gate's label list describes `ERR_ORDER_NUMBER_LIMIT` as "The maximum order quantity has
        /// been reached".
        ///
        /// Vendor page: <https://www.gate.com/docs/developers/apiv4/en/#label-list>
        ErrOrderNumberLimit = "ERR_ORDER_NUMBER_LIMIT",
        /// Gate's label list describes `ERR_PRODUCT_CLOSE` as "Project closed".
        ///
        /// Vendor page: <https://www.gate.com/docs/developers/apiv4/en/#label-list>
        ErrProductClose = "ERR_PRODUCT_CLOSE",
        /// Gate's label list describes `COPIES_NOT_ENOUGH` as "Not enough shares available to
        /// subscribe".
        ///
        /// Vendor page: <https://www.gate.com/docs/developers/apiv4/en/#label-list>
        CopiesNotEnough = "COPIES_NOT_ENOUGH",
        /// Gate's label list describes `COPIES_TOO_SMALL` as "Investment share is too small".
        ///
        /// Vendor page: <https://www.gate.com/docs/developers/apiv4/en/#label-list>
        CopiesTooSmall = "COPIES_TOO_SMALL",
        /// Gate's label list describes `COPIES_TOO_BIG` as "The number of investment shares exceeds
        /// the upper limit".
        ///
        /// Vendor page: <https://www.gate.com/docs/developers/apiv4/en/#label-list>
        CopiesTooBig = "COPIES_TOO_BIG",
        /// Gate's label list describes `TOTAL_AMOUNT_24` as "The total amount of pledge and
        /// redemption within 24 hours exceeds the limit".
        ///
        /// Vendor page: <https://www.gate.com/docs/developers/apiv4/en/#label-list>
        TotalAmount24 = "TOTAL_AMOUNT_24",
        /// Gate's label list describes `TOTAL_BUYCOUNT_24` as "Pledge and redemption times
        /// exceeding the limit within 24 hours".
        ///
        /// Vendor page: <https://www.gate.com/docs/developers/apiv4/en/#label-list>
        TotalBuycount24 = "TOTAL_BUYCOUNT_24",
        /// Gate's label list describes `REDEEM_24_LIMIT` as "Redemption are allowed 24 hours after
        /// the last staking".
        ///
        /// Vendor page: <https://www.gate.com/docs/developers/apiv4/en/#label-list>
        Redeem24Limit = "REDEEM_24_LIMIT",
        /// Gate's label list describes `PRICE_OBSOLETE` as "The price was obsoleted".
        ///
        /// Vendor page: <https://www.gate.com/docs/developers/apiv4/en/#label-list>
        PriceObsolete = "PRICE_OBSOLETE",
        /// Gate's label list describes `QUOTA_NOT_ENOUGH` as "Quota not enough,please reduce the
        /// amount or try again later".
        ///
        /// Vendor page: <https://www.gate.com/docs/developers/apiv4/en/#label-list>
        QuotaNotEnough = "QUOTA_NOT_ENOUGH",
        /// Gate's label list describes `SERVER_TIMEOUT` as "Service timeout".
        ///
        /// Vendor page: <https://www.gate.com/docs/developers/apiv4/en/#label-list>
        ServerTimeout = "SERVER_TIMEOUT",
        /// Gate's label list describes `REQUEST_FORBIDDEN` as "Asset management product is under
        /// liquidation; only USDT purchases are allowed".
        ///
        /// Vendor page: <https://www.gate.com/docs/developers/apiv4/en/#label-list>
        RequestForbidden = "REQUEST_FORBIDDEN",
        /// Gate's label list describes `CONVERT_PREVIEW_EXPIRED` as "The result of preview is
        /// expired".
        ///
        /// Vendor page: <https://www.gate.com/docs/developers/apiv4/en/#label-list>
        ConvertPreviewExpired = "CONVERT_PREVIEW_EXPIRED",
        /// Gate's label list describes `CONVERT_PREVIEW_NOT_MATCH` as "The result of preview is not
        /// match".
        ///
        /// Vendor page: <https://www.gate.com/docs/developers/apiv4/en/#label-list>
        ConvertPreviewNotMatch = "CONVERT_PREVIEW_NOT_MATCH",
        /// Gate's section on RPI liquidity access describes `RPI_TAKER_ACCESS_NOT_SUPPORTED` as
        /// "GTC orders do not support `rpi_taker_access`", and also gives it the message "order
        /// type does not support `rpi_taker_access`". For spot REST, Gate gives the same condition
        /// the label `INVALID_PARAM_VALUE`.
        ///
        /// Vendor pages: <https://www.gate.com/docs/developers/apiv4/en/#rpi-liquidity-access-speed-bump>,
        /// <https://www.gate.com/docs/developers/apiv4/ws/en/#rpi-liquidity-access-speed-bump> and
        /// <https://www.gate.com/docs/developers/futures/ws/en/#rpi-liquidity-access-speed-bump>
        RpiTakerAccessNotSupported = "RPI_TAKER_ACCESS_NOT_SUPPORTED",
        /// Gate's WebSocket section on RPI liquidity access describes `INVALID_PARAM` as "invalid
        /// `rpi_taker_access`", for a value that is not a boolean.
        ///
        /// Vendor pages: <https://www.gate.com/docs/developers/apiv4/ws/en/#rpi-liquidity-access-speed-bump>
        /// and <https://www.gate.com/docs/developers/futures/ws/en/#rpi-liquidity-access-speed-bump>
        InvalidParam = "INVALID_PARAM",
        /// Gate's section on RPI liquidity access describes `CONCURRENCY_LIMIT_EXCEEDED` as "Too
        /// many concurrent requests to accept this request", for a request with `rpi_taker_access`
        /// `true`. Gate states that such a request placed no order.
        ///
        /// Vendor page: <https://www.gate.com/docs/developers/apiv4/en/#rpi-liquidity-access-speed-bump>
        ConcurrencyLimitExceeded = "CONCURRENCY_LIMIT_EXCEEDED",
        /// Gate's WebSocket section on RPI liquidity access describes `EXPIRED_ORDER` as "The
        /// request has expired or too little time remains to complete the wait. Adjust its expiry
        /// before resubmitting".
        ///
        /// Vendor pages: <https://www.gate.com/docs/developers/apiv4/ws/en/#rpi-liquidity-access-speed-bump>
        /// and <https://www.gate.com/docs/developers/futures/ws/en/#rpi-liquidity-access-speed-bump>
        ExpiredOrder = "EXPIRED_ORDER",
        /// Gate's WebSocket section on RPI liquidity access describes `REQUEST_CANCELLED` as "The
        /// request was cancelled before the wait completed; the order was not submitted".
        ///
        /// Vendor pages: <https://www.gate.com/docs/developers/apiv4/ws/en/#rpi-liquidity-access-speed-bump>
        /// and <https://www.gate.com/docs/developers/futures/ws/en/#rpi-liquidity-access-speed-bump>
        RequestCancelled = "REQUEST_CANCELLED",
        /// Gate's WebSocket section on RPI liquidity access describes
        /// `RPI_TAKER_ACCESS_UNAVAILABLE` as "The feature is temporarily unavailable; the order was
        /// not submitted. Retry later".
        ///
        /// Vendor pages: <https://www.gate.com/docs/developers/apiv4/ws/en/#rpi-liquidity-access-speed-bump>
        /// and <https://www.gate.com/docs/developers/futures/ws/en/#rpi-liquidity-access-speed-bump>
        RpiTakerAccessUnavailable = "RPI_TAKER_ACCESS_UNAVAILABLE",
    }
}

impl Label {
    /// Whether the request could have taken effect.
    ///
    /// - [`Outcome::Unknown`]: the labels of Gate's server-error group, `SERVER_TIMEOUT`, the two
    ///   labels that report a duplicate request, `EXPIRED_ORDER`, and every label this release
    ///   does not name. For each of them Gate gives no proof that the request did not reach its
    ///   engine.
    /// - [`Outcome::Rejected`]: every other named label.
    ///
    /// why: the status does not decide, because Gate's statuses do not identify a label.
    ///
    /// invariant: the match names every variant and has no wildcard, so a label that a later
    /// release names does not compile until its outcome is chosen.
    #[allow(
        clippy::too_many_lines,
        reason = "the match names every label of the vendor's list, and a wildcard would hide a new one"
    )]
    pub(crate) fn outcome(&self) -> Outcome {
        match self {
            Self::Internal
            | Self::ServerError
            | Self::InternalServerError
            | Self::TooBusy
            | Self::ServerTimeout
            | Self::DuplicateRequest
            | Self::OrderExists
            | Self::ExpiredOrder
            | Self::Unknown(_) => Outcome::Unknown,
            Self::TooManyRequests
            | Self::InvalidParamValue
            | Self::InvalidProtocol
            | Self::InvalidArgument
            | Self::InvalidRequestBody
            | Self::MissingRequiredParam
            | Self::BadRequest
            | Self::InvalidContentType
            | Self::NotAcceptable
            | Self::MethodNotAllowed
            | Self::NotFound
            | Self::InvalidCredentials
            | Self::InvalidKey
            | Self::IpForbidden
            | Self::ReadOnly
            | Self::InvalidSignature
            | Self::MissingRequiredHeader
            | Self::RequestExpired
            | Self::AccountLocked
            | Self::Forbidden
            | Self::SubAccountNotFound
            | Self::SubAccountLocked
            | Self::MarginBalanceException
            | Self::MarginTransferFailed
            | Self::TooMuchFuturesAvailable
            | Self::FuturesBalanceNotEnough
            | Self::AccountException
            | Self::SubAccountTransferFailed
            | Self::AddressNotUsed
            | Self::TooFast
            | Self::WithdrawalOverLimit
            | Self::ApiWithdrawDisabled
            | Self::InvalidWithdrawId
            | Self::InvalidWithdrawCancelStatus
            | Self::InvalidClientOrderId
            | Self::InvalidPrecision
            | Self::InvalidCurrency
            | Self::InvalidCurrencyPair
            | Self::PocFillImmediately
            | Self::OrderNotFound
            | Self::OrderClosed
            | Self::OrderCancelled
            | Self::QuantityNotEnough
            | Self::BalanceNotEnough
            | Self::MarginNotSupported
            | Self::MarginBalanceNotEnough
            | Self::AmountTooLittle
            | Self::AmountTooMuch
            | Self::RepeatedCreation
            | Self::LoanNotFound
            | Self::LoanRecordNotFound
            | Self::NoMatchedLoan
            | Self::NotMergeable
            | Self::NoChange
            | Self::RepayTooMuch
            | Self::TooManyCurrencyPairs
            | Self::TooManyOrders
            | Self::MixedAccountType
            | Self::AutoBorrowTooMuch
            | Self::TradeRestricted
            | Self::FokNotFill
            | Self::InitialMarginTooLow
            | Self::NoMergeableOrders
            | Self::OrderBookNotFound
            | Self::FailedRetrieveAssets
            | Self::CancelFail
            | Self::InvalidUnifiedAccount
            | Self::LeverageExceeded
            | Self::UserNotFound
            | Self::ContractNoCounter
            | Self::ContractNotFound
            | Self::RiskLimitExceeded
            | Self::InsufficientAvailable
            | Self::LiquidateImmediately
            | Self::LeverageTooHigh
            | Self::LeverageTooLow
            | Self::OrderNotOwned
            | Self::OrderFinished
            | Self::PositionCrossMargin
            | Self::PositionInLiquidation
            | Self::PositionInClose
            | Self::PositionEmpty
            | Self::RemoveTooMuch
            | Self::RiskLimitNotMultiple
            | Self::RiskLimitTooHigh
            | Self::RiskLimitTooLow
            | Self::PriceTooDeviated
            | Self::SizeTooLarge
            | Self::SizeTooSmall
            | Self::PriceOverLiquidation
            | Self::PriceOverBankrupt
            | Self::OrderPocImmediate
            | Self::IncreasePosition
            | Self::ContractInDelisting
            | Self::PositionNotFound
            | Self::PositionDualMode
            | Self::OrderPending
            | Self::PositionHolding
            | Self::ReduceExceeded
            | Self::AmendWithStop
            | Self::OrderFok
            | Self::ColNotEnough
            | Self::ColTooMuch
            | Self::InitLtvTooHigh
            | Self::RedeemedLtvTooHigh
            | Self::BorrowableNotEnough
            | Self::OrderTooManyTotal
            | Self::OrderTooManyDaily
            | Self::OrderTooManyUser
            | Self::OrderNotExist
            | Self::OrderNoPay
            | Self::OrderExist
            | Self::OrderHistoryExist
            | Self::OrderRepaying
            | Self::OrderLiquidating
            | Self::BorrowTooLittle
            | Self::BorrowTooLarge
            | Self::RepayAmountInvalid
            | Self::RepayGreaterThanAvailable
            | Self::PoolBalanceNotEnough
            | Self::CurrencySettling
            | Self::RiskReject
            | Self::LoanFailed
            | Self::UserLiab
            | Self::UserPendingOrders
            | Self::ModeSet
            | Self::ErrBalanceNotEnough
            | Self::ErrProductSellOut
            | Self::ErrProductBuy
            | Self::ErrCreateOrder
            | Self::ErrQuotaLowerLimit
            | Self::ErrQuotaSuperiorLimit
            | Self::ErrOrderNumberLimit
            | Self::ErrProductClose
            | Self::CopiesNotEnough
            | Self::CopiesTooSmall
            | Self::CopiesTooBig
            | Self::TotalAmount24
            | Self::TotalBuycount24
            | Self::Redeem24Limit
            | Self::PriceObsolete
            | Self::QuotaNotEnough
            | Self::RequestForbidden
            | Self::ConvertPreviewExpired
            | Self::ConvertPreviewNotMatch
            | Self::RpiTakerAccessNotSupported
            | Self::InvalidParam
            | Self::ConcurrencyLimitExceeded
            | Self::RequestCancelled
            | Self::RpiTakerAccessUnavailable => Outcome::Rejected,
        }
    }

    /// What the caller can do about this label.
    ///
    /// invariant: the match names every variant and has no wildcard, so a label that a later
    /// release names does not compile until its hint is chosen.
    #[allow(
        clippy::too_many_lines,
        reason = "the match names every label of the vendor's list, and a wildcard would hide a new one"
    )]
    pub(crate) fn hint(&self) -> Option<&'static str> {
        match self {
            Self::DuplicateRequest | Self::OrderExists => Some(
                "Gate already holds an order for this request, and an earlier attempt of the \
                 call may have taken effect. Query the order by its text or its id before you \
                 send again.",
            ),
            Self::TooManyRequests => Some(
                "Wait before you send again. RateLimits holds the X-Gate-RateLimit headers of \
                 the answer.",
            ),
            Self::RequestExpired => Some(
                "The Timestamp header is far from the clock of Gate. Synchronise the clock with \
                 the sync_clock method of a market view.",
            ),
            Self::RpiTakerAccessNotSupported => Some(
                "Gate does not take rpi_taker_access on this order. Remove the parameter, or \
                 change the order type or the time in force.",
            ),
            Self::InvalidParam => Some("Send rpi_taker_access as a JSON boolean."),
            Self::ConcurrencyLimitExceeded => Some(
                "Gate placed no order. Reduce the sending rate when you send too many such \
                 requests.",
            ),
            Self::ExpiredOrder => Some(
                "Gate does not say whether it submitted the order. Query the order by its text or \
                 its id before you send again, and adjust the expiry of the request.",
            ),
            Self::RequestCancelled => Some(
                "Gate cancelled the request before the wait completed and did not submit the \
                 order.",
            ),
            Self::RpiTakerAccessUnavailable => Some("Gate did not submit the order. Retry later."),
            Self::Unknown(_)
            | Self::Internal
            | Self::ServerError
            | Self::InternalServerError
            | Self::TooBusy
            | Self::InvalidParamValue
            | Self::InvalidProtocol
            | Self::InvalidArgument
            | Self::InvalidRequestBody
            | Self::MissingRequiredParam
            | Self::BadRequest
            | Self::InvalidContentType
            | Self::NotAcceptable
            | Self::MethodNotAllowed
            | Self::NotFound
            | Self::InvalidCredentials
            | Self::InvalidKey
            | Self::IpForbidden
            | Self::ReadOnly
            | Self::InvalidSignature
            | Self::MissingRequiredHeader
            | Self::AccountLocked
            | Self::Forbidden
            | Self::SubAccountNotFound
            | Self::SubAccountLocked
            | Self::MarginBalanceException
            | Self::MarginTransferFailed
            | Self::TooMuchFuturesAvailable
            | Self::FuturesBalanceNotEnough
            | Self::AccountException
            | Self::SubAccountTransferFailed
            | Self::AddressNotUsed
            | Self::TooFast
            | Self::WithdrawalOverLimit
            | Self::ApiWithdrawDisabled
            | Self::InvalidWithdrawId
            | Self::InvalidWithdrawCancelStatus
            | Self::InvalidClientOrderId
            | Self::InvalidPrecision
            | Self::InvalidCurrency
            | Self::InvalidCurrencyPair
            | Self::PocFillImmediately
            | Self::OrderNotFound
            | Self::OrderClosed
            | Self::OrderCancelled
            | Self::QuantityNotEnough
            | Self::BalanceNotEnough
            | Self::MarginNotSupported
            | Self::MarginBalanceNotEnough
            | Self::AmountTooLittle
            | Self::AmountTooMuch
            | Self::RepeatedCreation
            | Self::LoanNotFound
            | Self::LoanRecordNotFound
            | Self::NoMatchedLoan
            | Self::NotMergeable
            | Self::NoChange
            | Self::RepayTooMuch
            | Self::TooManyCurrencyPairs
            | Self::TooManyOrders
            | Self::MixedAccountType
            | Self::AutoBorrowTooMuch
            | Self::TradeRestricted
            | Self::FokNotFill
            | Self::InitialMarginTooLow
            | Self::NoMergeableOrders
            | Self::OrderBookNotFound
            | Self::FailedRetrieveAssets
            | Self::CancelFail
            | Self::InvalidUnifiedAccount
            | Self::LeverageExceeded
            | Self::UserNotFound
            | Self::ContractNoCounter
            | Self::ContractNotFound
            | Self::RiskLimitExceeded
            | Self::InsufficientAvailable
            | Self::LiquidateImmediately
            | Self::LeverageTooHigh
            | Self::LeverageTooLow
            | Self::OrderNotOwned
            | Self::OrderFinished
            | Self::PositionCrossMargin
            | Self::PositionInLiquidation
            | Self::PositionInClose
            | Self::PositionEmpty
            | Self::RemoveTooMuch
            | Self::RiskLimitNotMultiple
            | Self::RiskLimitTooHigh
            | Self::RiskLimitTooLow
            | Self::PriceTooDeviated
            | Self::SizeTooLarge
            | Self::SizeTooSmall
            | Self::PriceOverLiquidation
            | Self::PriceOverBankrupt
            | Self::OrderPocImmediate
            | Self::IncreasePosition
            | Self::ContractInDelisting
            | Self::PositionNotFound
            | Self::PositionDualMode
            | Self::OrderPending
            | Self::PositionHolding
            | Self::ReduceExceeded
            | Self::AmendWithStop
            | Self::OrderFok
            | Self::ColNotEnough
            | Self::ColTooMuch
            | Self::InitLtvTooHigh
            | Self::RedeemedLtvTooHigh
            | Self::BorrowableNotEnough
            | Self::OrderTooManyTotal
            | Self::OrderTooManyDaily
            | Self::OrderTooManyUser
            | Self::OrderNotExist
            | Self::OrderNoPay
            | Self::OrderExist
            | Self::OrderHistoryExist
            | Self::OrderRepaying
            | Self::OrderLiquidating
            | Self::BorrowTooLittle
            | Self::BorrowTooLarge
            | Self::RepayAmountInvalid
            | Self::RepayGreaterThanAvailable
            | Self::PoolBalanceNotEnough
            | Self::CurrencySettling
            | Self::RiskReject
            | Self::LoanFailed
            | Self::UserLiab
            | Self::UserPendingOrders
            | Self::ModeSet
            | Self::ErrBalanceNotEnough
            | Self::ErrProductSellOut
            | Self::ErrProductBuy
            | Self::ErrCreateOrder
            | Self::ErrQuotaLowerLimit
            | Self::ErrQuotaSuperiorLimit
            | Self::ErrOrderNumberLimit
            | Self::ErrProductClose
            | Self::CopiesNotEnough
            | Self::CopiesTooSmall
            | Self::CopiesTooBig
            | Self::TotalAmount24
            | Self::TotalBuycount24
            | Self::Redeem24Limit
            | Self::PriceObsolete
            | Self::QuotaNotEnough
            | Self::ServerTimeout
            | Self::RequestForbidden
            | Self::ConvertPreviewExpired
            | Self::ConvertPreviewNotMatch => None,
        }
    }
}

#[cfg(test)]
mod tests;
