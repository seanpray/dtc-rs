#![allow(non_camel_case_types, non_snake_case, dead_code)]
#![feature(trivial_bounds)]

//! This module defines the data structures and constants for the
//! Data and Trading Communications (DTC) Protocol, Version 8.

pub mod DTC {

    //==========================================================================
    // Type Aliases
    //==========================================================================

    use zerocopy::{IntoBytes, TryFromBytes, Unaligned, KnownLayout, Immutable};

    /// Standard UNIX date-time value. In seconds.
    pub type t_DateTime = i64;

    /// This is a 32 bit UNIX date-time value used in messages where compactness
    /// is an important consideration. Or, where only the Date is needed. In seconds.
    pub type t_DateTime4Byte = u32;

    /// UNIX date-time value with fractional portion for milliseconds.
    pub type t_DateTimeWithMilliseconds = f64;

    /// Standard UNIX date-time value in milliseconds.
    pub type t_DateTimeWithMillisecondsInt = i64;

    /// Standard UNIX date-time value in microseconds.
    pub type t_DateTimeWithMicrosecondsInt = i64;

    //==========================================================================
    // Constants
    //==========================================================================

    /// DTC protocol version
    pub const CURRENT_VERSION: i32 = 8;

    // Text string lengths when using fixed length string binary encoding.
    pub const USERNAME_PASSWORD_LENGTH: usize = 32;
    pub const SYMBOL_EXCHANGE_DELIMITER_LENGTH: usize = 4;
    pub const SYMBOL_LENGTH: usize = 64;
    pub const EXCHANGE_LENGTH: usize = 16;
    pub const UNDERLYING_SYMBOL_LENGTH: usize = 32;
    pub const SYMBOL_DESCRIPTION_LENGTH: usize = 64;
    pub const EXCHANGE_DESCRIPTION_LENGTH: usize = 48;
    pub const ORDER_ID_LENGTH: usize = 32;
    pub const TRADE_ACCOUNT_LENGTH: usize = 32;
    pub const TEXT_DESCRIPTION_LENGTH: usize = 96;
    pub const TEXT_MESSAGE_LENGTH: usize = 256;
    pub const ORDER_FREE_FORM_TEXT_LENGTH: usize = 48;
    pub const CLIENT_SERVER_NAME_LENGTH: usize = 48;
    pub const GENERAL_IDENTIFIER_LENGTH: usize = 64;
    pub const CURRENCY_CODE_LENGTH: usize = 8;
    pub const ORDER_FILL_EXECUTION_LENGTH: usize = 64;
    pub const PRICE_STRING_LENGTH: usize = 16;

    //----Message types----

    // Authentication and connection monitoring
    pub const LOGON_REQUEST: u16 = 1;
    pub const LOGON_RESPONSE: u16 = 2;
    pub const HEARTBEAT: u16 = 3;
    pub const LOGOFF: u16 = 5;
    pub const ENCODING_REQUEST: u16 = 6;
    pub const ENCODING_RESPONSE: u16 = 7;

    // Market data
    pub const MARKET_DATA_REQUEST: u16 = 101;
    pub const MARKET_DATA_REJECT: u16 = 103;
    pub const MARKET_DATA_SNAPSHOT: u16 = 104;

    pub const MARKET_DATA_UPDATE_TRADE: u16 = 107;
    pub const MARKET_DATA_UPDATE_TRADE_COMPACT: u16 = 112;
    pub const MARKET_DATA_UPDATE_LAST_TRADE_SNAPSHOT: u16 = 134;
    pub const MARKET_DATA_UPDATE_TRADE_WITH_UNBUNDLED_INDICATOR: u16 = 137;
    pub const MARKET_DATA_UPDATE_TRADE_WITH_UNBUNDLED_INDICATOR_2: u16 = 146;
    pub const MARKET_DATA_UPDATE_TRADE_NO_TIMESTAMP: u16 = 142;

    pub const MARKET_DATA_UPDATE_BID_ASK: u16 = 108;
    pub const MARKET_DATA_UPDATE_BID_ASK_COMPACT: u16 = 117;
    pub const MARKET_DATA_UPDATE_BID_ASK_NO_TIMESTAMP: u16 = 143;
    pub const MARKET_DATA_UPDATE_BID_ASK_FLOAT_WITH_MICROSECONDS: u16 = 144;

    pub const MARKET_DATA_UPDATE_SESSION_OPEN: u16 = 120;
    pub const MARKET_DATA_UPDATE_SESSION_HIGH: u16 = 114;
    pub const MARKET_DATA_UPDATE_SESSION_LOW: u16 = 115;
    pub const MARKET_DATA_UPDATE_SESSION_VOLUME: u16 = 113;
    pub const MARKET_DATA_UPDATE_OPEN_INTEREST: u16 = 124;
    pub const MARKET_DATA_UPDATE_SESSION_SETTLEMENT: u16 = 119;
    pub const MARKET_DATA_UPDATE_SESSION_NUM_TRADES: u16 = 135;
    pub const MARKET_DATA_UPDATE_TRADING_SESSION_DATE: u16 = 136;

    pub const MARKET_DEPTH_REQUEST: u16 = 102;
    pub const MARKET_DEPTH_REJECT: u16 = 121;
    pub const MARKET_DEPTH_SNAPSHOT_LEVEL: u16 = 122;
    pub const MARKET_DEPTH_SNAPSHOT_LEVEL_FLOAT: u16 = 145;
    pub const MARKET_DEPTH_UPDATE_LEVEL: u16 = 106;
    pub const MARKET_DEPTH_UPDATE_LEVEL_FLOAT_WITH_MILLISECONDS: u16 = 140;
    pub const MARKET_DEPTH_UPDATE_LEVEL_NO_TIMESTAMP: u16 = 141;

    pub const MARKET_DATA_FEED_STATUS: u16 = 100;
    pub const MARKET_DATA_FEED_SYMBOL_STATUS: u16 = 116;
    pub const TRADING_SYMBOL_STATUS: u16 = 138;

    pub const MARKET_ORDERS_REQUEST: u16 = 150;
    pub const MARKET_ORDERS_REJECT: u16 = 151;

    pub const MARKET_ORDERS_ADD: u16 = 152;
    pub const MARKET_ORDERS_MODIFY: u16 = 153;
    pub const MARKET_ORDERS_REMOVE: u16 = 154;
    pub const MARKET_ORDERS_SNAPSHOT_MESSAGE_BOUNDARY: u16 = 155;

    // Order entry and modification
    pub const SUBMIT_NEW_SINGLE_ORDER: u16 = 208;
    pub const SUBMIT_NEW_OCO_ORDER: u16 = 201;
    pub const SUBMIT_FLATTEN_POSITION_ORDER: u16 = 209;
    pub const FLATTEN_POSITIONS_FOR_TRADE_ACCOUNT: u16 = 210;
    pub const CANCEL_ORDER: u16 = 203;
    pub const CANCEL_REPLACE_ORDER: u16 = 204;

    // Trading related
    pub const OPEN_ORDERS_REQUEST: u16 = 300;
    pub const OPEN_ORDERS_REJECT: u16 = 302;
    pub const ORDER_UPDATE: u16 = 301;
    pub const HISTORICAL_ORDER_FILLS_REQUEST: u16 = 303;
    pub const HISTORICAL_ORDER_FILLS_REJECT: u16 = 308;
    pub const HISTORICAL_ORDER_FILL_RESPONSE: u16 = 304;
    pub const CURRENT_POSITIONS_REQUEST: u16 = 305;
    pub const CURRENT_POSITIONS_REJECT: u16 = 307;
    pub const POSITION_UPDATE: u16 = 306;
    pub const ADD_CORRECTING_ORDER_FILL: u16 = 309;
    pub const CORRECTING_ORDER_FILL_RESPONSE: u16 = 310;

    // Account list
    pub const TRADE_ACCOUNTS_REQUEST: u16 = 400;
    pub const TRADE_ACCOUNT_RESPONSE: u16 = 401;

    // Symbol discovery and security definitions
    pub const EXCHANGE_LIST_REQUEST: u16 = 500;
    pub const EXCHANGE_LIST_RESPONSE: u16 = 501;
    pub const SYMBOLS_FOR_EXCHANGE_REQUEST: u16 = 502;
    pub const UNDERLYING_SYMBOLS_FOR_EXCHANGE_REQUEST: u16 = 503;
    pub const SYMBOLS_FOR_UNDERLYING_REQUEST: u16 = 504;
    pub const SECURITY_DEFINITION_FOR_SYMBOL_REQUEST: u16 = 506;
    pub const SECURITY_DEFINITION_RESPONSE: u16 = 507;
    pub const SYMBOL_SEARCH_REQUEST: u16 = 508;
    pub const SECURITY_DEFINITION_REJECT: u16 = 509;

    // Account Balance Data
    pub const ACCOUNT_BALANCE_REQUEST: u16 = 601;
    pub const ACCOUNT_BALANCE_REJECT: u16 = 602;
    pub const ACCOUNT_BALANCE_UPDATE: u16 = 600;
    pub const ACCOUNT_BALANCE_ADJUSTMENT: u16 = 607;
    pub const ACCOUNT_BALANCE_ADJUSTMENT_REJECT: u16 = 608;
    pub const ACCOUNT_BALANCE_ADJUSTMENT_COMPLETE: u16 = 609;
    pub const HISTORICAL_ACCOUNT_BALANCES_REQUEST: u16 = 603;
    pub const HISTORICAL_ACCOUNT_BALANCES_REJECT: u16 = 604;
    pub const HISTORICAL_ACCOUNT_BALANCE_RESPONSE: u16 = 606;

    // Logging
    pub const USER_MESSAGE: u16 = 700;
    pub const GENERAL_LOG_MESSAGE: u16 = 701;
    pub const ALERT_MESSAGE: u16 = 702;
    pub const JOURNAL_ENTRY_ADD: u16 = 703;
    pub const JOURNAL_ENTRIES_REQUEST: u16 = 704;
    pub const JOURNAL_ENTRIES_REJECT: u16 = 705;
    pub const JOURNAL_ENTRY_RESPONSE: u16 = 706;

    // Historical price data
    pub const HISTORICAL_PRICE_DATA_REQUEST: u16 = 800;
    pub const HISTORICAL_PRICE_DATA_RESPONSE_HEADER: u16 = 801;
    pub const HISTORICAL_PRICE_DATA_REJECT: u16 = 802;
    pub const HISTORICAL_PRICE_DATA_RECORD_RESPONSE: u16 = 803;
    pub const HISTORICAL_PRICE_DATA_TICK_RECORD_RESPONSE: u16 = 804;
    pub const HISTORICAL_PRICE_DATA_RESPONSE_TRAILER: u16 = 807;

    // Historical market depth data
    pub const HISTORICAL_MARKET_DEPTH_DATA_REQUEST: u16 = 900;
    pub const HISTORICAL_MARKET_DEPTH_DATA_RESPONSE_HEADER: u16 = 901;
    pub const HISTORICAL_MARKET_DEPTH_DATA_REJECT: u16 = 902;
    pub const HISTORICAL_MARKET_DEPTH_DATA_RECORD_RESPONSE: u16 = 903;

    //==========================================================================
    // Enums
    //==========================================================================

    #[repr(i32)]
    #[derive(KnownLayout, Immutable, TryFromBytes, IntoBytes, Debug, Clone, Copy, PartialEq, Eq)]
    pub enum EncodingEnum {
        BINARY_ENCODING = 0,
        BINARY_WITH_VARIABLE_LENGTH_STRINGS = 1,
        JSON_ENCODING = 2,
        JSON_COMPACT_ENCODING = 3,
        PROTOCOL_BUFFERS = 4,
    }

    #[repr(i32)]
    #[derive(KnownLayout, Immutable, TryFromBytes, IntoBytes, Debug, Clone, Copy, PartialEq, Eq)]
    pub enum LogonStatusEnum {
        LOGON_SUCCESS = 1,
        LOGON_ERROR = 2,
        LOGON_ERROR_NO_RECONNECT = 3,
        LOGON_RECONNECT_NEW_ADDRESS = 4,
    }

    #[repr(i32)]
    #[derive(KnownLayout, Immutable, TryFromBytes, IntoBytes, Debug, Clone, Copy, PartialEq, Eq)]
    pub enum RequestActionEnum {
        SUBSCRIBE = 1,
        UNSUBSCRIBE = 2,
        SNAPSHOT = 3,
        SNAPSHOT_WITH_INTERVAL_UPDATES = 4,
    }

    #[repr(i8)]
    #[derive(KnownLayout, Immutable, Debug, Clone, Copy, PartialEq, Eq)]
    pub enum UnbundledTradeIndicatorEnum {
        UNBUNDLED_TRADE_NONE = 0,
        FIRST_SUB_TRADE_OF_UNBUNDLED_TRADE = 1,
        LAST_SUB_TRADE_OF_UNBUNDLED_TRADE = 2,
    }

    #[repr(i32)]
    #[derive(KnownLayout, Immutable, TryFromBytes, IntoBytes, Debug, Clone, Copy, PartialEq, Eq)]
    pub enum OrderStatusEnum {
        ORDER_STATUS_UNSPECIFIED = 0,
        ORDER_STATUS_ORDER_SENT = 1,
        ORDER_STATUS_PENDING_OPEN = 2,
        ORDER_STATUS_PENDING_CHILD = 3,
        ORDER_STATUS_OPEN = 4,
        ORDER_STATUS_PENDING_CANCEL_REPLACE = 5,
        ORDER_STATUS_PENDING_CANCEL = 6,
        ORDER_STATUS_FILLED = 7,
        ORDER_STATUS_CANCELED = 8,
        ORDER_STATUS_REJECTED = 9,
        ORDER_STATUS_PARTIALLY_FILLED = 10,
    }

    #[repr(i32)]
    #[derive(KnownLayout, Immutable, TryFromBytes, IntoBytes, Debug, Clone, Copy, PartialEq, Eq)]
    pub enum OrderUpdateReasonEnum {
        ORDER_UPDATE_REASON_UNSET = 0,
        OPEN_ORDERS_REQUEST_RESPONSE = 1,
        NEW_ORDER_ACCEPTED = 2,
        GENERAL_ORDER_UPDATE = 3,
        ORDER_FILLED = 4,
        ORDER_FILLED_PARTIALLY = 5,
        ORDER_CANCELED = 6,
        ORDER_CANCEL_REPLACE_COMPLETE = 7,
        NEW_ORDER_REJECTED = 8,
        ORDER_CANCEL_REJECTED = 9,
        ORDER_CANCEL_REPLACE_REJECTED = 10,
    }

    #[repr(u8)]
    #[derive(KnownLayout, Immutable, TryFromBytes, IntoBytes, Debug, Clone, Copy, PartialEq, Eq)]
    pub enum AtBidOrAskEnum8 {
        BID_ASK_UNSET_8 = 0,
        AT_BID_8 = 1,
        AT_ASK_8 = 2,
    }

    #[repr(u16)]
    #[derive(KnownLayout, Immutable, Debug, Clone, Copy, PartialEq, Eq)]
    pub enum AtBidOrAskEnum {
        BID_ASK_UNSET = 0,
        AT_BID = 1,
        AT_ASK = 2,
    }

    #[repr(u8)]
    #[derive(KnownLayout, Immutable, TryFromBytes, IntoBytes, Debug, Clone, Copy, PartialEq, Eq)]
    pub enum MarketDepthUpdateTypeEnum {
        MARKET_DEPTH_UNSET = 0,
        MARKET_DEPTH_INSERT_UPDATE_LEVEL = 1,
        MARKET_DEPTH_DELETE_LEVEL = 2,
    }

    #[repr(u8)]
    #[derive(KnownLayout, Immutable, TryFromBytes, IntoBytes, Debug, Clone, Copy, PartialEq, Eq)]
    pub enum FinalUpdateInBatchEnum {
        FINAL_UPDATE_UNSET = 0,
        FINAL_UPDATE_TRUE = 1,
        FINAL_UPDATE_FALSE = 2,
        FINAL_UPDATE_BEGIN_BATCH = 3,
    }

    #[repr(u8)]
    #[derive(KnownLayout, Immutable, TryFromBytes, IntoBytes, Debug, Clone, Copy, PartialEq, Eq)]
    pub enum MessageSetBoundaryEnum {
        MESSAGE_SET_BOUNDARY_UNSET = 0,
        MESSAGE_SET_BOUNDARY_BEGIN = 1,
        MESSAGE_SET_BOUNDARY_END = 2,
    }

    #[repr(i32)]
    #[derive(KnownLayout, Immutable, TryFromBytes, IntoBytes, Debug, Clone, Copy, PartialEq, Eq)]
    pub enum OrderTypeEnum {
        ORDER_TYPE_UNSET = 0,
        ORDER_TYPE_MARKET = 1,
        ORDER_TYPE_LIMIT = 2,
        ORDER_TYPE_STOP = 3,
        ORDER_TYPE_STOP_LIMIT = 4,
        ORDER_TYPE_MARKET_IF_TOUCHED = 5,
        ORDER_TYPE_LIMIT_IF_TOUCHED = 6,
        ORDER_TYPE_MARKET_LIMIT = 7,
    }

    #[repr(i32)]
    #[derive(KnownLayout, Immutable, TryFromBytes, IntoBytes, Debug, Clone, Copy, PartialEq, Eq)]
    pub enum TimeInForceEnum {
        TIF_UNSET = 0,
        TIF_DAY = 1,
        TIF_GOOD_TILL_CANCELED = 2,
        TIF_GOOD_TILL_DATE_TIME = 3,
        TIF_IMMEDIATE_OR_CANCEL = 4,
        TIF_ALL_OR_NONE = 5,
        TIF_FILL_OR_KILL = 6,
    }

    #[repr(i32)]
    #[derive(KnownLayout, Immutable, TryFromBytes, IntoBytes, Debug, Clone, Copy, PartialEq, Eq)]
    pub enum BuySellEnum {
        BUY_SELL_UNSET = 0,
        BUY = 1,
        SELL = 2,
    }

    #[repr(i32)]
    #[derive(KnownLayout, Immutable, TryFromBytes, IntoBytes, Debug, Clone, Copy, PartialEq, Eq)]
    pub enum OpenCloseTradeEnum {
        TRADE_UNSET = 0,
        TRADE_OPEN = 1,
        TRADE_CLOSE = 2,
    }

    #[repr(i8)]
    #[derive(KnownLayout, Immutable, Debug, Clone, Copy, PartialEq, Eq)]
    pub enum PartialFillHandlingEnum {
        PARTIAL_FILL_UNSET = 0,
        PARTIAL_FILL_HANDLING_REDUCE_QUANTITY = 1,
        PARTIAL_FILL_HANDLING_IMMEDIATE_CANCEL = 2,
    }

    #[repr(i32)]
    #[derive(KnownLayout, Immutable, TryFromBytes, IntoBytes, Debug, Clone, Copy, PartialEq, Eq)]
    pub enum MarketDataFeedStatusEnum {
        MARKET_DATA_FEED_STATUS_UNSET = 0,
        MARKET_DATA_FEED_UNAVAILABLE = 1,
        MARKET_DATA_FEED_AVAILABLE = 2,
    }

    #[repr(i8)]
    #[derive(KnownLayout, Immutable, Debug, Clone, Copy, PartialEq, Eq)]
    pub enum TradingStatusEnum {
        TRADING_STATUS_UNKNOWN = 0,
        TRADING_STATUS_PRE_OPEN = 1,
        TRADING_STATUS_OPEN = 2,
        TRADING_STATUS_CLOSE = 3,
        TRADING_STATUS_TRADING_HALT = 4,
    }

    #[repr(i32)]
    #[derive(KnownLayout, Immutable, TryFromBytes, IntoBytes, Debug, Clone, Copy, PartialEq, Eq)]
    pub enum PriceDisplayFormatEnum {
        PRICE_DISPLAY_FORMAT_UNSET = -1,
        PRICE_DISPLAY_FORMAT_DECIMAL_0 = 0,
        PRICE_DISPLAY_FORMAT_DECIMAL_1 = 1,
        PRICE_DISPLAY_FORMAT_DECIMAL_2 = 2,
        PRICE_DISPLAY_FORMAT_DECIMAL_3 = 3,
        PRICE_DISPLAY_FORMAT_DECIMAL_4 = 4,
        PRICE_DISPLAY_FORMAT_DECIMAL_5 = 5,
        PRICE_DISPLAY_FORMAT_DECIMAL_6 = 6,
        PRICE_DISPLAY_FORMAT_DECIMAL_7 = 7,
        PRICE_DISPLAY_FORMAT_DECIMAL_8 = 8,
        PRICE_DISPLAY_FORMAT_DECIMAL_9 = 9,
        PRICE_DISPLAY_FORMAT_DENOMINATOR_256 = 356,
        PRICE_DISPLAY_FORMAT_DENOMINATOR_128 = 228,
        PRICE_DISPLAY_FORMAT_DENOMINATOR_64 = 164,
        PRICE_DISPLAY_FORMAT_DENOMINATOR_32_EIGHTHS = 140,
        PRICE_DISPLAY_FORMAT_DENOMINATOR_32_QUARTERS = 136,
        PRICE_DISPLAY_FORMAT_DENOMINATOR_32_HALVES = 134,
        PRICE_DISPLAY_FORMAT_DENOMINATOR_32 = 132,
        PRICE_DISPLAY_FORMAT_DENOMINATOR_16 = 116,
        PRICE_DISPLAY_FORMAT_DENOMINATOR_8 = 108,
        PRICE_DISPLAY_FORMAT_DENOMINATOR_4 = 104,
        PRICE_DISPLAY_FORMAT_DENOMINATOR_2 = 102,
    }

    #[repr(i32)]
    #[derive(KnownLayout, Immutable, TryFromBytes, IntoBytes, Debug, Clone, Copy, PartialEq, Eq)]
    pub enum SecurityTypeEnum {
        SECURITY_TYPE_UNSET = 0,
        SECURITY_TYPE_FUTURES = 1,
        SECURITY_TYPE_STOCK = 2,
        SECURITY_TYPE_FOREX = 3,
        SECURITY_TYPE_INDEX = 4,
        SECURITY_TYPE_FUTURES_STRATEGY = 5,
        SECURITY_TYPE_FUTURES_OPTION = 7,
        SECURITY_TYPE_STOCK_OPTION = 6,
        SECURITY_TYPE_INDEX_OPTION = 8,
        SECURITY_TYPE_BOND = 9,
        SECURITY_TYPE_MUTUAL_FUND = 10,
    }

    #[repr(u8)]
    #[derive(KnownLayout, Immutable, TryFromBytes, IntoBytes, Debug, Clone, Copy, PartialEq, Eq)]
    pub enum PutCallEnum {
        PC_UNSET = 0,
        PC_CALL = 1,
        PC_PUT = 2,
    }

    #[repr(i32)]
    #[derive(KnownLayout, Immutable, TryFromBytes, IntoBytes, Debug, Clone, Copy, PartialEq, Eq)]
    pub enum SearchTypeEnum {
        SEARCH_TYPE_UNSET = 0,
        SEARCH_TYPE_BY_SYMBOL = 1,
        SEARCH_TYPE_BY_DESCRIPTION = 2,
    }

    #[repr(i32)]
    #[derive(KnownLayout, Immutable, TryFromBytes, IntoBytes, Debug, Clone, Copy, PartialEq, Eq)]
    pub enum HistoricalDataIntervalEnum {
        INTERVAL_TICK = 0,
        INTERVAL_1_SECOND = 1,
        INTERVAL_2_SECONDS = 2,
        INTERVAL_4_SECONDS = 4,
        INTERVAL_5_SECONDS = 5,
        INTERVAL_10_SECONDS = 10,
        INTERVAL_30_SECONDS = 30,
        INTERVAL_1_MINUTE = 60,
        INTERVAL_5_MINUTE = 300,
        INTERVAL_10_MINUTE = 600,
        INTERVAL_15_MINUTE = 900,
        INTERVAL_30_MINUTE = 1800,
        INTERVAL_1_HOUR = 3600,
        INTERVAL_2_HOURS = 7200,
        INTERVAL_1_DAY = 86400,
        INTERVAL_1_WEEK = 604800,
    }

    #[repr(i16)]
    #[derive(KnownLayout, Immutable, TryFromBytes, IntoBytes, Debug, Clone, Copy, PartialEq, Eq)]
    pub enum HistoricalPriceDataRejectReasonCodeEnum {
        HPDR_UNSET = 0,
        HPDR_UNABLE_TO_SERVE_DATA_RETRY_IN_SPECIFIED_SECONDS = 1,
        HPDR_UNABLE_TO_SERVE_DATA_DO_NOT_RETRY = 2,
        HPDR_DATA_REQUEST_OUTSIDE_BOUNDS_OF_AVAILABLE_DATA = 3,
        HPDR_GENERAL_REJECT_ERROR = 4,
    }

    #[repr(i8)]
    #[derive(KnownLayout, Immutable, Debug, Clone, Copy, PartialEq, Eq)]
    pub enum TradeConditionEnum {
        TRADE_CONDITION_NONE = 0,
        TRADE_CONDITION_NON_LAST_UPDATE_EQUITY_TRADE = 1,
        TRADE_CONDITION_ODD_LOT_EQUITY_TRADE = 2,
    }

    //==========================================================================
    // Structs (pack(8) - Standard Alignment)
    //==========================================================================

    /// Corresponds to s_MessageHeader
    #[repr(C)]
    #[derive(KnownLayout, Immutable, TryFromBytes, IntoBytes, Debug, Clone, Copy)]
    pub struct MessageHeader {
        pub Size: u16,
        pub type_: u16,
    }

    /// Corresponds to s_EncodingRequest
    #[repr(C)]
    #[derive(KnownLayout, Immutable, TryFromBytes, IntoBytes, Debug, Clone, Copy)]
    pub struct EncodingRequest {
        pub Size: u16,
        pub type_: u16,
        pub ProtocolVersion: i32,
        pub Encoding: EncodingEnum,
        pub ProtocolType: [u8; 4],
    }

    /// Corresponds to s_EncodingResponse
    #[repr(C)]
    #[derive(KnownLayout, Immutable, TryFromBytes, IntoBytes, Debug, Clone, Copy)]
    pub struct EncodingResponse {
        pub Size: u16,
        pub type_: u16,
        pub ProtocolVersion: i32,
        pub Encoding: EncodingEnum,
        pub ProtocolType: [u8; 4],
    }

    /// Corresponds to s_LogonRequest
    #[repr(C)]
    #[derive(KnownLayout, Immutable, TryFromBytes, IntoBytes, Debug, Clone, Copy)]
    pub struct LogonRequest {
        pub Size: u16,
        pub type_: u16,
        pub ProtocolVersion: i32,
        pub Username: [u8; USERNAME_PASSWORD_LENGTH],
        pub Password: [u8; USERNAME_PASSWORD_LENGTH],
        pub GeneralTextData: [u8; GENERAL_IDENTIFIER_LENGTH],
        pub Integer_1: i32,
        pub Integer_2: i32,
        pub HeartbeatIntervalInSeconds: i32,
        pub Unused1: i32,
        pub TradeAccount: [u8; TRADE_ACCOUNT_LENGTH],
        pub HardwareIdentifier: [u8; GENERAL_IDENTIFIER_LENGTH],
        pub ClientName: [u8; 32],
        pub MarketDataTransmissionInterval: i32,
    }

    /// Corresponds to s_LogonResponse
    #[repr(C)]
    #[derive(KnownLayout, Immutable, TryFromBytes, IntoBytes, Debug, Clone, Copy)]
    pub struct LogonResponse {
        pub Size: u16,
        pub type_: u16,
        pub ProtocolVersion: i32,
        pub Result: LogonStatusEnum,
        pub ResultText: [u8; TEXT_DESCRIPTION_LENGTH],
        pub ReconnectAddress: [u8; 64],
        pub Integer_1: i32,
        pub ServerName: [u8; 60],
        pub MarketDepthUpdatesBestBidAndAsk: u8,
        pub TradingIsSupported: u8,
        pub OCOOrdersSupported: u8,
        pub OrderCancelReplaceSupported: u8,
        pub SymbolExchangeDelimiter: [u8; SYMBOL_EXCHANGE_DELIMITER_LENGTH],
        pub SecurityDefinitionsSupported: u8,
        pub HistoricalPriceDataSupported: u8,
        pub ResubscribeWhenMarketDataFeedAvailable: u8,
        pub MarketDepthIsSupported: u8,
        pub OneHistoricalPriceDataRequestPerConnection: u8,
        pub BracketOrdersSupported: u8,
        pub Unused_1: u8,
        pub UsesMultiplePositionsPerSymbolAndTradeAccount: u8,
        pub MarketDataSupported: u8,
    }

    /// Corresponds to s_Logoff
    #[repr(C)]
    #[derive(KnownLayout, Immutable, TryFromBytes, IntoBytes, Debug, Clone, Copy)]
    pub struct Logoff {
        pub Size: u16,
        pub type_: u16,
        pub Reason: [u8; TEXT_DESCRIPTION_LENGTH],
        pub DoNotReconnect: u8,
    }

    /// Corresponds to s_Heartbeat
    #[repr(C)]
    #[derive(KnownLayout, Immutable, TryFromBytes, IntoBytes, Debug, Clone, Copy)]
    pub struct Heartbeat {
        pub Size: u16,
        pub type_: u16,
        pub NumDroppedMessages: u32,
        pub CurrentDateTime: t_DateTime,
    }

    /// Corresponds to s_MarketDataFeedStatus
    #[repr(C)]
    #[derive(KnownLayout, Immutable, TryFromBytes, IntoBytes, Debug, Clone, Copy)]
    pub struct MarketDataFeedStatus {
        pub Size: u16,
        pub type_: u16,
        pub Status: MarketDataFeedStatusEnum,
    }

    /// Corresponds to s_MarketDataFeedSymbolStatus
    #[repr(C)]
    #[derive(KnownLayout, Immutable, TryFromBytes, IntoBytes, Debug, Clone, Copy)]
    pub struct MarketDataFeedSymbolStatus {
        pub Size: u16,
        pub type_: u16,
        pub SymbolID: u32,
        pub Status: MarketDataFeedStatusEnum,
    }

    /// Corresponds to s_TradingSymbolStatus
    #[repr(C)]
    #[derive(KnownLayout, Immutable, TryFromBytes, IntoBytes, Debug, Clone, Copy)]
    pub struct TradingSymbolStatus {
        pub Size: u16,
        pub type_: u16,
        pub SymbolID: u32,
        pub Status: TradingStatusEnum,
    }

    /// Corresponds to s_MarketDataRequest
    #[repr(C)]
    #[derive(KnownLayout, Immutable, TryFromBytes, IntoBytes, Debug, Clone, Copy)]
    pub struct MarketDataRequest {
        pub Size: u16,
        pub type_: u16,
        pub RequestAction: RequestActionEnum,
        pub SymbolID: u32,
        pub Symbol: [u8; SYMBOL_LENGTH],
        pub Exchange: [u8; EXCHANGE_LENGTH],
        pub IntervalForSnapshotUpdatesInMilliseconds: u32,
    }

    /// Corresponds to s_MarketDepthRequest
    #[repr(C)]
    #[derive(KnownLayout, Immutable, TryFromBytes, IntoBytes, Debug, Clone, Copy)]
    pub struct MarketDepthRequest {
        pub Size: u16,
        pub type_: u16,
        pub RequestAction: RequestActionEnum,
        pub SymbolID: u32,
        pub Symbol: [u8; SYMBOL_LENGTH],
        pub Exchange: [u8; EXCHANGE_LENGTH],
        pub NumLevels: i32,
    }

    /// Corresponds to s_MarketDataReject
    #[repr(C)]
    #[derive(KnownLayout, Immutable, TryFromBytes, IntoBytes, Debug, Clone, Copy)]
    pub struct MarketDataReject {
        pub Size: u16,
        pub type_: u16,
        pub SymbolID: u32,
        pub RejectText: [u8; TEXT_DESCRIPTION_LENGTH],
    }

    /// Corresponds to s_MarketDataSnapshot
    #[repr(C)]
    #[derive(KnownLayout, Immutable, TryFromBytes, IntoBytes, Debug, Clone, Copy)]
    pub struct MarketDataSnapshot {
        pub Size: u16,
        pub type_: u16,
        pub SymbolID: u32,
        pub SessionSettlementPrice: f64,
        pub SessionOpenPrice: f64,
        pub SessionHighPrice: f64,
        pub SessionLowPrice: f64,
        pub SessionVolume: f64,
        pub SessionNumTrades: u32,
        pub OpenInterest: u32,
        pub BidPrice: f64,
        pub AskPrice: f64,
        pub AskQuantity: f64,
        pub BidQuantity: f64,
        pub LastTradePrice: f64,
        pub LastTradeVolume: f64,
        pub LastTradeDateTime: t_DateTimeWithMilliseconds,
        pub BidAskDateTime: t_DateTimeWithMilliseconds,
        pub SessionSettlementDateTime: t_DateTime4Byte,
        pub TradingSessionDate: t_DateTime4Byte,
        pub TradingStatus: TradingStatusEnum,
        pub MarketDepthUpdateDateTime: t_DateTimeWithMilliseconds,
    }

    /// Corresponds to s_MarketDepthSnapshotLevel
    #[repr(C)]
    #[derive(KnownLayout, Immutable, TryFromBytes, IntoBytes, Debug, Clone, Copy)]
    pub struct MarketDepthSnapshotLevel {
        pub Size: u16,
        pub type_: u16,
        pub SymbolID: u32,
        pub Side: AtBidOrAskEnum,
        pub Price: f64,
        pub Quantity: f64,
        pub Level: u16,
        pub IsFirstMessageInBatch: u8,
        pub IsLastMessageInBatch: u8,
        pub DateTime: t_DateTimeWithMilliseconds,
        pub NumOrders: u32,
    }

    //==========================================================================
    // Structs (pack(1) - Packed Alignment)
    //==========================================================================

    /// Corresponds to s_MarketDepthSnapshotLevelFloat
    #[repr(C, packed(1))]
    #[derive(KnownLayout, Immutable, TryFromBytes, IntoBytes, Unaligned, Debug, Clone, Copy)]
    pub struct MarketDepthSnapshotLevelFloat {
        pub Size: u16,
        pub type_: u16,
        pub SymbolID: u32,
        pub Price: f32,
        pub Quantity: f32,
        pub NumOrders: u32,
        pub Level: u16,
        pub Side: AtBidOrAskEnum8,
        pub FinalUpdateInBatch: FinalUpdateInBatchEnum,
    }

    //==========================================================================
    // Structs (pack(8) - Standard Alignment)
    //==========================================================================

    /// Corresponds to s_MarketDepthUpdateLevel
    #[repr(C)]
    #[derive(KnownLayout, Immutable, TryFromBytes, IntoBytes, Debug, Clone, Copy)]
    pub struct MarketDepthUpdateLevel {
        pub Size: u16,
        pub type_: u16,
        pub SymbolID: u32,
        pub Side: AtBidOrAskEnum,
        pub Price: f64,
        pub Quantity: f64,
        pub UpdateType: MarketDepthUpdateTypeEnum,
        pub DateTime: t_DateTimeWithMilliseconds,
        pub NumOrders: u32,
        pub FinalUpdateInBatch: FinalUpdateInBatchEnum,
        pub Level: u16,
    }

    //==========================================================================
    // Structs (pack(1) - Packed Alignment)
    //==========================================================================

    /// Corresponds to s_MarketDepthUpdateLevelFloatWithMilliseconds
    #[repr(C, packed(1))]
    #[derive(KnownLayout, Immutable, TryFromBytes, IntoBytes, Unaligned, Debug, Clone, Copy)]
    pub struct MarketDepthUpdateLevelFloatWithMilliseconds {
        pub Size: u16,
        pub type_: u16,
        pub SymbolID: u32,
        pub DateTime: t_DateTimeWithMillisecondsInt,
        pub Price: f32,
        pub Quantity: f32,
        pub Side: AtBidOrAskEnum8,
        pub UpdateType: MarketDepthUpdateTypeEnum,
        pub NumOrders: u16,
        pub FinalUpdateInBatch: FinalUpdateInBatchEnum,
        pub Level: u16,
    }

    /// Corresponds to s_MarketDepthUpdateLevelNoTimestamp
    #[repr(C, packed(1))]
    #[derive(KnownLayout, Immutable, TryFromBytes, IntoBytes, Unaligned, Debug, Clone, Copy)]
    pub struct MarketDepthUpdateLevelNoTimestamp {
        pub Size: u16,
        pub type_: u16,
        pub SymbolID: u32,
        pub Price: f32,
        pub Quantity: f32,
        pub NumOrders: u16,
        pub Side: AtBidOrAskEnum8,                 // Mapped from int8_t
        pub UpdateType: MarketDepthUpdateTypeEnum, // Mapped from int8_t
        pub FinalUpdateInBatch: FinalUpdateInBatchEnum,
        pub Level: u16,
    }

    /// Corresponds to s_MarketDataUpdateTradeNoTimestamp
    #[repr(C, packed(1))]
    #[derive(KnownLayout, Immutable, TryFromBytes, IntoBytes, Unaligned, Debug, Clone, Copy)]
    pub struct MarketDataUpdateTradeNoTimestamp {
        pub Size: u16,
        pub type_: u16,
        pub SymbolID: u32,
        pub Price: f32,
        pub Volume: u32,
        pub AtBidOrAsk: AtBidOrAskEnum8,
        pub UnbundledTradeIndicator: UnbundledTradeIndicatorEnum,
        pub TradeCondition: TradeConditionEnum,
    }

    //==========================================================================
    // Structs (pack(8) - Standard Alignment)
    //==========================================================================

    /// Corresponds to s_MarketDataUpdateSessionSettlement
    #[repr(C)]
    #[derive(KnownLayout, Immutable, TryFromBytes, IntoBytes, Debug, Clone, Copy)]
    pub struct MarketDataUpdateSessionSettlement {
        pub Size: u16,
        pub type_: u16,
        pub SymbolID: u32,
        pub Price: f64,
        pub DateTime: t_DateTime4Byte,
    }

    /// Corresponds to s_MarketDataUpdateSessionOpen
    #[repr(C)]
    #[derive(KnownLayout, Immutable, TryFromBytes, IntoBytes, Debug, Clone, Copy)]
    pub struct MarketDataUpdateSessionOpen {
        pub Size: u16,
        pub type_: u16,
        pub SymbolID: u32,
        pub Price: f64,
        pub TradingSessionDate: t_DateTime4Byte,
    }

    /// Corresponds to s_MarketDataUpdateSessionNumTrades
    #[repr(C)]
    #[derive(KnownLayout, Immutable, TryFromBytes, IntoBytes, Debug, Clone, Copy)]
    pub struct MarketDataUpdateSessionNumTrades {
        pub Size: u16,
        pub type_: u16,
        pub SymbolID: u32,
        pub NumTrades: i32,
        pub TradingSessionDate: t_DateTime4Byte,
    }

    /// Corresponds to s_MarketDataUpdateTradingSessionDate
    #[repr(C)]
    #[derive(KnownLayout, Immutable, TryFromBytes, IntoBytes, Debug, Clone, Copy)]
    pub struct MarketDataUpdateTradingSessionDate {
        pub Size: u16,
        pub type_: u16,
        pub SymbolID: u32,
        pub Date: t_DateTime4Byte,
    }

    /// Corresponds to s_MarketDepthReject
    #[repr(C)]
    #[derive(KnownLayout, Immutable, TryFromBytes, IntoBytes, Debug, Clone, Copy)]
    pub struct MarketDepthReject {
        pub Size: u16,
        pub type_: u16,
        pub SymbolID: u32,
        pub RejectText: [u8; TEXT_DESCRIPTION_LENGTH],
    }

    /// Corresponds to s_MarketDataUpdateTrade
    #[repr(C)]
    #[derive(KnownLayout, Immutable, TryFromBytes, IntoBytes, Debug, Clone, Copy)]
    pub struct MarketDataUpdateTrade {
        pub Size: u16,
        pub type_: u16,
        pub SymbolID: u32,
        pub AtBidOrAsk: AtBidOrAskEnum,
        pub Price: f64,
        pub Volume: f64,
        pub DateTime: t_DateTimeWithMilliseconds,
    }

    /// Corresponds to s_MarketDataUpdateTradeWithUnbundledIndicator
    #[repr(C)]
    #[derive(KnownLayout, Immutable, TryFromBytes, IntoBytes, Debug, Clone, Copy)]
    pub struct MarketDataUpdateTradeWithUnbundledIndicator {
        pub Size: u16,
        pub type_: u16,
        pub SymbolID: u32,
        pub AtBidOrAsk: AtBidOrAskEnum8,
        pub UnbundledTradeIndicator: UnbundledTradeIndicatorEnum,
        pub TradeCondition: u8,
        pub Reserve_1: u8,
        pub Reserve_2: u32,
        pub Price: f64,
        pub Volume: u32,
        pub Reserve_3: u32,
        pub DateTime: t_DateTimeWithMilliseconds,
    }

    //==========================================================================
    // Structs (pack(1) - Packed Alignment)
    //==========================================================================

    /// Corresponds to s_MarketDataUpdateTradeWithUnbundledIndicator2
    #[repr(C, packed(1))]
    #[derive(KnownLayout, Immutable, TryFromBytes, IntoBytes, Unaligned, Debug, Clone, Copy)]
    pub struct MarketDataUpdateTradeWithUnbundledIndicator2 {
        pub Size: u16,
        pub type_: u16,
        pub SymbolID: u32,
        pub Price: f32,
        pub Volume: u32,
        pub DateTime: t_DateTimeWithMicrosecondsInt,
        pub AtBidOrAsk: AtBidOrAskEnum8,
        pub UnbundledTradeIndicator: UnbundledTradeIndicatorEnum,
        pub TradeCondition: TradeConditionEnum,
    }

    //==========================================================================
    // Structs (pack(8) - Standard Alignment)
    //==========================================================================

    /// Corresponds to s_MarketDataUpdateBidAsk
    #[repr(C)]
    #[derive(KnownLayout, Immutable, TryFromBytes, IntoBytes, Debug, Clone, Copy)]
    pub struct MarketDataUpdateBidAsk {
        pub Size: u16,
        pub type_: u16,
        pub SymbolID: u32,
        pub BidPrice: f64,
        pub BidQuantity: f32,
        pub AskPrice: f64,
        pub AskQuantity: f32,
        pub DateTime: t_DateTime4Byte,
    }

    /// Corresponds to s_MarketDataUpdateBidAskCompact
    #[repr(C)]
    #[derive(KnownLayout, Immutable, TryFromBytes, IntoBytes, Debug, Clone, Copy)]
    pub struct MarketDataUpdateBidAskCompact {
        pub Size: u16,
        pub type_: u16,
        pub BidPrice: f32,
        pub BidQuantity: f32,
        pub AskPrice: f32,
        pub AskQuantity: f32,
        pub DateTime: t_DateTime4Byte,
        pub SymbolID: u32,
    }

    //==========================================================================
    // Structs (pack(1) - Packed Alignment)
    //==========================================================================

    /// Corresponds to s_MarketDataUpdateBidAskFloatWithMicroseconds
    #[repr(C, packed(1))]
    #[derive(KnownLayout, Immutable, TryFromBytes, IntoBytes, Unaligned, Debug, Clone, Copy)]
    pub struct MarketDataUpdateBidAskFloatWithMicroseconds {
        pub Size: u16,
        pub type_: u16,
        pub SymbolID: u32,
        pub BidPrice: f32,
        pub BidQuantity: f32,
        pub AskPrice: f32,
        pub AskQuantity: f32,
        pub DateTime: t_DateTimeWithMicrosecondsInt,
    }

    /// Corresponds to s_MarketDataUpdateBidAskNoTimeStamp
    #[repr(C, packed(1))]
    #[derive(KnownLayout, Immutable, TryFromBytes, IntoBytes, Unaligned, Debug, Clone, Copy)]
    pub struct MarketDataUpdateBidAskNoTimeStamp {
        pub Size: u16,
        pub type_: u16,
        pub SymbolID: u32,
        pub BidPrice: f32,
        pub BidQuantity: u32,
        pub AskPrice: f32,
        pub AskQuantity: u32,
    }

    //==========================================================================
    // Structs (pack(8) - Standard Alignment)
    //==========================================================================

    /// Corresponds to s_MarketDataUpdateTradeCompact
    #[repr(C)]
    #[derive(KnownLayout, Immutable, TryFromBytes, IntoBytes, Debug, Clone, Copy)]
    pub struct MarketDataUpdateTradeCompact {
        pub Size: u16,
        pub type_: u16,
        pub Price: f32,
        pub Volume: f32,
        pub DateTime: t_DateTime4Byte,
        pub SymbolID: u32,
        pub AtBidOrAsk: AtBidOrAskEnum,
    }

    /// Corresponds to s_MarketDataUpdateSessionVolume
    #[repr(C)]
    #[derive(KnownLayout, Immutable, TryFromBytes, IntoBytes, Debug, Clone, Copy)]
    pub struct MarketDataUpdateSessionVolume {
        pub Size: u16,
        pub type_: u16,
        pub SymbolID: u32,
        pub Volume: f64,
        pub TradingSessionDate: t_DateTime4Byte,
        pub IsFinalSessionVolume: u8,
    }

    /// Corresponds to s_MarketDataUpdateOpenInterest
    #[repr(C)]
    #[derive(KnownLayout, Immutable, TryFromBytes, IntoBytes, Debug, Clone, Copy)]
    pub struct MarketDataUpdateOpenInterest {
        pub Size: u16,
        pub type_: u16,
        pub SymbolID: u32,
        pub OpenInterest: u32,
        pub TradingSessionDate: t_DateTime4Byte,
    }

    /// Corresponds to s_MarketDataUpdateSessionHigh
    #[repr(C)]
    #[derive(KnownLayout, Immutable, TryFromBytes, IntoBytes, Debug, Clone, Copy)]
    pub struct MarketDataUpdateSessionHigh {
        pub Size: u16,
        pub type_: u16,
        pub SymbolID: u32,
        pub Price: f64,
        pub TradingSessionDate: t_DateTime4Byte,
    }

    /// Corresponds to s_MarketDataUpdateSessionLow
    #[repr(C)]
    #[derive(KnownLayout, Immutable, TryFromBytes, IntoBytes, Debug, Clone, Copy)]
    pub struct MarketDataUpdateSessionLow {
        pub Size: u16,
        pub type_: u16,
        pub SymbolID: u32,
        pub Price: f64,
        pub TradingSessionDate: t_DateTime4Byte,
    }

    /// Corresponds to s_MarketDataUpdateLastTradeSnapshot
    #[repr(C)]
    #[derive(KnownLayout, Immutable, TryFromBytes, IntoBytes, Debug, Clone, Copy)]
    pub struct MarketDataUpdateLastTradeSnapshot {
        pub Size: u16,
        pub type_: u16,
        pub SymbolID: u32,
        pub LastTradePrice: f64,
        pub LastTradeVolume: f64,
        pub LastTradeDateTime: t_DateTimeWithMilliseconds,
    }

    //==========================================================================
    // Structs (pack(1) - Packed Alignment)
    //==========================================================================

    /// Corresponds to s_MarketOrdersRequest
    #[repr(C, packed(1))]
    #[derive(KnownLayout, Immutable, TryFromBytes, IntoBytes, Unaligned, Debug, Clone, Copy)]
    pub struct MarketOrdersRequest {
        pub Size: u16,
        pub type_: u16,
        pub RequestAction: RequestActionEnum,
        pub SymbolID: u32,
        pub Symbol: [u8; SYMBOL_LENGTH],
        pub Exchange: [u8; EXCHANGE_LENGTH],
        pub SendQuantitiesGreaterOrEqualTo: u32,
    }

    /// Corresponds to s_MarketOrdersReject
    #[repr(C, packed(1))]
    #[derive(KnownLayout, Immutable, TryFromBytes, IntoBytes, Unaligned, Debug, Clone, Copy)]
    pub struct MarketOrdersReject {
        pub Size: u16,
        pub type_: u16,
        pub SymbolID: u32,
        pub RejectText: [u8; TEXT_DESCRIPTION_LENGTH],
    }

    /// Corresponds to s_MarketOrdersAdd
    #[repr(C, packed(1))]
    #[derive(KnownLayout, Immutable, TryFromBytes, IntoBytes, Unaligned, Debug, Clone, Copy)]
    pub struct MarketOrdersAdd {
        pub Size: u16,
        pub type_: u16,
        pub SymbolID: u32,
        pub Side: BuySellEnum,
        pub Quantity: u32,
        pub Price: f64,
        pub OrderID: u64,
        pub DateTime: t_DateTimeWithMicrosecondsInt,
    }

    /// Corresponds to s_MarketOrdersModify
    #[repr(C, packed(1))]
    #[derive(KnownLayout, Immutable, TryFromBytes, IntoBytes, Unaligned, Debug, Clone, Copy)]
    pub struct MarketOrdersModify {
        pub Size: u16,
        pub type_: u16,
        pub SymbolID: u32,
        pub Side: BuySellEnum,
        pub Quantity: u32,
        pub Price: f64,
        pub OrderID: u64,
        pub PriorPrice: f64,
        pub PriorQuantity: u32,
        pub PriorOrderID: u64,
        pub DateTime: t_DateTimeWithMicrosecondsInt,
    }

    /// Corresponds to s_MarketOrdersRemove
    #[repr(C, packed(1))]
    #[derive(KnownLayout, Immutable, TryFromBytes, IntoBytes, Unaligned, Debug, Clone, Copy)]
    pub struct MarketOrdersRemove {
        pub Size: u16,
        pub type_: u16,
        pub SymbolID: u32,
        pub Quantity: u32,
        pub Price: f64,
        pub OrderID: u64,
        pub DateTime: t_DateTimeWithMicrosecondsInt,
        pub Side: BuySellEnum,
    }

    /// Corresponds to s_MarketOrdersSnapshotMessageBoundary
    #[repr(C, packed(1))]
    #[derive(KnownLayout, Immutable, TryFromBytes, IntoBytes, Unaligned, Debug, Clone, Copy)]
    pub struct MarketOrdersSnapshotMessageBoundary {
        pub Size: u16,
        pub type_: u16,
        pub SymbolID: u32,
        pub MessageBoundary: MessageSetBoundaryEnum,
    }

    //==========================================================================
    // Structs (pack(8) - Standard Alignment)
    //==========================================================================

    /// Corresponds to s_SubmitNewSingleOrder
    #[repr(C)]
    #[derive(KnownLayout, Immutable, TryFromBytes, IntoBytes, Debug, Clone, Copy)]
    pub struct SubmitNewSingleOrder {
        pub Size: u16,
        pub type_: u16,
        pub Symbol: [u8; SYMBOL_LENGTH],
        pub Exchange: [u8; EXCHANGE_LENGTH],
        pub TradeAccount: [u8; TRADE_ACCOUNT_LENGTH],
        pub ClientOrderID: [u8; ORDER_ID_LENGTH],
        pub OrderType: OrderTypeEnum,
        pub BuySell: BuySellEnum,
        pub Price1: f64,
        pub Price2: f64,
        pub Quantity: f64,
        pub TimeInForce: TimeInForceEnum,
        pub GoodTillDateTime: t_DateTime,
        pub IsAutomatedOrder: u8,
        pub IsParentOrder: u8,
        pub FreeFormText: [u8; ORDER_FREE_FORM_TEXT_LENGTH],
        pub OpenOrClose: OpenCloseTradeEnum,
        pub MaxShowQuantity: f64,
        pub Price1AsString: [u8; PRICE_STRING_LENGTH],
        pub Price2AsString: [u8; PRICE_STRING_LENGTH],
        pub IntendedPositionQuantity: f64,
    }

    /// Corresponds to s_SubmitFlattenPositionOrder
    #[repr(C)]
    #[derive(KnownLayout, Immutable, TryFromBytes, IntoBytes, Debug, Clone, Copy)]
    pub struct SubmitFlattenPositionOrder {
        pub Size: u16,
        pub type_: u16,
        pub Symbol: [u8; SYMBOL_LENGTH],
        pub Exchange: [u8; EXCHANGE_LENGTH],
        pub TradeAccount: [u8; TRADE_ACCOUNT_LENGTH],
        pub ClientOrderID: [u8; ORDER_ID_LENGTH],
        pub FreeFormText: [u8; ORDER_FREE_FORM_TEXT_LENGTH],
        pub IsAutomatedOrder: u8,
    }

    /// Corresponds to s_CancelReplaceOrder
    #[repr(C)]
    #[derive(KnownLayout, Immutable, TryFromBytes, IntoBytes, Debug, Clone, Copy)]
    pub struct CancelReplaceOrder {
        pub Size: u16,
        pub type_: u16,
        pub ServerOrderID: [u8; ORDER_ID_LENGTH],
        pub ClientOrderID: [u8; ORDER_ID_LENGTH],
        pub Price1: f64,
        pub Price2: f64,
        pub Quantity: f64,
        pub Price1IsSet: u8,
        pub Price2IsSet: u8,
        pub Unused: i32,
        pub TimeInForce: TimeInForceEnum,
        pub GoodTillDateTime: t_DateTime,
        pub UpdatePrice1OffsetToParent: u8,
        pub TradeAccount: [u8; TRADE_ACCOUNT_LENGTH],
        pub Price1AsString: [u8; PRICE_STRING_LENGTH],
        pub Price2AsString: [u8; PRICE_STRING_LENGTH],
    }

    /// Corresponds to s_CancelOrder
    #[repr(C)]
    #[derive(KnownLayout, Immutable, TryFromBytes, IntoBytes, Debug, Clone, Copy)]
    pub struct CancelOrder {
        pub Size: u16,
        pub type_: u16,
        pub ServerOrderID: [u8; ORDER_ID_LENGTH],
        pub ClientOrderID: [u8; ORDER_ID_LENGTH],
        pub TradeAccount: [u8; TRADE_ACCOUNT_LENGTH],
    }

    /// Corresponds to s_SubmitNewOCOOrder
    #[repr(C)]
    #[derive(KnownLayout, Immutable, TryFromBytes, IntoBytes, Debug, Clone, Copy)]
    pub struct SubmitNewOCOOrder {
        pub Size: u16,
        pub type_: u16,
        pub Symbol: [u8; SYMBOL_LENGTH],
        pub Exchange: [u8; EXCHANGE_LENGTH],
        pub ClientOrderID_1: [u8; ORDER_ID_LENGTH],
        pub OrderType_1: OrderTypeEnum,
        pub BuySell_1: BuySellEnum,
        pub Price1_1: f64,
        pub Price2_1: f64,
        pub Quantity_1: f64,
        pub ClientOrderID_2: [u8; ORDER_ID_LENGTH],
        pub OrderType_2: OrderTypeEnum,
        pub BuySell_2: BuySellEnum,
        pub Price1_2: f64,
        pub Price2_2: f64,
        pub Quantity_2: f64,
        pub TimeInForce: TimeInForceEnum,
        pub GoodTillDateTime: t_DateTime,
        pub TradeAccount: [u8; TRADE_ACCOUNT_LENGTH],
        pub IsAutomatedOrder: u8,
        pub ParentTriggerClientOrderID: [u8; ORDER_ID_LENGTH],
        pub FreeFormText: [u8; ORDER_FREE_FORM_TEXT_LENGTH],
        pub OpenOrClose: OpenCloseTradeEnum,
        pub PartialFillHandling: PartialFillHandlingEnum,
        pub UseOffsets: u8,
        pub OffsetFromParent1: f64,
        pub OffsetFromParent2: f64,
        pub MaintainSamePricesOnParentFill: u8,
        pub Price1_1AsString: [u8; PRICE_STRING_LENGTH],
        pub Price2_1AsString: [u8; PRICE_STRING_LENGTH],
        pub Price1_2AsString: [u8; PRICE_STRING_LENGTH],
        pub Price2_2AsString: [u8; PRICE_STRING_LENGTH],
    }

    /// Corresponds to s_OpenOrdersRequest
    #[repr(C)]
    #[derive(KnownLayout, Immutable, TryFromBytes, IntoBytes, Debug, Clone, Copy)]
    pub struct OpenOrdersRequest {
        pub Size: u16,
        pub type_: u16,
        pub RequestID: i32,
        pub RequestAllOrders: i32,
        pub ServerOrderID: [u8; ORDER_ID_LENGTH],
        pub TradeAccount: [u8; TRADE_ACCOUNT_LENGTH],
    }

    /// Corresponds to s_HistoricalOrderFillsRequest
    #[repr(C)]
    #[derive(KnownLayout, Immutable, TryFromBytes, IntoBytes, Debug, Clone, Copy)]
    pub struct HistoricalOrderFillsRequest {
        pub Size: u16,
        pub type_: u16,
        pub RequestID: i32,
        pub ServerOrderID: [u8; ORDER_ID_LENGTH],
        pub NumberOfDays: i32,
        pub TradeAccount: [u8; TRADE_ACCOUNT_LENGTH],
        pub StartDateTime: t_DateTime,
    }

    /// Corresponds to s_HistoricalOrderFillsReject
    #[repr(C)]
    #[derive(KnownLayout, Immutable, TryFromBytes, IntoBytes, Debug, Clone, Copy)]
    pub struct HistoricalOrderFillsReject {
        pub Size: u16,
        pub type_: u16,
        pub RequestID: i32,
        pub RejectText: [u8; TEXT_DESCRIPTION_LENGTH],
    }

    /// Corresponds to s_CurrentPositionsRequest
    #[repr(C)]
    #[derive(KnownLayout, Immutable, TryFromBytes, IntoBytes, Debug, Clone, Copy)]
    pub struct CurrentPositionsRequest {
        pub Size: u16,
        pub type_: u16,
        pub RequestID: i32,
        pub TradeAccount: [u8; TRADE_ACCOUNT_LENGTH],
    }

    /// Corresponds to s_CurrentPositionsReject
    #[repr(C)]
    #[derive(KnownLayout, Immutable, TryFromBytes, IntoBytes, Debug, Clone, Copy)]
    pub struct CurrentPositionsReject {
        pub Size: u16,
        pub type_: u16,
        pub RequestID: i32,
        pub RejectText: [u8; TEXT_DESCRIPTION_LENGTH],
    }

    /// Corresponds to s_OrderUpdate
    #[repr(C)]
    #[derive(KnownLayout, Immutable, TryFromBytes, IntoBytes, Debug, Clone, Copy)]
    pub struct OrderUpdate {
        pub Size: u16,
        pub type_: u16,
        pub RequestID: i32,
        pub TotalNumMessages: i32,
        pub MessageNumber: i32,
        pub Symbol: [u8; SYMBOL_LENGTH],
        pub Exchange: [u8; EXCHANGE_LENGTH],
        pub PreviousServerOrderID: [u8; ORDER_ID_LENGTH],
        pub ServerOrderID: [u8; ORDER_ID_LENGTH],
        pub ClientOrderID: [u8; ORDER_ID_LENGTH],
        pub ExchangeOrderID: [u8; ORDER_ID_LENGTH],
        pub OrderStatus: OrderStatusEnum,
        pub OrderUpdateReason: OrderUpdateReasonEnum,
        pub OrderType: OrderTypeEnum,
        pub BuySell: BuySellEnum,
        pub Price1: f64,
        pub Price2: f64,
        pub TimeInForce: TimeInForceEnum,
        pub GoodTillDateTime: t_DateTime,
        pub OrderQuantity: f64,
        pub FilledQuantity: f64,
        pub RemainingQuantity: f64,
        pub AverageFillPrice: f64,
        pub LastFillPrice: f64,
        pub LastFillDateTime: t_DateTimeWithMillisecondsInt,
        pub LastFillQuantity: f64,
        pub LastFillExecutionID: [u8; 64],
        pub TradeAccount: [u8; TRADE_ACCOUNT_LENGTH],
        pub InfoText: [u8; TEXT_DESCRIPTION_LENGTH],
        pub NoOrders: u8,
        pub ParentServerOrderID: [u8; ORDER_ID_LENGTH],
        pub OCOLinkedOrderServerOrderID: [u8; ORDER_ID_LENGTH],
        pub OpenOrClose: OpenCloseTradeEnum,
        pub PreviousClientOrderID: [u8; ORDER_ID_LENGTH],
        pub FreeFormText: [u8; ORDER_FREE_FORM_TEXT_LENGTH],
        pub OrderReceivedDateTime: t_DateTime,
        pub LatestTransactionDateTime: t_DateTimeWithMilliseconds,
        pub Username: [u8; USERNAME_PASSWORD_LENGTH],
    }

    /// Corresponds to s_OpenOrdersReject
    #[repr(C)]
    #[derive(KnownLayout, Immutable, TryFromBytes, IntoBytes, Debug, Clone, Copy)]
    pub struct OpenOrdersReject {
        pub Size: u16,
        pub type_: u16,
        pub RequestID: i32,
        pub RejectText: [u8; TEXT_DESCRIPTION_LENGTH],
    }

    /// Corresponds to s_HistoricalOrderFillResponse
    #[repr(C)]
    #[derive(KnownLayout, Immutable, TryFromBytes, IntoBytes, Debug, Clone, Copy)]
    pub struct HistoricalOrderFillResponse {
        pub Size: u16,
        pub type_: u16,
        pub RequestID: i32,
        pub TotalNumberMessages: i32,
        pub MessageNumber: i32,
        pub Symbol: [u8; SYMBOL_LENGTH],
        pub Exchange: [u8; EXCHANGE_LENGTH],
        pub ServerOrderID: [u8; ORDER_ID_LENGTH],
        pub BuySell: BuySellEnum,
        pub Price: f64,
        pub DateTime: t_DateTime,
        pub Quantity: f64,
        pub UniqueExecutionID: [u8; ORDER_FILL_EXECUTION_LENGTH],
        pub TradeAccount: [u8; TRADE_ACCOUNT_LENGTH],
        pub OpenClose: OpenCloseTradeEnum,
        pub NoOrderFills: u8,
        pub InfoText: [u8; TEXT_DESCRIPTION_LENGTH],
        pub HighPriceDuringPosition: f64,
        pub LowPriceDuringPosition: f64,
        pub PositionQuantity: f64,
        pub Username: [u8; USERNAME_PASSWORD_LENGTH],
        pub ExchangeOrderID: [u8; ORDER_ID_LENGTH],
        pub SenderSubID: [u8; USERNAME_PASSWORD_LENGTH],
    }

    /// Corresponds to s_PositionUpdate
    #[repr(C)]
    #[derive(KnownLayout, Immutable, TryFromBytes, IntoBytes, Debug, Clone, Copy)]
    pub struct PositionUpdate {
        pub Size: u16,
        pub type_: u16,
        pub RequestID: i32,
        pub TotalNumberMessages: i32,
        pub MessageNumber: i32,
        pub Symbol: [u8; SYMBOL_LENGTH],
        pub Exchange: [u8; EXCHANGE_LENGTH],
        pub Quantity: f64,
        pub AveragePrice: f64,
        pub PositionIdentifier: [u8; ORDER_ID_LENGTH],
        pub TradeAccount: [u8; TRADE_ACCOUNT_LENGTH],
        pub NoPositions: u8,
        pub Unsolicited: u8,
        pub MarginRequirement: f64,
        pub EntryDateTime: t_DateTime4Byte,
        pub OpenProfitLoss: f64,
        pub HighPriceDuringPosition: f64,
        pub LowPriceDuringPosition: f64,
        pub QuantityLimit: f64,
        pub MaxPotentialPostionQuantity: f64,
    }

    /// Corresponds to s_AddCorrectingOrderFill
    #[repr(C)]
    #[derive(KnownLayout, Immutable, TryFromBytes, IntoBytes, Debug, Clone, Copy)]
    pub struct AddCorrectingOrderFill {
        pub Size: u16,
        pub type_: u16,
        pub Symbol: [u8; SYMBOL_LENGTH],
        pub Exchange: [u8; EXCHANGE_LENGTH],
        pub TradeAccount: [u8; TRADE_ACCOUNT_LENGTH],
        pub ClientOrderID: [u8; ORDER_ID_LENGTH],
        pub BuySell: BuySellEnum,
        pub FillPrice: f64,
        pub FillQuantity: f64,
        pub FreeFormText: [u8; ORDER_FREE_FORM_TEXT_LENGTH],
    }

    /// Corresponds to s_CorrectingOrderFillResponse
    #[repr(C)]
    #[derive(KnownLayout, Immutable, TryFromBytes, IntoBytes, Debug, Clone, Copy)]
    pub struct CorrectingOrderFillResponse {
        pub Size: u16,
        pub type_: u16,
        pub ClientOrderID: [u8; ORDER_ID_LENGTH],
        pub ResultText: [u8; TEXT_MESSAGE_LENGTH],
        pub IsError: u8,
    }

    /// Corresponds to s_TradeAccountsRequest
    #[repr(C)]
    #[derive(KnownLayout, Immutable, TryFromBytes, IntoBytes, Debug, Clone, Copy)]
    pub struct TradeAccountsRequest {
        pub Size: u16,
        pub type_: u16,
        pub RequestID: i32,
    }

    /// Corresponds to s_TradeAccountResponse
    #[repr(C)]
    #[derive(KnownLayout, Immutable, TryFromBytes, IntoBytes, Debug, Clone, Copy)]
    pub struct TradeAccountResponse {
        pub Size: u16,
        pub type_: u16,
        pub TotalNumberMessages: i32,
        pub MessageNumber: i32,
        pub TradeAccount: [u8; TRADE_ACCOUNT_LENGTH],
        pub RequestID: i32,
        pub TradingIsDisabled: i32,
    }

    /// Corresponds to s_ExchangeListRequest
    #[repr(C)]
    #[derive(KnownLayout, Immutable, TryFromBytes, IntoBytes, Debug, Clone, Copy)]
    pub struct ExchangeListRequest {
        pub Size: u16,
        pub type_: u16,
        pub RequestID: i32,
    }

    /// Corresponds to s_ExchangeListResponse
    #[repr(C)]
    #[derive(KnownLayout, Immutable, TryFromBytes, IntoBytes, Debug, Clone, Copy)]
    pub struct ExchangeListResponse {
        pub Size: u16,
        pub type_: u16,
        pub RequestID: i32,
        pub Exchange: [u8; EXCHANGE_LENGTH],
        pub IsFinalMessage: u8,
        pub Description: [u8; EXCHANGE_DESCRIPTION_LENGTH],
    }

    /// Corresponds to s_SymbolsForExchangeRequest
    #[repr(C)]
    #[derive(KnownLayout, Immutable, TryFromBytes, IntoBytes, Debug, Clone, Copy)]
    pub struct SymbolsForExchangeRequest {
        pub Size: u16,
        pub type_: u16,
        pub RequestID: i32,
        pub Exchange: [u8; EXCHANGE_LENGTH],
        pub SecurityType: SecurityTypeEnum,
        pub RequestAction: RequestActionEnum,
        pub Symbol: [u8; SYMBOL_LENGTH],
    }

    /// Corresponds to s_UnderlyingSymbolsForExchangeRequest
    #[repr(C)]
    #[derive(KnownLayout, Immutable, TryFromBytes, IntoBytes, Debug, Clone, Copy)]
    pub struct UnderlyingSymbolsForExchangeRequest {
        pub Size: u16,
        pub type_: u16,
        pub RequestID: i32,
        pub Exchange: [u8; EXCHANGE_LENGTH],
        pub SecurityType: SecurityTypeEnum,
    }

    /// Corresponds to s_SymbolsForUnderlyingRequest
    #[repr(C)]
    #[derive(KnownLayout, Immutable, TryFromBytes, IntoBytes, Debug, Clone, Copy)]
    pub struct SymbolsForUnderlyingRequest {
        pub Size: u16,
        pub type_: u16,
        pub RequestID: i32,
        pub UnderlyingSymbol: [u8; UNDERLYING_SYMBOL_LENGTH],
        pub Exchange: [u8; EXCHANGE_LENGTH],
        pub SecurityType: SecurityTypeEnum,
    }

    /// Corresponds to s_SymbolSearchRequest
    #[repr(C)]
    #[derive(KnownLayout, Immutable, TryFromBytes, IntoBytes, Debug, Clone, Copy)]
    pub struct SymbolSearchRequest {
        pub Size: u16,
        pub type_: u16,
        pub RequestID: i32,
        pub SearchText: [u8; SYMBOL_DESCRIPTION_LENGTH],
        pub Exchange: [u8; EXCHANGE_LENGTH],
        pub SecurityType: SecurityTypeEnum,
        pub SearchType: SearchTypeEnum,
    }

    /// Corresponds to s_SecurityDefinitionForSymbolRequest
    #[repr(C)]
    #[derive(KnownLayout, Immutable, TryFromBytes, IntoBytes, Debug, Clone, Copy)]
    pub struct SecurityDefinitionForSymbolRequest {
        pub Size: u16,
        pub type_: u16,
        pub RequestID: i32,
        pub Symbol: [u8; SYMBOL_LENGTH],
        pub Exchange: [u8; EXCHANGE_LENGTH],
    }

    /// Corresponds to s_SecurityDefinitionResponse
    #[repr(C)]
    #[derive(KnownLayout, Immutable, TryFromBytes, IntoBytes, Debug, Clone, Copy)]
    pub struct SecurityDefinitionResponse {
        pub Size: u16,
        pub type_: u16,
        pub RequestID: i32,
        pub Symbol: [u8; SYMBOL_LENGTH],
        pub Exchange: [u8; EXCHANGE_LENGTH],
        pub SecurityType: SecurityTypeEnum,
        pub Description: [u8; SYMBOL_DESCRIPTION_LENGTH],
        pub MinPriceIncrement: f32,
        pub PriceDisplayFormat: PriceDisplayFormatEnum,
        pub CurrencyValuePerIncrement: f32,
        pub IsFinalMessage: u8,
        pub FloatToIntPriceMultiplier: f32,
        pub IntToFloatPriceDivisor: f32,
        pub UnderlyingSymbol: [u8; UNDERLYING_SYMBOL_LENGTH],
        pub UpdatesBidAskOnly: u8,
        pub StrikePrice: f32,
        pub PutOrCall: PutCallEnum,
        pub ShortInterest: u32,
        pub SecurityExpirationDate: t_DateTime4Byte,
        pub BuyRolloverInterest: f32,
        pub SellRolloverInterest: f32,
        pub EarningsPerShare: f32,
        pub SharesOutstanding: u32,
        pub IntToFloatQuantityDivisor: f32,
        pub HasMarketDepthData: u8,
        pub DisplayPriceMultiplier: f32,
        pub ExchangeSymbol: [u8; SYMBOL_LENGTH],
        pub InitialMarginRequirement: f32,
        pub MaintenanceMarginRequirement: f32,
        pub Currency: [u8; CURRENCY_CODE_LENGTH],
        pub ContractSize: f32,
        pub OpenInterest: u32,
        pub RolloverDate: t_DateTime4Byte,
        pub IsDelayed: u8,
        pub SecurityIdentifier: i64,
        pub ProductIdentifier: [u8; GENERAL_IDENTIFIER_LENGTH],
    }

    /// Corresponds to s_SecurityDefinitionReject
    #[repr(C)]
    #[derive(KnownLayout, Immutable, TryFromBytes, IntoBytes, Debug, Clone, Copy)]
    pub struct SecurityDefinitionReject {
        pub Size: u16,
        pub type_: u16,
        pub RequestID: i32,
        pub RejectText: [u8; TEXT_DESCRIPTION_LENGTH],
    }

    /// Corresponds to s_AccountBalanceRequest
    #[repr(C)]
    #[derive(KnownLayout, Immutable, TryFromBytes, IntoBytes, Debug, Clone, Copy)]
    pub struct AccountBalanceRequest {
        pub Size: u16,
        pub type_: u16,
        pub RequestID: i32,
        pub TradeAccount: [u8; TRADE_ACCOUNT_LENGTH],
    }

    /// Corresponds to s_AccountBalanceReject
    #[repr(C)]
    #[derive(KnownLayout, Immutable, TryFromBytes, IntoBytes, Debug, Clone, Copy)]
    pub struct AccountBalanceReject {
        pub Size: u16,
        pub type_: u16,
        pub RequestID: i32,
        pub RejectText: [u8; TEXT_DESCRIPTION_LENGTH],
    }

    /// Corresponds to s_AccountBalanceUpdate
    #[repr(C)]
    #[derive(KnownLayout, Immutable, TryFromBytes, IntoBytes, Debug, Clone, Copy)]
    pub struct AccountBalanceUpdate {
        pub Size: u16,
        pub type_: u16,
        pub RequestID: i32,
        pub CashBalance: f64,
        pub BalanceAvailableForNewPositions: f64,
        pub AccountCurrency: [u8; 8],
        pub TradeAccount: [u8; TRADE_ACCOUNT_LENGTH],
        pub SecuritiesValue: f64,
        pub MarginRequirement: f64,
        pub TotalNumberMessages: i32,
        pub MessageNumber: i32,
        pub NoAccountBalances: u8,
        pub Unsolicited: u8,
        pub OpenPositionsProfitLoss: f64,
        pub DailyProfitLoss: f64,
        pub InfoText: [u8; TEXT_DESCRIPTION_LENGTH],
        pub TransactionIdentifier: u64,
        pub DailyNetLossLimit: f64,
        pub TrailingAccountValueToLimitPositions: f64,
        pub DailyNetLossLimitReached: u8,
        pub IsUnderRequiredMargin: u8,
        pub ClosePositionsAtEndOfDay: u8,
        pub TradingIsDisabled: u8,
        pub Description: [u8; TEXT_DESCRIPTION_LENGTH],
        pub IsUnderRequiredAccountValue: u8,
        pub TransactionDateTime: t_DateTimeWithMicrosecondsInt,
        pub MarginRequirementFull: f64,
        pub MarginRequirementFullPositionsOnly: f64,
        pub PeakMarginRequirement: f64,
        pub IntroducingBroker: [u8; TRADE_ACCOUNT_LENGTH],
    }

    /// Corresponds to s_AccountBalanceAdjustment
    #[repr(C)]
    #[derive(KnownLayout, Immutable, TryFromBytes, IntoBytes, Debug, Clone, Copy)]
    pub struct AccountBalanceAdjustment {
        pub Size: u16,
        pub type_: u16,
        pub RequestID: i32,
        pub TradeAccount: [u8; TRADE_ACCOUNT_LENGTH],
        pub CreditAmount: f64,
        pub DebitAmount: f64,
        pub Currency: [u8; CURRENCY_CODE_LENGTH],
        pub Reason: [u8; TEXT_DESCRIPTION_LENGTH],
        pub RecalculateDailyLossLimit: u8,
    }

    /// Corresponds to s_AccountBalanceAdjustmentReject
    #[repr(C)]
    #[derive(KnownLayout, Immutable, TryFromBytes, IntoBytes, Debug, Clone, Copy)]
    pub struct AccountBalanceAdjustmentReject {
        pub Size: u16,
        pub type_: u16,
        pub RequestID: i32,
        pub RejectText: [u8; TEXT_DESCRIPTION_LENGTH],
        pub TradeAccount: [u8; TRADE_ACCOUNT_LENGTH],
    }

    /// Corresponds to s_AccountBalanceAdjustmentComplete
    #[repr(C)]
    #[derive(KnownLayout, Immutable, TryFromBytes, IntoBytes, Debug, Clone, Copy)]
    pub struct AccountBalanceAdjustmentComplete {
        pub Size: u16,
        pub type_: u16,
        pub RequestID: i32,
        pub TransactionID: i64,
        pub TradeAccount: [u8; TRADE_ACCOUNT_LENGTH],
        pub NewBalance: f64,
    }

    /// Corresponds to s_HistoricalAccountBalancesRequest
    #[repr(C)]
    #[derive(KnownLayout, Immutable, TryFromBytes, IntoBytes, Debug, Clone, Copy)]
    pub struct HistoricalAccountBalancesRequest {
        pub Size: u16,
        pub type_: u16,
        pub RequestID: i32,
        pub TradeAccount: [u8; TRADE_ACCOUNT_LENGTH],
        pub StartDateTime: t_DateTime,
    }

    /// Corresponds to s_HistoricalAccountBalancesReject
    #[repr(C)]
    #[derive(KnownLayout, Immutable, TryFromBytes, IntoBytes, Debug, Clone, Copy)]
    pub struct HistoricalAccountBalancesReject {
        pub Size: u16,
        pub type_: u16,
        pub RequestID: i32,
        pub RejectText: [u8; TEXT_DESCRIPTION_LENGTH],
    }

    /// Corresponds to s_HistoricalAccountBalanceResponse
    #[repr(C)]
    #[derive(KnownLayout, Immutable, TryFromBytes, IntoBytes, Debug, Clone, Copy)]
    pub struct HistoricalAccountBalanceResponse {
        pub Size: u16,
        pub type_: u16,
        pub RequestID: i32,
        pub DateTime: t_DateTimeWithMilliseconds,
        pub CashBalance: f64,
        pub AccountCurrency: [u8; 8],
        pub TradeAccount: [u8; TRADE_ACCOUNT_LENGTH],
        pub IsFinalResponse: u8,
        pub NoAccountBalances: u8,
        pub InfoText: [u8; TEXT_DESCRIPTION_LENGTH],
        pub TransactionId: [u8; GENERAL_IDENTIFIER_LENGTH],
    }

    /// Corresponds to s_UserMessage
    #[repr(C)]
    #[derive(KnownLayout, Immutable, TryFromBytes, IntoBytes, Debug, Clone, Copy)]
    pub struct UserMessage {
        pub Size: u16,
        pub type_: u16,
        pub UserMessage: [u8; TEXT_MESSAGE_LENGTH],
        pub IsPopupMessage: u8,
    }

    /// Corresponds to s_GeneralLogMessage
    #[repr(C)]
    #[derive(KnownLayout, Immutable, TryFromBytes, IntoBytes, Debug, Clone, Copy)]
    pub struct GeneralLogMessage {
        pub Size: u16,
        pub type_: u16,
        pub MessageText: [u8; 128],
    }

    /// Corresponds to s_AlertMessage
    #[repr(C)]
    #[derive(KnownLayout, Immutable, TryFromBytes, IntoBytes, Debug, Clone, Copy)]
    pub struct AlertMessage {
        pub Size: u16,
        pub type_: u16,
        pub MessageText: [u8; 128],
        pub TradeAccount: [u8; TRADE_ACCOUNT_LENGTH],
    }

    /// Corresponds to s_JournalEntryAdd
    #[repr(C)]
    #[derive(KnownLayout, Immutable, TryFromBytes, IntoBytes, Debug, Clone, Copy)]
    pub struct JournalEntryAdd {
        pub Size: u16,
        pub type_: u16,
        pub JournalEntry: [u8; TEXT_MESSAGE_LENGTH],
        pub DateTime: t_DateTime,
    }

    /// Corresponds to s_JournalEntriesRequest
    #[repr(C)]
    #[derive(KnownLayout, Immutable, TryFromBytes, IntoBytes, Debug, Clone, Copy)]
    pub struct JournalEntriesRequest {
        pub Size: u16,
        pub type_: u16,
        pub RequestID: i32,
        pub StartDateTime: t_DateTime,
    }

    /// Corresponds to s_JournalEntriesReject
    #[repr(C)]
    #[derive(KnownLayout, Immutable, TryFromBytes, IntoBytes, Debug, Clone, Copy)]
    pub struct JournalEntriesReject {
        pub Size: u16,
        pub type_: u16,
        pub RequestID: i32,
        pub RejectText: [u8; TEXT_DESCRIPTION_LENGTH],
    }

    /// Corresponds to s_JournalEntryResponse
    #[repr(C)]
    #[derive(KnownLayout, Immutable, TryFromBytes, IntoBytes, Debug, Clone, Copy)]
    pub struct JournalEntryResponse {
        pub Size: u16,
        pub type_: u16,
        pub JournalEntry: [u8; TEXT_MESSAGE_LENGTH],
        pub DateTime: t_DateTime,
        pub IsFinalResponse: u8,
    }

    /// Corresponds to s_HistoricalPriceDataRequest
    #[repr(C)]
    #[derive(KnownLayout, Immutable, TryFromBytes, IntoBytes, Debug, Clone, Copy)]
    pub struct HistoricalPriceDataRequest {
        pub Size: u16,
        pub type_: u16,
        pub RequestID: i32,
        pub Symbol: [u8; SYMBOL_LENGTH],
        pub Exchange: [u8; EXCHANGE_LENGTH],
        pub RecordInterval: HistoricalDataIntervalEnum,
        pub StartDateTime: t_DateTime,
        pub EndDateTime: t_DateTime,
        pub MaxDaysToReturn: u32,
        pub UseZLibCompression: u8,
        pub RequestDividendAdjustedStockData: u8,
        pub Integer_1: u16,
    }

    /// Corresponds to s_HistoricalPriceDataResponseHeader
    #[repr(C)]
    #[derive(KnownLayout, Immutable, TryFromBytes, IntoBytes, Debug, Clone, Copy)]
    pub struct HistoricalPriceDataResponseHeader {
        pub Size: u16,
        pub type_: u16,
        pub RequestID: i32,
        pub RecordInterval: HistoricalDataIntervalEnum,
        pub UseZLibCompression: u8,
        pub NoRecordsToReturn: u8,
        pub IntToFloatPriceDivisor: f32,
    }

    /// Corresponds to s_HistoricalPriceDataReject
    #[repr(C)]
    #[derive(KnownLayout, Immutable, TryFromBytes, IntoBytes, Debug, Clone, Copy)]
    pub struct HistoricalPriceDataReject {
        pub Size: u16,
        pub type_: u16,
        pub RequestID: i32,
        pub RejectText: [u8; TEXT_DESCRIPTION_LENGTH],
        pub RejectReasonCode: HistoricalPriceDataRejectReasonCodeEnum,
        pub RetryTimeInSeconds: u16,
    }

    /// Corresponds to s_HistoricalPriceDataRecordResponse
    #[repr(C)]
    #[derive(KnownLayout, Immutable, TryFromBytes, IntoBytes, Debug, Clone, Copy)]
    pub struct HistoricalPriceDataRecordResponse {
        pub Size: u16,
        pub type_: u16,
        pub RequestID: i32,
        pub StartDateTime: t_DateTimeWithMicrosecondsInt,
        pub OpenPrice: f64,
        pub HighPrice: f64,
        pub LowPrice: f64,
        pub LastPrice: f64,
        pub Volume: f64,
        /// This field is a union in C++. Use OpenInterest or NumTrades based on context.
        pub OpenInterest_NumTrades: u32,
        pub BidVolume: f64,
        pub AskVolume: f64,
        pub IsFinalRecord: u8,
    }

    // Add helper methods for the union-like field
    impl HistoricalPriceDataRecordResponse {
        pub fn GetOpenInterest(&self) -> u32 {
            self.OpenInterest_NumTrades
        }
        pub fn GetNumTrades(&self) -> u32 {
            self.OpenInterest_NumTrades
        }
    }

    /// Corresponds to s_HistoricalPriceDataTickRecordResponse
    #[repr(C)]
    #[derive(KnownLayout, Immutable, TryFromBytes, IntoBytes, Debug, Clone, Copy)]
    pub struct HistoricalPriceDataTickRecordResponse {
        pub Size: u16,
        pub type_: u16,
        pub RequestID: i32,
        pub DateTime: t_DateTimeWithMilliseconds,
        pub AtBidOrAsk: AtBidOrAskEnum,
        pub Price: f64,
        pub Volume: f64,
        pub IsFinalRecord: u8,
    }

    /// Corresponds to s_HistoricalPriceDataResponseTrailer
    #[repr(C)]
    #[derive(KnownLayout, Immutable, TryFromBytes, IntoBytes, Debug, Clone, Copy)]
    pub struct HistoricalPriceDataResponseTrailer {
        pub Size: u16,
        pub type_: u16,
        pub RequestID: i32,
        pub FinalRecordLastDateTime: t_DateTimeWithMicrosecondsInt,
    }

    /// Corresponds to s_HistoricalMarketDepthDataRequest
    #[repr(C)]
    #[derive(KnownLayout, Immutable, TryFromBytes, IntoBytes, Debug, Clone, Copy)]
    pub struct HistoricalMarketDepthDataRequest {
        pub Size: u16,
        pub type_: u16,
        pub RequestID: i32,
        pub Symbol: [u8; SYMBOL_LENGTH],
        pub Exchange: [u8; EXCHANGE_LENGTH],
        pub StartDateTime: t_DateTimeWithMicrosecondsInt,
        pub EndDateTime: t_DateTimeWithMicrosecondsInt,
        pub UseZLibCompression: u8,
        pub Integer_1: u8,
    }

    /// Corresponds to s_HistoricalMarketDepthDataResponseHeader
    #[repr(C)]
    #[derive(KnownLayout, Immutable, TryFromBytes, IntoBytes, Debug, Clone, Copy)]
    pub struct HistoricalMarketDepthDataResponseHeader {
        pub Size: u16,
        pub type_: u16,
        pub RequestID: i32,
        pub UseZLibCompression: u8,
        pub NoRecordsToReturn: u8,
    }

    /// Corresponds to s_HistoricalMarketDepthDataReject
    #[repr(C)]
    #[derive(KnownLayout, Immutable, TryFromBytes, IntoBytes, Debug, Clone, Copy)]
    pub struct HistoricalMarketDepthDataReject {
        pub Size: u16,
        pub type_: u16,
        pub RequestID: i32,
        pub RejectText: [u8; TEXT_DESCRIPTION_LENGTH],
        pub RejectReasonCode: HistoricalPriceDataRejectReasonCodeEnum,
    }

    /// Corresponds to s_HistoricalMarketDepthDataRecordResponse
    #[repr(C)]
    #[derive(KnownLayout, Immutable, TryFromBytes, IntoBytes, Debug, Clone, Copy)]
    pub struct HistoricalMarketDepthDataRecordResponse {
        pub Size: u16,
        pub type_: u16,
        pub RequestID: i32,
        pub StartDateTime: t_DateTimeWithMicrosecondsInt,
        pub Command: u8,
        pub Flags: u8,
        pub NumOrders: u16,
        pub Price: f32,
        pub Quantity: u32,
        pub IsFinalRecord: u8,
    }
}
