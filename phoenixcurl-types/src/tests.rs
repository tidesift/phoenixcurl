// `packvec::Utf8Bytes` has immutable `Eq`/`Ord`/`Hash`; its internal `UnsafeCell` is layout-only.
#![allow(clippy::mutable_key_type)]

use core::{fmt, mem::size_of, str::FromStr, time::Duration};
use std::{format, string::ToString};

use crate::{
  AccountEncoding, AccountMeta, ApiErrorCode, AssetId, Base58Error, BaseLots, Bps, CandleTimeframe,
  ClientOrderId, CollateralAssetIndex, Commitment, CompiledInstruction, ConditionalOrderHeader,
  ConditionalOrderKind, Decimal, EmberInstructionKind, EmberVaultState, EscrowHeader,
  ExchangeMessageType, FlickerInstructionKind, FlickerTwapAccount, FlightAccountKind,
  FlightBuilderState, FlightGlobalState, FlightInstructionKind, GlobalConfiguration,
  HawkeyeInstructionKind, Instruction, InvalidPubkeyError, InvalidSignatureError, MarginMode,
  MarketHeader, OnChainPosition, OrderSequenceNumber, OrderbookHeader, PROD_REST_URL, PROD_WS_URL,
  ParseEnumError, PermissionAccount, PerpAssetMap, PerpAssetMapEntry, PhoenixAccountKind,
  PhoenixInstructionKind, PositionSide, ProgramIds, Pubkey, QuoteAtoms, RestingOrder,
  SelfTradeBehavior, Side, Signature, SignedBaseLots, SignedQuoteAtoms, SlotU64,
  SplineCollectionHeader, StopLossesHeader, StringSequenceNumber, StringSlotU64, StringTimestampMs,
  SubaccountIndex, ThinVec, Ticks, TimeInForce, TimestampMs, TimestampSec, TraderAccount,
  TraderPdaIndex, TriggerPriceKind, UiValue, Utf8Bytes, WsClientAction, WsEncoding,
  WsSubscriptionStatusKind,
};

#[test]
fn decimal_exact_precision_slots_and_timestamps() {
  let price = Decimal::from_str_exact("179.67000000000002").unwrap();
  assert_eq!(price.to_string(), "179.67000000000002");
  assert_eq!(price.scale(), 14);
  assert!(price.is_positive());
  assert!(!price.is_negative());
  assert!(!price.is_zero());

  let trailing = Decimal::from_str("82.0100").unwrap();
  assert_eq!(trailing.to_string(), "82.0100");
  assert_eq!(trailing.normalize().to_string(), "82.01");

  let sci = Decimal::from_scientific("1.5e-4").unwrap();
  assert_eq!(sci.to_string(), "0.00015");

  let from_utf8 = Decimal::try_from(Utf8Bytes::from_static("42.25")).unwrap();
  assert_eq!(from_utf8.to_string(), "42.25");
  let from_raw = Decimal::try_from(packvec::Utf8Bytes::from_static("42.25")).unwrap();
  assert_eq!(from_raw, from_utf8);

  let neg = -Decimal::ONE;
  assert!(neg.is_negative());
  assert_eq!(neg.abs(), Decimal::ONE);
  assert!(Decimal::ZERO.is_zero());
  assert!(!Decimal::ZERO.is_negative());
  assert!(!Decimal::ZERO.is_positive());

  assert_eq!(
    Decimal::from_scaled_u64(500, 4).unwrap().to_string(),
    "0.0500"
  );
  assert_eq!(
    Decimal::from_scaled_i64(-250, 2).unwrap().to_string(),
    "-2.50"
  );
  assert!(Decimal::from_scaled_u64(1, 29).is_none());
  assert_eq!(
    Decimal::from(2_u32).checked_add(Decimal::from(3_u32)),
    Some(Decimal::from(5_u32))
  );
  assert_eq!(
    Decimal::TEN.checked_sub(Decimal::ONE),
    Some(Decimal::from(9_u32))
  );
  assert_eq!(
    Decimal::TEN.checked_mul(Decimal::TEN),
    Some(Decimal::from(100_u32))
  );
  assert_eq!(Decimal::TEN.checked_div(Decimal::ZERO), None);
  assert!(Decimal::from_str_exact("not-a-decimal").is_err());

  let bps = Bps::from_u16(25);
  assert_eq!(bps.as_fraction().to_string(), "0.0025");
  assert_eq!(Bps::FULL.get(), 10_000);

  let ui = UiValue::new(
    Decimal::from(500_u32),
    4,
    Decimal::from_str("0.05").unwrap(),
  );
  assert_eq!(ui.value(), Decimal::from(500_u32));
  assert_eq!(ui.decimals(), 4);
  assert_eq!(ui.ui().to_string(), "0.05");

  let slot = SlotU64::new(480_290_759);
  assert_eq!(slot.as_string_slot(), StringSlotU64::new(480_290_759));
  assert_eq!(
    StringSlotU64::from_str("480290723").unwrap().as_slot(),
    SlotU64::new(480_290_723)
  );

  let sec = TimestampSec::new(1_797_011_106);
  assert_eq!(sec.to_millis(), Some(TimestampMs::new(1_797_011_106_000)));
  assert_eq!(TimestampSec::new(i64::MAX).to_millis(), None);
  let ms = StringTimestampMs::from_str("1797011106000").unwrap();
  assert_eq!(ms.as_timestamp_ms(), TimestampMs::new(1_797_011_106_000));
  assert_eq!(ms.as_secs_trunc(), sec);
}

#[test]
fn utf8_bytes_and_thin_vec_core_layout() {
  const { assert!(Utf8Bytes::INLINE_CAPACITY >= 14) };
  let empty = Utf8Bytes::new();
  assert!(empty.is_empty());
  assert_eq!(empty.len(), 0);
  assert_eq!(empty, Utf8Bytes::default());

  let static_s = Utf8Bytes::from_static("SOL");
  assert_eq!(static_s.as_str(), "SOL");
  assert_eq!(static_s.as_bytes(), b"SOL");
  assert_eq!(&static_s[..2], "SO");
  assert_eq!(static_s, "SOL");
  assert_eq!("SOL", static_s);
  assert_eq!(Utf8Bytes::from("SOL"), static_s);

  let from_ref = Utf8Bytes::copy_from_str("BTC");
  let tried = Utf8Bytes::try_copy_from_str("BTC").unwrap();
  assert_eq!(from_ref, tried);
  assert_eq!(Utf8Bytes::from_str("BTC").unwrap(), from_ref);

  assert_eq!(size_of::<ThinVec<u64>>(), size_of::<usize>());
  assert_eq!(size_of::<Option<ThinVec<u64>>>(), size_of::<usize>());
  let empty_vec: ThinVec<u64> = ThinVec::empty();
  assert!(empty_vec.is_empty());
  assert_eq!(empty_vec.len(), 0);
  assert_eq!(empty_vec.strong_count(), 0);
  assert_eq!(empty_vec, ThinVec::new());
}

#[test]
fn solana_base58_pubkey_signature_and_program_ids() {
  assert_eq!(PROD_REST_URL, "https://perp-api.phoenix.trade");
  assert_eq!(PROD_WS_URL, "wss://perp-api.phoenix.trade/v1/ws");

  let verified = [
    (
      ProgramIds::PROD_PHOENIX,
      "EtrnLzgbS7nMMy5fbD42kXiUzGg8XQzJ972Xtk1cjWih",
    ),
    (
      ProgramIds::BETA_PHOENIX,
      "phDEVv4w6BcfkLrLNeXr8HhhgQxnxziVGXpGPcaadMf",
    ),
    (
      ProgramIds::PROD_LOG_AUTHORITY,
      "GdxfTLSsdSY37G6fZoYtdGDSfgFnbT2EmRpuePZxWShS",
    ),
    (
      ProgramIds::BETA_LOG_AUTHORITY,
      "8Q1zeC7qAPUhJ2ncHAW8N1TGcpMVDsSxdSBPLaE8G2ab",
    ),
    (
      ProgramIds::PROD_GLOBAL_CONFIG,
      "2zskx2iyCvb6Stg7RBZkt1f6MrF4dpYtMG3yMvKwqtUZ",
    ),
    (
      ProgramIds::BETA_GLOBAL_CONFIG,
      "3CkM38UaZW6nyTJku4ABE5jjS5AComQErrkd55LGTfxa",
    ),
    (
      ProgramIds::FLIGHT,
      "F1ightu9cujFYo34k9CabifLrJT8qzfDVM2Q7BqhJn2W",
    ),
    (
      ProgramIds::EMBER,
      "EMBERpYNE6ehWmXymZZS2skiFmCa9V5dp14e1iduM5qy",
    ),
    (
      ProgramIds::HAWKEYE,
      "RiSeVw3ZjNfsaXPRb4mgaqYaEEt41pNNJoDvVh7pgQj",
    ),
    (
      ProgramIds::FLICKER,
      "FLickryJ5sBSyBRj7sSzMnsP93jvPxEqNKjvG49q9CEU",
    ),
    (
      ProgramIds::CANONICAL_USDC_MINT,
      "EPjFWdd5AufqSSqeM2qN1xzybapC8G4wEGGkZwyTDt1v",
    ),
    (
      ProgramIds::PHOENIX_USDC_MINT,
      "PhUsd11YkbjSaWjFncfAAmatntsjx3MgDR9B6g1ks3A",
    ),
    (ProgramIds::SYSTEM, "11111111111111111111111111111111"),
  ];

  for (pubkey, b58) in verified {
    assert_eq!(pubkey.to_string(), b58);
    assert_eq!(Pubkey::from_base58(b58).unwrap(), pubkey);
    assert_eq!(Pubkey::from_str(b58).unwrap(), pubkey);
  }

  let prod = ProgramIds::prod();
  assert_eq!(prod.phoenix(), ProgramIds::PROD_PHOENIX);
  assert_eq!(prod.flight(), ProgramIds::FLIGHT);
  assert_eq!(prod.ember(), ProgramIds::EMBER);
  assert_eq!(prod.hawkeye(), ProgramIds::HAWKEYE);
  assert_eq!(prod.flicker(), ProgramIds::FLICKER);
  assert_eq!(ProgramIds::beta().phoenix(), ProgramIds::BETA_PHOENIX);

  // Boundary 32-byte patterns
  assert!(Pubkey::ZERO.is_zero());
  let max_pk = Pubkey::new_from_array([0xFF; 32]);
  assert_eq!(
    max_pk.to_string(),
    "JEKNVnkbo3jma5nREBBJCDoXFVeKkD56V3xKrvRmWxFG"
  );
  assert_eq!(
    Pubkey::from_base58("JEKNVnkbo3jma5nREBBJCDoXFVeKkD56V3xKrvRmWxFG").unwrap(),
    max_pk
  );

  let leading_zero_pk = Pubkey::new_from_array({
    let mut b = [0xAB_u8; 32];
    b[0] = 0;
    b[1] = 0;
    b[2] = 1;
    b
  });
  let leading_zero_b58 = leading_zero_pk.to_string();
  assert!(leading_zero_b58.starts_with("11"));
  assert_eq!(
    Pubkey::from_base58(&leading_zero_b58).unwrap(),
    leading_zero_pk
  );

  // Invalid Base58 pubkeys
  assert_eq!(Pubkey::from_base58(""), Err(Base58Error::InvalidLength));
  assert_eq!(Pubkey::from_base58("1"), Err(Base58Error::InvalidLength));
  assert_eq!(
    Pubkey::from_base58("111111111111111111111111111111111"),
    Err(Base58Error::InvalidLength)
  );
  // 2^256 overflow
  assert_eq!(
    Pubkey::from_base58("JEKNVnkbo3jma5nREBBJCDoXFVeKkD56V3xKrvRmWxFH"),
    Err(Base58Error::InvalidLength)
  );
  assert_eq!(
    Pubkey::from_base58("0trnLzgbS7nMMy5fbD42kXiUzGg8XQzJ972Xtk1cjWih"),
    Err(Base58Error::InvalidCharacter)
  );
  assert!(Pubkey::try_from(&[1_u8, 2, 3][..]).is_err());

  // 64-byte Signature Base58 round-trips
  assert!(Signature::ZERO.is_zero());
  assert_eq!(Signature::default(), Signature::ZERO);
  assert_eq!(Signature::ZERO.to_string().len(), 64);
  assert_eq!(
    Signature::from_base58(&Signature::ZERO.to_string()).unwrap(),
    Signature::ZERO
  );

  let mut sig_bytes = [0_u8; 64];
  for (idx, slot) in sig_bytes.iter_mut().enumerate() {
    *slot = (idx as u8).wrapping_mul(37).wrapping_add(1);
  }
  let sig = Signature::new_from_array(sig_bytes);
  let sig_b58 = sig.to_string();
  assert_eq!(Signature::from_str(&sig_b58).unwrap(), sig);
  let max_sig = Signature::new_from_array([0xFF; 64]);
  assert_eq!(
    Signature::from_base58(&max_sig.to_string()).unwrap(),
    max_sig
  );
  assert_eq!(
    Signature::from_base58("11111111111111111111111111111111"),
    Err(Base58Error::InvalidLength)
  );
  assert!(Signature::try_from(&[0_u8; 32][..]).is_err());

  let meta_w = AccountMeta::writable(ProgramIds::PROD_PHOENIX, true);
  assert!(meta_w.is_writable() && meta_w.is_signer());
  let meta_r = AccountMeta::readonly(ProgramIds::FLIGHT, false);
  assert!(!meta_r.is_writable() && !meta_r.is_signer());

  let compiled = CompiledInstruction::new(0, ThinVec::empty(), ThinVec::empty());
  assert_eq!(compiled.program_id_index(), 0);
  assert_eq!(compiled.accounts(), &[] as &[u8]);
  assert_eq!(compiled.data(), &[] as &[u8]);
  let ix = Instruction::new(ProgramIds::PROD_PHOENIX, ThinVec::empty(), ThinVec::empty());
  assert_eq!(ix.program_id(), ProgramIds::PROD_PHOENIX);
  assert_eq!(ix.accounts(), &[] as &[AccountMeta]);
}

#[test]
fn ids_closed_enums_and_on_chain_account_models() {
  assert!(CollateralAssetIndex::USDC.is_usdc());
  assert_eq!(CollateralAssetIndex::USDC.get(), 4_294_967_295);
  assert!(CollateralAssetIndex::NATIVE_SOL.is_native_sol());
  assert_eq!(CollateralAssetIndex::NATIVE_SOL.get(), 4_294_901_760);
  assert!(SubaccountIndex::CROSS.is_cross());

  let large_coid = ClientOrderId::new((1_u128 << 80) + 77);
  assert_eq!(
    ClientOrderId::from_str(&large_coid.to_string()).unwrap(),
    large_coid
  );
  assert_eq!(
    StringSequenceNumber::from_str("1048576").unwrap().get(),
    1_048_576
  );

  assert_eq!(Side::Bid.opposite(), Side::Ask);
  assert_eq!(Side::Ask.opposite(), Side::Bid);
  assert_eq!(PositionSide::Long.opposite(), PositionSide::Short);
  assert_eq!(
    Side::try_from(Utf8Bytes::from_static("bid")).unwrap(),
    Side::Bid
  );
  assert_eq!(
    Side::try_from(packvec::Utf8Bytes::from_static("ask")).unwrap(),
    Side::Ask
  );
  assert!(Side::from_str("unknown").is_err());

  assert_eq!(
    SelfTradeBehavior::from_str("decrementTake").unwrap(),
    SelfTradeBehavior::DecrementTake
  );
  assert_eq!(
    TimeInForce::from_str("postOnly").unwrap(),
    TimeInForce::PostOnly
  );
  assert_eq!(
    MarginMode::from_str("isolated").unwrap(),
    MarginMode::Isolated
  );
  assert_eq!(
    ConditionalOrderKind::from_str("takeProfit").unwrap(),
    ConditionalOrderKind::TakeProfit
  );
  assert_eq!(
    TriggerPriceKind::from_str("mark").unwrap(),
    TriggerPriceKind::Mark
  );
  assert_eq!(
    CandleTimeframe::from_str("15m").unwrap().as_duration(),
    Duration::from_secs(900)
  );
  assert_eq!(
    WsClientAction::from_str("subscribe").unwrap(),
    WsClientAction::Subscribe
  );
  assert_eq!(
    WsEncoding::from_str("base64+zstd").unwrap(),
    WsEncoding::Base64Zstd
  );
  assert_eq!(
    WsSubscriptionStatusKind::from_str("subscribed").unwrap(),
    WsSubscriptionStatusKind::Subscribed
  );
  assert_eq!(
    ExchangeMessageType::from_str("encodedSnapshot").unwrap(),
    ExchangeMessageType::EncodedSnapshot
  );
  assert_eq!(
    Commitment::from_str("finalized").unwrap(),
    Commitment::Finalized
  );
  assert_eq!(
    AccountEncoding::from_str("base64+zstd").unwrap(),
    AccountEncoding::Base64Zstd
  );

  assert_eq!(
    PhoenixAccountKind::GlobalConfiguration.anchor_seed(),
    "account:global_configuration"
  );
  assert_eq!(
    PhoenixAccountKind::from_str("spline_collection").unwrap(),
    PhoenixAccountKind::SplineCollectionHeader
  );
  assert_eq!(
    FlightAccountKind::BuilderState.anchor_seed(),
    "account:builder_state"
  );
  assert_eq!(
    PhoenixInstructionKind::PlaceLimitOrderWithConditionals.anchor_seed(),
    "global:place_limit_order_with_conditionals"
  );
  assert_eq!(
    FlightInstructionKind::ProxyInstructionWithFeeOverride.anchor_seed(),
    "global:proxy_instruction_with_fee_override"
  );
  assert_eq!(
    EmberInstructionKind::Deposit.anchor_seed(),
    "global:deposit"
  );
  assert_eq!(
    HawkeyeInstructionKind::OrderQuote.anchor_seed(),
    "global:view_order_quote"
  );
  assert_eq!(
    FlickerInstructionKind::PlaceTwapOrder.anchor_seed(),
    "global:place_twap_order"
  );

  let cfg = GlobalConfiguration::new(
    ProgramIds::PROD_LOG_AUTHORITY,
    ProgramIds::CANONICAL_USDC_MINT,
    ProgramIds::PHOENIX_USDC_MINT,
    ProgramIds::PROD_GLOBAL_CONFIG,
    ProgramIds::PROD_PHOENIX,
    116,
    Bps::new(5),
    Bps::new(1),
    false,
  );
  assert_eq!(cfg.num_markets(), 116);
  assert!(!cfg.paused());

  let market_hdr = MarketHeader::new(
    AssetId::new(1),
    ProgramIds::PROD_PHOENIX,
    ProgramIds::FLIGHT,
    ProgramIds::HAWKEYE,
    QuoteAtoms::new(100),
    2,
    Bps::new(500),
    Bps::new(250),
    0,
    TimestampSec::new(1_797_011_100),
    true,
  );
  assert_eq!(market_hdr.asset_id(), AssetId::new(1));

  let book_hdr = OrderbookHeader::new(
    ProgramIds::PROD_PHOENIX,
    OrderSequenceNumber::new(42),
    10,
    12,
    SlotU64::new(480_290_759),
  );
  assert_eq!(book_hdr.num_bids(), 10);

  let spline_hdr =
    SplineCollectionHeader::new(ProgramIds::PROD_PHOENIX, 4, SlotU64::new(480_290_759));
  assert_eq!(spline_hdr.num_splines(), 4);

  let resting = RestingOrder::new(
    OrderSequenceNumber::new(7),
    Side::Bid,
    Ticks::new(17_967),
    BaseLots::new(100),
    ProgramIds::PROD_LOG_AUTHORITY,
    large_coid,
    TimestampSec::ZERO,
  );
  assert_eq!(resting.price_in_ticks(), Ticks::new(17_967));

  let pos = OnChainPosition::new(
    AssetId::new(1),
    SignedBaseLots::new(250),
    SignedQuoteAtoms::new(4_500_000_000),
    0,
  );
  assert_eq!(pos.base_lots(), SignedBaseLots::new(250));

  let trader = TraderAccount::new(
    ProgramIds::PROD_LOG_AUTHORITY,
    Pubkey::ZERO,
    TraderPdaIndex::new(0),
    SubaccountIndex::CROSS,
    SignedQuoteAtoms::new(10_000_000_000),
    0,
    ThinVec::empty(),
    2,
  );
  assert_eq!(trader.open_order_count(), 2);

  let asset_entry = PerpAssetMapEntry::new(
    AssetId::new(1),
    ProgramIds::PROD_PHOENIX,
    CollateralAssetIndex::USDC,
  );
  let asset_map = PerpAssetMap::new(1, ThinVec::empty());
  assert_eq!(asset_entry.asset_id(), AssetId::new(1));
  assert_eq!(asset_map.count(), 1);

  let cond_hdr = ConditionalOrderHeader::new(
    ProgramIds::PROD_LOG_AUTHORITY,
    1,
    OrderSequenceNumber::new(10),
  );
  assert_eq!(cond_hdr.active_count(), 1);
  let sl_hdr = StopLossesHeader::new(ProgramIds::PROD_LOG_AUTHORITY, 1);
  assert_eq!(sl_hdr.active_count(), 1);
  let escrow = EscrowHeader::new(ProgramIds::FLIGHT, QuoteAtoms::new(500_000), 3);
  assert_eq!(escrow.pending_requests(), 3);
  let perm = PermissionAccount::new(
    ProgramIds::PROD_LOG_AUTHORITY,
    ProgramIds::FLIGHT,
    0b11,
    TimestampSec::ZERO,
  );
  assert_eq!(perm.permissions(), 0b11);
  let flight_global = FlightGlobalState::new(
    ProgramIds::PROD_LOG_AUTHORITY,
    ProgramIds::PROD_PHOENIX,
    Bps::new(100),
    Bps::new(10),
    255,
  );
  assert_eq!(flight_global.bump(), 255);
  let flight_builder = FlightBuilderState::new(
    ProgramIds::FLIGHT,
    Pubkey::ZERO,
    ProgramIds::PROD_LOG_AUTHORITY,
    Bps::new(5),
    Bps::new(2),
    QuoteAtoms::new(1_000_000),
    254,
  );
  assert_eq!(flight_builder.default_taker_fee_bps(), Bps::new(5));
  let ember = EmberVaultState::new(
    ProgramIds::EMBER,
    ProgramIds::PROD_GLOBAL_CONFIG,
    1_000_000,
    QuoteAtoms::new(2_000_000),
    Bps::new(1000),
    253,
  );
  assert_eq!(ember.total_shares(), 1_000_000);
  let flicker = FlickerTwapAccount::new(
    ProgramIds::PROD_LOG_AUTHORITY,
    AssetId::new(1),
    Side::Bid,
    BaseLots::new(1000),
    BaseLots::new(250),
    Ticks::new(18_000),
    TimestampSec::new(1_797_000_000),
    TimestampSec::new(1_797_003_600),
    60,
    true,
  );
  assert!(flicker.active());
}

fn assert_str_eq(actual: &str, expected: &str) {
  assert_eq!(actual, expected);
}

fn assert_closed_str_enum<T>(cases: &[(T, &'static str)], expected_name: &str)
where
  T: Copy
    + fmt::Debug
    + fmt::Display
    + Eq
    + AsRef<str>
    + FromStr<Err = ParseEnumError>
    + for<'a> TryFrom<&'a str, Error = ParseEnumError>
    + TryFrom<Utf8Bytes, Error = ParseEnumError>
    + PartialEq<str>
    + for<'a> PartialEq<&'a str>,
  str: PartialEq<T>,
  for<'a> &'a str: PartialEq<T>,
{
  for &(variant, wire) in cases {
    assert_str_eq(variant.as_ref(), wire);
    assert_eq!(variant.to_string(), wire);
    assert_eq!(T::from_str(wire), Ok(variant));
    assert_eq!(T::try_from(wire), Ok(variant));
    assert_eq!(T::try_from(Utf8Bytes::from_static(wire)), Ok(variant));
    assert!(<T as PartialEq<str>>::eq(&variant, wire));
    assert!(<T as PartialEq<&str>>::eq(&variant, &wire));
    assert!(<str as PartialEq<T>>::eq(wire, &variant));
    assert!(<&str as PartialEq<T>>::eq(&wire, &variant));
    assert!(!<T as PartialEq<str>>::eq(&variant, "__invalid__"));
  }
  let err = T::from_str("__invalid__").unwrap_err();
  assert_str_eq(err.expected(), expected_name);
  assert_eq!(T::try_from("__invalid__"), Err(err));
  assert_eq!(T::try_from(Utf8Bytes::from_static("__invalid__")), Err(err));
}

fn assert_int_id_newtype<T, I>(raw: I, as_str: &str)
where
  T: Copy + fmt::Debug + fmt::Display + Eq + From<I> + FromStr<Err = core::num::ParseIntError>,
  I: Copy + fmt::Debug + Eq + From<T>,
{
  let wrapped = T::from(raw);
  assert_eq!(I::from(wrapped), raw);
  assert_eq!(wrapped.to_string(), as_str);
  assert_eq!(T::from_str(as_str).unwrap(), wrapped);
  assert!(T::from_str("not-an-int").is_err());
}

#[test]
fn closed_enums_exhaustive_variants_and_anchor_seeds() {
  assert_closed_str_enum(&[(Side::Bid, "bid"), (Side::Ask, "ask")], "Side");
  assert_closed_str_enum(
    &[(PositionSide::Long, "long"), (PositionSide::Short, "short")],
    "PositionSide",
  );
  assert_eq!(PositionSide::Short.opposite(), PositionSide::Long);

  assert_closed_str_enum(
    &[
      (SelfTradeBehavior::Abort, "abort"),
      (SelfTradeBehavior::CancelProvide, "cancelProvide"),
      (SelfTradeBehavior::DecrementTake, "decrementTake"),
    ],
    "SelfTradeBehavior",
  );
  assert_closed_str_enum(
    &[
      (TimeInForce::Gtc, "gtc"),
      (TimeInForce::Ioc, "ioc"),
      (TimeInForce::Fok, "fok"),
      (TimeInForce::PostOnly, "postOnly"),
    ],
    "TimeInForce",
  );
  assert_closed_str_enum(
    &[
      (MarginMode::Cross, "cross"),
      (MarginMode::Isolated, "isolated"),
    ],
    "MarginMode",
  );
  assert_closed_str_enum(
    &[
      (ConditionalOrderKind::TakeProfit, "takeProfit"),
      (ConditionalOrderKind::StopLoss, "stopLoss"),
    ],
    "ConditionalOrderKind",
  );
  assert_closed_str_enum(
    &[
      (TriggerPriceKind::Mark, "mark"),
      (TriggerPriceKind::Index, "index"),
      (TriggerPriceKind::Last, "last"),
    ],
    "TriggerPriceKind",
  );
  assert_closed_str_enum(
    &[
      (CandleTimeframe::M1, "1m"),
      (CandleTimeframe::M5, "5m"),
      (CandleTimeframe::M15, "15m"),
      (CandleTimeframe::M30, "30m"),
      (CandleTimeframe::H1, "1h"),
      (CandleTimeframe::H4, "4h"),
      (CandleTimeframe::D1, "1d"),
      (CandleTimeframe::W1, "1w"),
    ],
    "CandleTimeframe",
  );
  for (tf, secs) in [
    (CandleTimeframe::M1, 60),
    (CandleTimeframe::M5, 5 * 60),
    (CandleTimeframe::M15, 15 * 60),
    (CandleTimeframe::M30, 30 * 60),
    (CandleTimeframe::H1, 60 * 60),
    (CandleTimeframe::H4, 4 * 60 * 60),
    (CandleTimeframe::D1, 24 * 60 * 60),
    (CandleTimeframe::W1, 7 * 24 * 60 * 60),
  ] {
    assert_eq!(tf.as_duration(), Duration::from_secs(secs));
  }

  assert_closed_str_enum(
    &[
      (WsClientAction::Subscribe, "subscribe"),
      (WsClientAction::Unsubscribe, "unsubscribe"),
    ],
    "WsClientAction",
  );
  assert_closed_str_enum(
    &[
      (WsEncoding::Json, "json"),
      (WsEncoding::Base64Zstd, "base64+zstd"),
    ],
    "WsEncoding",
  );
  assert_closed_str_enum(
    &[
      (WsSubscriptionStatusKind::Subscribed, "subscribed"),
      (WsSubscriptionStatusKind::Unsubscribed, "unsubscribed"),
    ],
    "WsSubscriptionStatusKind",
  );
  assert_closed_str_enum(
    &[
      (ExchangeMessageType::Snapshot, "snapshot"),
      (ExchangeMessageType::EncodedSnapshot, "encodedSnapshot"),
      (ExchangeMessageType::Delta, "delta"),
    ],
    "ExchangeMessageType",
  );
  assert_closed_str_enum(
    &[
      (Commitment::Processed, "processed"),
      (Commitment::Confirmed, "confirmed"),
      (Commitment::Finalized, "finalized"),
    ],
    "Commitment",
  );
  assert_closed_str_enum(
    &[
      (AccountEncoding::Base64, "base64"),
      (AccountEncoding::Base64Zstd, "base64+zstd"),
      (AccountEncoding::Base58, "base58"),
      (AccountEncoding::JsonParsed, "jsonParsed"),
    ],
    "AccountEncoding",
  );

  let phoenix_accounts = [
    (
      PhoenixAccountKind::GlobalConfiguration,
      "global_configuration",
    ),
    (PhoenixAccountKind::Market, "market"),
    (PhoenixAccountKind::OrderbookHeader, "orderbook"),
    (
      PhoenixAccountKind::SplineCollectionHeader,
      "spline_collection",
    ),
    (PhoenixAccountKind::Trader, "trader"),
    (
      PhoenixAccountKind::ActiveTraderBufferHeader,
      "active_trader_buffer",
    ),
    (
      PhoenixAccountKind::ActiveTraderBufferArenaHeader,
      "active_trader_buffer_arena",
    ),
    (
      PhoenixAccountKind::GlobalTraderIndexHeader,
      "global_trader_index",
    ),
    (
      PhoenixAccountKind::GlobalTraderIndexArenaHeader,
      "global_trader_index_arena",
    ),
    (PhoenixAccountKind::PerpAssetMap, "perp_asset_map"),
    (PhoenixAccountKind::WithdrawQueueHeader, "withdraw_queue"),
    (PhoenixAccountKind::PermissionAccount, "permission_account"),
    (PhoenixAccountKind::StopLosses, "stop_losses"),
    (PhoenixAccountKind::EscrowHeader, "escrow"),
    (
      PhoenixAccountKind::ConditionalOrderHeader,
      "conditional_order",
    ),
  ];
  assert_closed_str_enum(&phoenix_accounts, "PhoenixAccountKind");
  for (kind, wire) in phoenix_accounts {
    assert_eq!(kind.anchor_seed(), format!("account:{wire}"));
  }

  let flight_accounts = [
    (FlightAccountKind::GlobalState, "global_state"),
    (FlightAccountKind::BuilderState, "builder_state"),
  ];
  assert_closed_str_enum(&flight_accounts, "FlightAccountKind");
  for (kind, wire) in flight_accounts {
    assert_eq!(kind.anchor_seed(), format!("account:{wire}"));
  }

  let phoenix_ixs = [
    (
      PhoenixInstructionKind::PlaceMarketOrder,
      "place_market_order",
    ),
    (
      PhoenixInstructionKind::PlaceMarketOrderDelegated,
      "place_market_order_delegated",
    ),
    (PhoenixInstructionKind::PlaceLimitOrder, "place_limit_order"),
    (
      PhoenixInstructionKind::PlaceMultiLimitOrder,
      "place_multi_limit_order",
    ),
    (
      PhoenixInstructionKind::PlaceMultiLimitOrderV2,
      "place_multi_limit_order_v2",
    ),
    (
      PhoenixInstructionKind::PlaceLimitOrderWithConditionals,
      "place_limit_order_with_conditionals",
    ),
    (
      PhoenixInstructionKind::CancelOrdersById,
      "cancel_orders_by_id",
    ),
    (PhoenixInstructionKind::CancelUpTo, "cancel_up_to"),
    (PhoenixInstructionKind::CancelAll, "cancel_all"),
    (
      PhoenixInstructionKind::CancelAllPlusConditional,
      "cancel_all_plus_conditional",
    ),
    (
      PhoenixInstructionKind::CreateConditionalOrdersAccount,
      "create_conditional_orders_account",
    ),
    (
      PhoenixInstructionKind::PlacePositionConditionalOrder,
      "place_position_conditional_order",
    ),
    (
      PhoenixInstructionKind::PlaceAttachedConditionalOrder,
      "place_attached_conditional_order",
    ),
    (
      PhoenixInstructionKind::CancelConditionalOrder,
      "cancel_conditional_order",
    ),
    (PhoenixInstructionKind::PlaceStopLoss, "place_stop_loss"),
    (PhoenixInstructionKind::CancelStopLoss, "cancel_stop_loss"),
    (PhoenixInstructionKind::RegisterTrader, "register_trader"),
    (PhoenixInstructionKind::ReallocTrader, "realloc_trader"),
    (
      PhoenixInstructionKind::CloseTraderAccount,
      "close_trader_account",
    ),
    (PhoenixInstructionKind::DelegateTrader, "delegate_trader"),
    (
      PhoenixInstructionKind::UpdateTraderPreferenceBits,
      "update_trader_preference_bits",
    ),
    (PhoenixInstructionKind::DepositFunds, "deposit_funds"),
    (PhoenixInstructionKind::WithdrawFunds, "withdraw_funds"),
    (
      PhoenixInstructionKind::WithdrawFundsWithFee,
      "withdraw_funds_with_fee",
    ),
    (
      PhoenixInstructionKind::WithdrawToTargetLeverage,
      "withdraw_to_target_leverage",
    ),
    (
      PhoenixInstructionKind::TransferCollateral,
      "transfer_collateral",
    ),
    (
      PhoenixInstructionKind::TransferCollateralChildToParent,
      "transfer_collateral_child_to_parent",
    ),
    (
      PhoenixInstructionKind::SyncParentToChild,
      "sync_parent_to_child",
    ),
    (PhoenixInstructionKind::SyncNative, "sync_native"),
    (
      PhoenixInstructionKind::WithdrawNativeSol,
      "withdraw_native_sol",
    ),
    (
      PhoenixInstructionKind::TransferNativeSol,
      "transfer_native_sol",
    ),
    (PhoenixInstructionKind::SwapNative, "swap_native"),
    (PhoenixInstructionKind::SyncSpot, "sync_spot"),
    (PhoenixInstructionKind::WithdrawSpot, "withdraw_spot"),
    (PhoenixInstructionKind::TransferSpot, "transfer_spot"),
    (
      PhoenixInstructionKind::SwapSpotWithUsdc,
      "swap_spot_with_usdc",
    ),
    (
      PhoenixInstructionKind::SwapSpotWithSol,
      "swap_spot_with_sol",
    ),
    (
      PhoenixInstructionKind::SwapSpotWithSpot,
      "swap_spot_with_spot",
    ),
    (
      PhoenixInstructionKind::CreateEscrowAccount,
      "create_escrow_account",
    ),
    (
      PhoenixInstructionKind::AcceptEscrowRequest,
      "accept_escrow_request",
    ),
    (
      PhoenixInstructionKind::CancelEscrowRequest,
      "cancel_escrow_request",
    ),
    (PhoenixInstructionKind::ClaimFees, "claim_fees"),
    (
      PhoenixInstructionKind::CreatePermission,
      "create_permission",
    ),
    (PhoenixInstructionKind::SetPermission, "set_permission"),
    (
      PhoenixInstructionKind::SetPermissionDelegated,
      "set_permission_delegated",
    ),
    (
      PhoenixInstructionKind::RevokePermission,
      "revoke_permission",
    ),
  ];
  assert_closed_str_enum(&phoenix_ixs, "PhoenixInstructionKind");
  for (kind, wire) in phoenix_ixs {
    assert_eq!(kind.anchor_seed(), format!("global:{wire}"));
  }

  let flight_ixs = [
    (FlightInstructionKind::RegisterBuilder, "register_builder"),
    (FlightInstructionKind::UpdateFee, "update_fee"),
    (FlightInstructionKind::ProxyInstruction, "proxy_instruction"),
    (
      FlightInstructionKind::ProxyInstructionWithFeeOverride,
      "proxy_instruction_with_fee_override",
    ),
    (FlightInstructionKind::OnboardTrader, "onboard_trader"),
    (
      FlightInstructionKind::SetOnboarderSigner,
      "set_onboarder_signer",
    ),
  ];
  assert_closed_str_enum(&flight_ixs, "FlightInstructionKind");
  for (kind, wire) in flight_ixs {
    assert_eq!(kind.anchor_seed(), format!("global:{wire}"));
  }

  let ember_ixs = [
    (EmberInstructionKind::Deposit, "deposit"),
    (EmberInstructionKind::Withdraw, "withdraw"),
  ];
  assert_closed_str_enum(&ember_ixs, "EmberInstructionKind");
  for (kind, wire) in ember_ixs {
    assert_eq!(kind.anchor_seed(), format!("global:{wire}"));
  }

  let hawkeye_ixs = [
    (HawkeyeInstructionKind::Margin, "view_margin"),
    (
      HawkeyeInstructionKind::MarginForAsset,
      "view_margin_for_asset",
    ),
    (
      HawkeyeInstructionKind::LiquidationPrice,
      "view_liquidation_price",
    ),
    (HawkeyeInstructionKind::Bbo, "view_bbo"),
    (HawkeyeInstructionKind::Funding, "view_funding"),
    (HawkeyeInstructionKind::OrderQuote, "view_order_quote"),
  ];
  assert_closed_str_enum(&hawkeye_ixs, "HawkeyeInstructionKind");
  for (kind, wire) in hawkeye_ixs {
    assert_eq!(kind.anchor_seed(), format!("global:{wire}"));
  }

  let flicker_ixs = [
    (
      FlickerInstructionKind::CreateTwapAccount,
      "create_twap_account",
    ),
    (FlickerInstructionKind::PlaceTwapOrder, "place_twap_order"),
    (
      FlickerInstructionKind::ExecuteTwapOrder,
      "execute_twap_order",
    ),
    (FlickerInstructionKind::CancelTwapOrder, "cancel_twap_order"),
    (
      FlickerInstructionKind::CloseInactiveTwapAccount,
      "close_inactive_twap_account",
    ),
  ];
  assert_closed_str_enum(&flicker_ixs, "FlickerInstructionKind");
  for (kind, wire) in flicker_ixs {
    assert_eq!(kind.anchor_seed(), format!("global:{wire}"));
  }
}

#[test]
fn core_decimal_ids_error_and_solana_conversions() {
  let parts = Decimal::from_parts(12_345, 0, 0, false, 2);
  assert_eq!(parts.to_string(), "123.45");
  assert!(Decimal::from_scaled_i64(1, 29).is_none());
  assert_eq!(Decimal::try_from("12.34").unwrap().to_string(), "12.34");
  assert_eq!(Decimal::ONE + Decimal::TEN, Decimal::from(11_u8));
  assert_eq!(Decimal::TEN - Decimal::ONE, Decimal::from(9_i8));
  assert_eq!(Decimal::from(16_u16), Decimal::from(16_i16));
  assert_eq!(Decimal::from(64_u64), Decimal::from(64_i64));

  assert_int_id_newtype::<AssetId, u32>(7, "7");
  assert_int_id_newtype::<CollateralAssetIndex, u32>(42, "42");
  assert_int_id_newtype::<TraderPdaIndex, u8>(3, "3");
  assert_int_id_newtype::<SubaccountIndex, u8>(2, "2");
  assert_int_id_newtype::<OrderSequenceNumber, u64>(99, "99");
  assert_int_id_newtype::<BaseLots, u64>(100, "100");
  assert_int_id_newtype::<SignedBaseLots, i64>(-50, "-50");
  assert_int_id_newtype::<Ticks, u64>(1234, "1234");
  assert_int_id_newtype::<QuoteAtoms, u64>(5000, "5000");
  assert_int_id_newtype::<SignedQuoteAtoms, i64>(-5000, "-5000");
  assert_int_id_newtype::<Bps, u32>(25, "25");
  assert_int_id_newtype::<SlotU64, u64>(480_290_759, "480290759");

  let sseq = StringSequenceNumber::new(1_048_576);
  assert_eq!(StringSequenceNumber::from(1_048_576_u64), sseq);
  assert_eq!(u64::from(sseq), 1_048_576);
  assert_eq!(sseq.to_string(), "1048576");

  let coid = ClientOrderId::from(77_u64);
  assert_eq!(coid.get(), 77);
  assert_eq!(ClientOrderId::from(77_u128), coid);
  assert_eq!(u128::from(coid), 77);
  assert_eq!(ClientOrderId::ZERO.get(), 0);

  let sslot = StringSlotU64::from(42_u64);
  assert_eq!(u64::from(sslot), 42);
  assert_eq!(StringSlotU64::from(SlotU64::new(42)), sslot);
  assert_eq!(SlotU64::from(sslot), SlotU64::new(42));
  assert_eq!(sslot.to_string(), "42");

  let tsec = TimestampSec::from(1_700_000_000_i64);
  assert!(TimestampSec::ZERO.is_zero());
  assert!(!tsec.is_zero());
  assert_eq!(i64::from(tsec), 1_700_000_000);
  assert_eq!(tsec.to_string(), "1700000000");
  assert_eq!(TimestampSec::from_str("1700000000").unwrap(), tsec);

  let tms = TimestampMs::from(1_700_000_000_500_i64);
  assert!(TimestampMs::ZERO.is_zero());
  assert!(!tms.is_zero());
  assert_eq!(tms.as_millis(), 1_700_000_000_500);
  assert_eq!(tms.as_secs_trunc(), tsec);
  assert_eq!(
    tms.as_string_timestamp_ms(),
    StringTimestampMs::new(1_700_000_000_500)
  );
  assert_eq!(i64::from(tms), 1_700_000_000_500);
  assert_eq!(tms.to_string(), "1700000000500");
  assert_eq!(TimestampMs::from_str("1700000000500").unwrap(), tms);

  let stms = StringTimestampMs::from(1_700_000_000_500_i64);
  assert!(StringTimestampMs::ZERO.is_zero());
  assert!(!stms.is_zero());
  assert_eq!(i64::from(stms), 1_700_000_000_500);
  assert_eq!(StringTimestampMs::from(tms), stms);
  assert_eq!(TimestampMs::from(stms), tms);
  assert_eq!(stms.to_string(), "1700000000500");

  let code = ApiErrorCode::new(429);
  assert_eq!(code.get(), 429);
  assert!(code.is_rate_limit());
  assert!(!ApiErrorCode::BAD_REQUEST.is_rate_limit());
  assert!(ApiErrorCode::FORBIDDEN.is_auth_error());
  assert!(!ApiErrorCode::NOT_FOUND.is_auth_error());
  assert_eq!(ApiErrorCode::from(404), ApiErrorCode::NOT_FOUND);
  assert_eq!(i32::from(code), 429);
  assert_eq!(code.to_string(), "429");

  assert_eq!(
    InvalidPubkeyError::from(Base58Error::InvalidLength),
    InvalidPubkeyError::new()
  );
  assert_eq!(
    InvalidSignatureError::from(Base58Error::InvalidCharacter),
    InvalidSignatureError::new()
  );

  // Non-ASCII Base58 character check + Pubkey/Signature/ProgramIds conversions.
  assert_eq!(
    Pubkey::from_base58("\u{0080}"),
    Err(Base58Error::InvalidCharacter)
  );
  let pk_arr = [9_u8; 32];
  let pk = Pubkey::from(pk_arr);
  assert!(!pk.is_zero());
  assert_eq!(pk.to_bytes(), pk_arr);
  assert_eq!(pk.as_ref(), &pk_arr[..]);
  assert_eq!(<[u8; 32]>::from(pk), pk_arr);
  assert_eq!(Pubkey::try_from(&pk_arr[..]).unwrap(), pk);
  assert_eq!(
    Pubkey::try_from("11111111111111111111111111111111").unwrap(),
    Pubkey::ZERO
  );
  assert!(format!("{pk:?}").starts_with("Pubkey("));

  let sig_arr = [7_u8; 64];
  let sig = Signature::from(sig_arr);
  assert!(!sig.is_zero());
  assert_eq!(sig.to_bytes(), sig_arr);
  assert_eq!(sig.as_bytes(), &sig_arr);
  assert_eq!(sig.as_ref(), &sig_arr[..]);
  assert_eq!(<[u8; 64]>::from(sig), sig_arr);
  assert_eq!(Signature::try_from(&sig_arr[..]).unwrap(), sig);
  let sig_str = sig.to_string();
  assert_eq!(Signature::try_from(sig_str.as_str()).unwrap(), sig);
  assert!(format!("{sig:?}").starts_with("Signature("));

  assert_eq!(ProgramIds::default(), ProgramIds::PROD);
}

#[cfg(feature = "serde")]
mod serde_core_tests {
  use super::*;
  use crate::Empty;

  #[test]
  fn decimal_accepts_json_numbers_and_strings_and_round_trips() {
    let f: Decimal = serde_json::from_str("82.00999999999999").unwrap();
    assert_eq!(f.to_string(), "82.00999999999999");
    assert_eq!(serde_json::to_string(&f).unwrap(), r#""82.00999999999999""#);

    let f2: Decimal = serde_json::from_value(serde_json::json!(179.67000000000002_f64)).unwrap();
    assert_eq!(f2.to_string(), "179.67000000000002");

    let neg_zero: Decimal = serde_json::from_str("-0.0").unwrap();
    assert_eq!(neg_zero, Decimal::ZERO);
    assert_eq!(neg_zero.to_string(), "0");

    let str_val: Decimal = serde_json::from_str(r#""100.5000""#).unwrap();
    assert_eq!(serde_json::to_string(&str_val).unwrap(), r#""100.5000""#);

    let int_val: Decimal = serde_json::from_str("-42").unwrap();
    assert_eq!(int_val, Decimal::from(-42_i32));

    let sci_val: Decimal = serde_json::from_str(r#""2.5e-5""#).unwrap();
    assert_eq!(sci_val.to_string(), "0.000025");

    assert!(serde_json::from_str::<Decimal>("true").is_err());
    assert!(serde_json::from_str::<Decimal>(r#""bad""#).is_err());
  }

  #[test]
  fn pubkey_signature_string_slots_and_empty_serde() {
    let pk_json = r#""EtrnLzgbS7nMMy5fbD42kXiUzGg8XQzJ972Xtk1cjWih""#;
    let pk: Pubkey = serde_json::from_str(pk_json).unwrap();
    assert_eq!(pk, ProgramIds::PROD_PHOENIX);
    assert_eq!(serde_json::to_string(&pk).unwrap(), pk_json);
    let pk_val: Pubkey = serde_json::from_value(serde_json::json!(
      "EtrnLzgbS7nMMy5fbD42kXiUzGg8XQzJ972Xtk1cjWih"
    ))
    .unwrap();
    assert_eq!(pk_val, ProgramIds::PROD_PHOENIX);
    assert!(serde_json::from_str::<Pubkey>(r#""invalid-0-O-I-l""#).is_err());

    let sig = Signature::new_from_array([0x5A; 64]);
    let sig_json = serde_json::to_string(&sig).unwrap();
    assert_eq!(serde_json::from_str::<Signature>(&sig_json).unwrap(), sig);

    let quoted_slot: StringSlotU64 = serde_json::from_str(r#""480290723""#).unwrap();
    assert_eq!(quoted_slot.get(), 480_290_723);
    assert_eq!(
      serde_json::to_string(&quoted_slot).unwrap(),
      r#""480290723""#
    );
    let unquoted_slot = serde_json::from_str::<StringSlotU64>("480290723");
    #[cfg(feature = "strict-serde")]
    assert!(unquoted_slot.is_err());
    #[cfg(not(feature = "strict-serde"))]
    assert_eq!(unquoted_slot.unwrap().get(), 480_290_723);

    let quoted_ts: StringTimestampMs = serde_json::from_str(r#""1797011106000""#).unwrap();
    assert_eq!(quoted_ts.as_millis(), 1_797_011_106_000);
    assert_eq!(
      serde_json::to_string(&quoted_ts).unwrap(),
      r#""1797011106000""#
    );
    let unquoted_ts = serde_json::from_str::<StringTimestampMs>("1797011106000");
    #[cfg(feature = "strict-serde")]
    assert!(unquoted_ts.is_err());
    #[cfg(not(feature = "strict-serde"))]
    assert_eq!(unquoted_ts.unwrap().as_millis(), 1_797_011_106_000);

    let coid = ClientOrderId::new(123_456_789_012_345_678_901_234);
    let coid_json = serde_json::to_string(&coid).unwrap();
    assert_eq!(coid_json, r#""123456789012345678901234""#);
    assert_eq!(
      serde_json::from_str::<ClientOrderId>(&coid_json).unwrap(),
      coid
    );
    assert_eq!(
      serde_json::from_str::<ClientOrderId>("999").unwrap(),
      ClientOrderId::new(999)
    );

    assert_eq!(serde_json::from_str::<Empty>("null").unwrap(), Empty);
    assert_eq!(serde_json::from_str::<Empty>("{}").unwrap(), Empty);
    assert_eq!(serde_json::to_string(&Empty).unwrap(), "{}");
    let extra_empty = serde_json::from_str::<Empty>(r#"{"unexpected":1}"#);
    #[cfg(feature = "strict-serde")]
    assert!(extra_empty.is_err());
    #[cfg(not(feature = "strict-serde"))]
    assert_eq!(extra_empty.unwrap(), Empty);

    let ui: UiValue = serde_json::from_str(r#"{"value":"500","decimals":4,"ui":0.05}"#).unwrap();
    assert_eq!(ui.decimals(), 4);
    assert_eq!(ui.ui().to_string(), "0.05");
  }

  #[test]
  fn serde_core_visitors_stack_str_and_error_paths() {
    use core::fmt::Write as _;

    use serde::Deserialize as _;

    use crate::utils::serde::{StackStr, serialize_display_str};

    let mut small = StackStr::<4>::new();
    small.write_str("12").unwrap();
    assert_eq!(small.as_str(), "12");
    assert!(small.write_str("345").is_err());

    let fallback =
      serialize_display_str::<2, _, _>(&12345_u64, serde_json::value::Serializer).unwrap();
    assert_eq!(fallback, serde_json::json!("12345"));

    // Scientific lossy rounding (>28 fractional digits) + underflow/overflow in Decimal::visit_f64.
    let lossy: Decimal = serde_json::from_str("2.710505431213761e-20").unwrap();
    assert_eq!(lossy.to_string(), "0.0000000000000000000271050543");
    assert!(serde_json::from_str::<Decimal>("1e-29").is_err());
    assert!(serde_json::from_str::<Decimal>("1e100").is_err());

    // Invalid string / type error paths for custom visitors.
    assert!(serde_json::from_str::<StringSlotU64>(r#""bad-slot""#).is_err());
    assert!(serde_json::from_str::<StringTimestampMs>(r#""bad-ts""#).is_err());
    assert!(serde_json::from_str::<ClientOrderId>("false").is_err());
    assert!(serde_json::from_str::<ClientOrderId>("-1").is_err());
    assert!(serde_json::from_str::<ClientOrderId>(r#""bad-coid""#).is_err());
    assert!(serde_json::from_str::<Pubkey>("123").is_err());
    assert!(serde_json::from_str::<Signature>("123").is_err());
    assert!(serde_json::from_str::<Signature>(r#""bad-sig""#).is_err());
    assert!(serde_json::from_str::<Empty>("123").is_err());

    struct NoneDeserializer;

    impl<'de> serde::Deserializer<'de> for NoneDeserializer {
      type Error = serde_json::Error;

      fn deserialize_any<V: serde::de::Visitor<'de>>(
        self,
        visitor: V,
      ) -> Result<V::Value, Self::Error> {
        visitor.visit_none()
      }

      serde::forward_to_deserialize_any! {
        bool i8 i16 i32 i64 i128 u8 u16 u32 u64 u128 f32 f64 char str string
        bytes byte_buf option unit unit_struct newtype_struct seq tuple
        tuple_struct map struct enum identifier ignored_any
      }
    }

    assert_eq!(Empty::deserialize(NoneDeserializer).unwrap(), Empty);
  }
}

#[cfg(any(feature = "std", feature = "alloc"))]
mod alloc_tests {
  use core::borrow::Borrow;
  #[cfg(target_has_atomic = "ptr")]
  use std::{borrow::Cow, boxed::Box};
  use std::{format, string::String};

  use super::*;
  use crate::{
    ApiError, ApiErrorCode, AssetClass, AssetSymbol, CalendarSessionKind, ClientId,
    CollateralEventKind, MarketCalendarId, MarketStatus, MarketSymbol, NonceId, OrderStatus,
    OrderType, PositionId, ReferralCode, RunningState, WsChannel,
    rest::auth::{PrivyLoginRequest, RefreshTokenRequest},
    rpc::JsonRpcId,
    ws::{
      WsCandlesSubscription, WsClientMessage, WsExchangeSubscription, WsFillsSubscription,
      WsL2BookSubscription, WsMarketStatsV2Subscription, WsOptionalSymbolSubscription,
      WsOrderbookSubscription, WsSubscription, WsTraderSubscription,
    },
  };

  #[test]
  fn utf8_bytes_alloc_thin_vec_and_open_enums() {
    #[cfg(target_has_atomic = "ptr")]
    {
      let owned = String::from("phoenix-eternal-perpetuals-on-solana-long-string");
      let u = Utf8Bytes::from(owned.clone());
      assert_eq!(u, owned);
      assert_eq!(owned, u);
      assert_eq!(u, Cow::Borrowed(owned.as_str()));
      assert_eq!(Cow::Borrowed(owned.as_str()), u);
      let boxed: Box<str> = owned.clone().into_boxed_str();
      assert_eq!(Utf8Bytes::from(boxed), u);
      assert_eq!(Utf8Bytes::from(Cow::Owned(owned.clone())), u);
      assert_eq!(u.into_string(), owned);

      let v = ThinVec::from_slice(&[10_u32, 20, 30]);
      let v2 = v.clone();
      assert!(ThinVec::ptr_eq(&v, &v2));
      assert_eq!(v.strong_count(), 2);
      let mut v3 = v2;
      let taken = v3.take();
      assert!(v3.is_empty());
      assert_eq!(taken.as_slice(), &[10, 20, 30]);
    }

    let sym = MarketSymbol::from_static("SOL");
    assert_eq!(sym.as_str(), "SOL");
    assert_eq!(MarketSymbol::from_str("SOL").unwrap(), sym);
    assert_eq!(AssetSymbol::from("JitoSOL").as_str(), "JitoSOL");
    assert_eq!(ClientId::from(String::from("cid-1")).as_str(), "cid-1");
    assert_eq!(NonceId::from("nonce-1").as_str(), "nonce-1");

    // Open enums (borrowed &str, owned Utf8Bytes, and owned String) & vitrina::View &str projection
    assert_eq!(RunningState::from("active"), RunningState::Active);
    assert!(RunningState::from("customMode").is_other());
    assert_eq!(
      RunningState::from(Utf8Bytes::from_static("customMode")),
      RunningState::from(String::from("customMode"))
    );
    assert_eq!(
      RunningState::from(Utf8Bytes::from_static("active")),
      RunningState::Active
    );
    assert_eq!(MarketStatus::from("reduceOnly"), MarketStatus::ReduceOnly);
    assert_eq!(AssetClass::from("commodities"), AssetClass::Commodities);
    assert_eq!(WsChannel::from("error"), WsChannel::Error);
    assert_eq!(
      WsChannel::from("subscriptionStatus"),
      WsChannel::SubscriptionStatus
    );
    assert_eq!(OrderType::from("postOnly"), OrderType::PostOnly);
    assert_eq!(
      OrderStatus::from("partiallyFilled"),
      OrderStatus::PartiallyFilled
    );
    assert_eq!(
      CollateralEventKind::from("funding"),
      CollateralEventKind::Funding
    );
    assert_eq!(
      CalendarSessionKind::from("afterHours"),
      CalendarSessionKind::AfterHours
    );

    let err = ApiError::new("invalid_refresh_token")
      .with_code(ApiErrorCode::UNAUTHORIZED)
      .with_message(Utf8Bytes::from_static("refresh token already spent"));
    assert!(err.is_terminal_auth_refresh_error());
    assert_eq!(err.error(), "invalid_refresh_token");
    assert_eq!(err.message(), Some("refresh token already spent"));
    assert!(err.code().unwrap().is_auth_error());

    // Secret redaction in Debug
    let refresh = RefreshTokenRequest::new("super-secret-refresh-token");
    let refresh_dbg = format!("{refresh:?}");
    assert!(!refresh_dbg.contains("super-secret"));
    assert!(refresh_dbg.contains("REDACTED"));

    let privy = PrivyLoginRequest::new("privy-secret-jwt");
    let privy_dbg = format!("{privy:?}");
    assert!(!privy_dbg.contains("privy-secret"));
    assert!(privy_dbg.contains("REDACTED"));
  }

  fn assert_string_id_newtype<T>(sample: &'static str)
  where
    T: Clone
      + fmt::Debug
      + fmt::Display
      + Eq
      + core::ops::Deref<Target = str>
      + AsRef<str>
      + Borrow<str>
      + From<Utf8Bytes>
      + for<'a> From<&'a str>
      + From<String>
      + FromStr<Err = packvec::TryPutError>
      + PartialEq<str>
      + for<'a> PartialEq<&'a str>,
    Utf8Bytes: From<T>,
    str: PartialEq<T>,
    for<'a> &'a str: PartialEq<T>,
  {
    let from_utf8 = T::from(Utf8Bytes::from_static(sample));
    let from_ref = T::from(sample);
    let from_string = T::from(String::from(sample));
    let from_parsed = T::from_str(sample).unwrap();
    assert_eq!(from_utf8, from_ref);
    assert_eq!(from_utf8, from_string);
    assert_eq!(from_utf8, from_parsed);
    let deref_str: &str = &from_utf8;
    assert_str_eq(deref_str, sample);
    assert_str_eq(from_utf8.as_ref(), sample);
    assert_str_eq(Borrow::<str>::borrow(&from_utf8), sample);
    assert_eq!(from_utf8.to_string(), sample);
    assert!(<T as PartialEq<str>>::eq(&from_utf8, sample));
    assert!(<T as PartialEq<&str>>::eq(&from_utf8, &sample));
    assert!(<str as PartialEq<T>>::eq(sample, &from_utf8));
    assert!(<&str as PartialEq<T>>::eq(&sample, &from_utf8));
    assert_eq!(Utf8Bytes::from(from_utf8), sample);
  }

  fn assert_open_str_enum<T>(cases: &[(T, &'static str)])
  where
    T: Clone
      + fmt::Debug
      + fmt::Display
      + Eq
      + AsRef<str>
      + for<'a> From<&'a str>
      + From<Utf8Bytes>
      + From<String>
      + FromStr<Err = core::convert::Infallible>
      + PartialEq<str>
      + for<'a> PartialEq<&'a str>,
    str: PartialEq<T>,
    for<'a> &'a str: PartialEq<T>,
  {
    for (variant, wire) in cases {
      let wire: &'static str = wire;
      assert_str_eq(variant.as_ref(), wire);
      assert_eq!(variant.to_string(), wire);
      assert_eq!(&T::from(wire), variant);
      assert_eq!(&T::from(Utf8Bytes::from_static(wire)), variant);
      assert_eq!(&T::from(String::from(wire)), variant);
      assert_eq!(&T::from_str(wire).unwrap(), variant);
      assert!(<T as PartialEq<str>>::eq(variant, wire));
      assert!(<T as PartialEq<&str>>::eq(variant, &wire));
      assert!(<str as PartialEq<T>>::eq(wire, variant));
      assert!(<&str as PartialEq<T>>::eq(&wire, variant));
    }
    let custom = "__custom_wire__";
    let other = T::from(custom);
    assert_str_eq(other.as_ref(), custom);
    assert_eq!(other.to_string(), custom);
    assert_eq!(T::from(Utf8Bytes::from_static(custom)), other);
    assert_eq!(T::from(String::from(custom)), other);
    assert_eq!(T::from_str(custom).unwrap(), other);
    assert!(<T as PartialEq<str>>::eq(&other, custom));
    assert!(<T as PartialEq<&str>>::eq(&other, &custom));
    assert!(<str as PartialEq<T>>::eq(custom, &other));
    assert!(<&str as PartialEq<T>>::eq(&custom, &other));
  }

  #[test]
  fn alloc_open_enums_string_ids_and_conversions() {
    assert_eq!(
      Decimal::try_from(String::from("12.34"))
        .unwrap()
        .to_string(),
      "12.34"
    );
    assert_eq!(Side::try_from(String::from("bid")), Ok(Side::Bid));
    assert!(Side::try_from(String::from("bad")).is_err());

    let sym = MarketSymbol::new(Utf8Bytes::from_static("SOL"));
    assert_eq!(sym.into_inner(), "SOL");
    assert_string_id_newtype::<MarketSymbol>("SOL");
    assert_string_id_newtype::<AssetSymbol>("USDC");
    assert_string_id_newtype::<PositionId>("pos-1");
    assert_string_id_newtype::<MarketCalendarId>("us_equities");
    assert_string_id_newtype::<ReferralCode>("REF42");
    assert_string_id_newtype::<NonceId>("nonce-9");
    assert_string_id_newtype::<ClientId>("client-9");

    assert_open_str_enum(&[
      (RunningState::Active, "active"),
      (RunningState::Paused, "paused"),
      (RunningState::PostOnly, "postOnly"),
      (RunningState::ReduceOnly, "reduceOnly"),
      (RunningState::Halted, "halted"),
      (RunningState::Maintenance, "maintenance"),
    ]);
    assert_open_str_enum(&[
      (MarketStatus::Active, "active"),
      (MarketStatus::PostOnly, "postOnly"),
      (MarketStatus::ReduceOnly, "reduceOnly"),
      (MarketStatus::Paused, "paused"),
      (MarketStatus::Closed, "closed"),
      (MarketStatus::Delisted, "delisted"),
      (MarketStatus::Settling, "settling"),
    ]);
    assert_open_str_enum(&[
      (AssetClass::Crypto, "crypto"),
      (AssetClass::Equities, "equities"),
      (AssetClass::Commodities, "commodities"),
      (AssetClass::Forex, "forex"),
      (AssetClass::Etf, "etf"),
    ]);
    assert_open_str_enum(&[
      (WsChannel::Exchange, "exchange"),
      (WsChannel::L2Book, "l2Book"),
      (WsChannel::Orderbook, "orderbook"),
      (WsChannel::AllMids, "allMids"),
      (WsChannel::MarketStatsV2, "marketStatsV2"),
      (WsChannel::SpotCollateralStats, "spotCollateralStats"),
      (WsChannel::MarkPrice, "markPrice"),
      (WsChannel::FundingRate, "fundingRate"),
      (WsChannel::Fills, "fills"),
      (WsChannel::Trades, "trades"),
      (WsChannel::Candles, "candles"),
      (WsChannel::Market, "market"),
      (WsChannel::TraderState, "traderState"),
      (WsChannel::Twap, "twap"),
      (WsChannel::SubscriptionStatus, "subscriptionStatus"),
      (WsChannel::Error, "error"),
    ]);
    assert_open_str_enum(&[
      (OrderType::Limit, "limit"),
      (OrderType::Market, "market"),
      (OrderType::PostOnly, "postOnly"),
      (OrderType::ImmediateOrCancel, "immediateOrCancel"),
      (OrderType::StopLoss, "stopLoss"),
      (OrderType::TakeProfit, "takeProfit"),
      (OrderType::Twap, "twap"),
    ]);
    assert_open_str_enum(&[
      (OrderStatus::Open, "open"),
      (OrderStatus::PartiallyFilled, "partiallyFilled"),
      (OrderStatus::Filled, "filled"),
      (OrderStatus::Cancelled, "cancelled"),
      (OrderStatus::Expired, "expired"),
      (OrderStatus::Rejected, "rejected"),
      (OrderStatus::Triggered, "triggered"),
    ]);
    assert_open_str_enum(&[
      (CollateralEventKind::Deposit, "deposit"),
      (CollateralEventKind::Withdraw, "withdraw"),
      (CollateralEventKind::Transfer, "transfer"),
      (CollateralEventKind::Swap, "swap"),
      (CollateralEventKind::Funding, "funding"),
      (CollateralEventKind::Fee, "fee"),
      (CollateralEventKind::Liquidation, "liquidation"),
      (CollateralEventKind::RealizedPnl, "realizedPnl"),
    ]);
    assert_open_str_enum(&[
      (CalendarSessionKind::Regular, "regular"),
      (CalendarSessionKind::PreMarket, "preMarket"),
      (CalendarSessionKind::AfterHours, "afterHours"),
      (CalendarSessionKind::Closed, "closed"),
      (CalendarSessionKind::Holiday, "holiday"),
      (CalendarSessionKind::Continuous, "continuous"),
    ]);

    let rpc_id = JsonRpcId::from(9_u64);
    assert_eq!(rpc_id.get(), 9);
    assert_eq!(u64::from(rpc_id), 9);
    assert_eq!(rpc_id.to_string(), "9");
    assert_eq!(JsonRpcId::from_str("9").unwrap(), rpc_id);
    assert!(JsonRpcId::from_str("bad").is_err());

    let trader = WsTraderSubscription::new(ProgramIds::PROD_LOG_AUTHORITY, TraderPdaIndex::new(0));
    let all_subs = [
      (
        WsSubscription::Exchange(WsExchangeSubscription::default()),
        "exchange",
        WsChannel::Exchange,
      ),
      (
        WsSubscription::L2Book(WsL2BookSubscription::new(MarketSymbol::from_static("SOL"))),
        "l2Book",
        WsChannel::L2Book,
      ),
      (
        WsSubscription::Orderbook(WsOrderbookSubscription::new(MarketSymbol::from_static(
          "SOL",
        ))),
        "orderbook",
        WsChannel::Orderbook,
      ),
      (WsSubscription::AllMids, "allMids", WsChannel::AllMids),
      (
        WsSubscription::MarketStatsV2(WsMarketStatsV2Subscription::default()),
        "marketStatsV2",
        WsChannel::MarketStatsV2,
      ),
      (
        WsSubscription::SpotCollateralStats,
        "spotCollateralStats",
        WsChannel::SpotCollateralStats,
      ),
      (
        WsSubscription::MarkPrice(WsOptionalSymbolSubscription::default()),
        "markPrice",
        WsChannel::MarkPrice,
      ),
      (
        WsSubscription::FundingRate(WsOptionalSymbolSubscription::default()),
        "fundingRate",
        WsChannel::FundingRate,
      ),
      (
        WsSubscription::Fills(WsFillsSubscription::default()),
        "fills",
        WsChannel::Fills,
      ),
      (
        WsSubscription::Trades(WsOptionalSymbolSubscription::default()),
        "trades",
        WsChannel::Trades,
      ),
      (
        WsSubscription::Candles(WsCandlesSubscription::new(
          MarketSymbol::from_static("SOL"),
          CandleTimeframe::M1,
        )),
        "candles",
        WsChannel::Candles,
      ),
      (
        WsSubscription::Market(WsOptionalSymbolSubscription::default()),
        "market",
        WsChannel::Market,
      ),
      (
        WsSubscription::TraderState(trader),
        "traderState",
        WsChannel::TraderState,
      ),
      (WsSubscription::Twap(trader), "twap", WsChannel::Twap),
      (
        WsSubscription::Other(Utf8Bytes::from_static("customChan")),
        "customChan",
        WsChannel::Other(Utf8Bytes::from_static("customChan")),
      ),
    ];
    for (sub, name, ch) in all_subs {
      assert_eq!(sub.channel_name(), name);
      assert_eq!(sub.channel(), ch);
    }

    let unsub = WsClientMessage::unsubscribe(WsSubscription::AllMids);
    assert_eq!(unsub.action(), WsClientAction::Unsubscribe);
    assert_eq!(unsub.subscription(), &WsSubscription::AllMids);
  }
}

#[cfg(all(feature = "serde", any(feature = "std", feature = "alloc")))]
mod serde_full_tests {
  use std::{boxed::Box, format, string::String, vec};

  use serde::Deserialize;

  use super::*;
  use crate::{
    AssetClass, AssetSymbol, CalendarSessionKind, CollateralEventKind, CommodityMarketState,
    EarningsTime, Empty, ExchangeSnapshotReason, LiquidationKind, LiquidationRole, LiquidationType,
    LiquidityRole, MarketStatus, MarketSymbol, OrderStatus, OrderType, PnlResolution,
    PositionCloseReason, PositionEventKind, PositionSeriesResolution, PositionStatus,
    PositionTradeAction, RiskState, RiskTier, RunningState, TradeType, TraderActivityState,
    TraderStateMessageType, TraderStateRowChangeKind, ValidationRule, WsChannel,
    rest::{
      auth::{AuthNonce, AuthSession, JwksResponse, WalletLoginRequest},
      companion::{
        EmberVaultDepositRequest, EmberVaultPosition, EmberVaultSummary, EmberVaultWithdrawRequest,
        FlickerTwapConfig, FlickerTwapStatus, FlightBuilderConfig, FlightBuilderStateSummary,
        FlightEscrowSummary, HawkeyeBboView, HawkeyeLiquidationView, HawkeyeMarginView,
        HawkeyeOrderQuote,
      },
      exchange::{
        CollateralAssetsResponse, ExchangeKeys, ExchangeSnapshot, ExchangeStatus, ExchangeView,
        MarketCalendar, MarketCalendarTransition, MarketInfo,
      },
      ix::{
        AttachedConditionalSpec, BuildRegisterIxsRequest, BuildTxResponse,
        CancelConditionalOrderRequest, CollateralSwapRequest, InviteCheckResponse,
        PlaceIsolatedLimitOrderRequest, PlaceIsolatedLimitOrderWithConditionalsRequest,
        PlaceIsolatedMarketOrderRequest, PlaceStopLossOrderRequest, ReferralActivationPermission,
      },
      market::{
        Candle, CandlesV2Response, FundingOverview, FundingOverviewResponse, FundingRatePoint,
        FundingRatesResponse, MarkPriceSnapshot, MarketStatsHistoryResponse, MarketStatsLatest,
        MarketsStatsLatestResponse, OrderbookLevel, OrderbookSnapshot, PriceHistoryResponse,
        TradeFill, TradeFillsResponse,
      },
      trader::{
        CollateralHistoryEntry, CollateralHistoryV2Response, CollateralTotals, FundingHistoryEntry,
        FundingHistoryResponse, FundingHourlyHistoryResponse, LiquidationHistoryResponse,
        LiquidationRecord, MarketPnl, NotificationsAckRequest, OrderHistoryV2, PnlSummary,
        PortfolioValuePoint, Position, PositionEventsResponse, PositionListResponse,
        PositionSeries, PositionTradesResponse, TradeHistoryResponse, TraderCapabilities,
        TraderState, TraderStateEscrowAction, TraderStateSnapshotResponse, TraderView,
        TwapSnapshot,
      },
    },
    rpc::{
      AccountInfoResult, EncodedAccountData, JsonRpcId, JsonRpcRequest, JsonRpcResponse,
      LatestBlockhash, RpcContextValue, RpcTransactionError, SendTransactionConfig,
      SignatureStatus, SimulateTransactionResult,
    },
    utils::serde::BufferedValue,
    ws::{
      ExchangeDeltaOp, ExchangeMarketParameterUpdate, SpotCollateralParamChange,
      SpotCollateralStatsEvent, WsCandlesSubscription, WsClientMessage, WsExchangeMessage,
      WsExchangeSubscription, WsFillsSubscription, WsL2BookSubscription,
      WsMarketStatsV2Subscription, WsOptionalSymbolSubscription, WsOrderbookSubscription,
      WsServerMessage, WsSubscription, WsTraderSubscription,
    },
  };

  #[test]
  fn rest_exchange_collateral_orderbook_and_stats_fixtures() {
    // Live-verified GET /v1/view/exchange/status
    let status_json =
      r#"{"active":true,"runningState":"active","gated":true,"withdrawalsAvailable":true}"#;
    let status: ExchangeStatus = serde_json::from_str(status_json).unwrap();
    assert!(status.active());
    assert_eq!(status.running_state(), &RunningState::Active);
    assert!(status.gated());
    assert!(status.withdrawals_available());

    let status_unknown = serde_json::from_str::<ExchangeStatus>(
      r#"{"active":true,"runningState":"futureMode","gated":false,"withdrawalsAvailable":true}"#,
    );
    #[cfg(feature = "strict-serde")]
    assert!(status_unknown.is_err());
    #[cfg(not(feature = "strict-serde"))]
    assert!(status_unknown.unwrap().running_state().is_other());

    // Live-verified GET /v1/view/exchange/keys
    let auth_set = r#"{
      "rootAuthority": "GPgADQrhzGoUgLqxsZMKvSpwcLaJFVTq6gEixKhmcwpm",
      "riskAuthority": "8wTcJdg4Xw3wnvmBu7Sokn3c2UnnHUhuB5g9sfeCMidR",
      "marketAuthority": "8wTcJdg4Xw3wnvmBu7Sokn3c2UnnHUhuB5g9sfeCMidR",
      "oracleAuthority": "8wTcJdg4Xw3wnvmBu7Sokn3c2UnnHUhuB5g9sfeCMidR",
      "adlAuthority": "pDCif8ciTpF9KNUnLWq78i8cRpb9LVbNJqBUwefi4TC",
      "cancelAuthority": "DKkunAPfdJAf7vuQrh6gvY5tF9JMXFJKev7CGtUffdkp",
      "backstopAuthority": "GF1sYSqqt2v7sKojPejdGrm4rWZBKCFpP4sFznu4yMF1"
    }"#;
    let keys_json = format!(
      r#"{{
      "globalConfig": "2zskx2iyCvb6Stg7RBZkt1f6MrF4dpYtMG3yMvKwqtUZ",
      "currentAuthorities": {auth_set},
      "pendingAuthorities": {auth_set},
      "canonicalMint": "EPjFWdd5AufqSSqeM2qN1xzybapC8G4wEGGkZwyTDt1v",
      "globalVault": "PhUsd11YkbjSaWjFncfAAmatntsjx3MgDR9B6g1ks3A",
      "perpAssetMap": "EtrnLzgbS7nMMy5fbD42kXiUzGg8XQzJ972Xtk1cjWih",
      "globalTraderIndex": ["GdxfTLSsdSY37G6fZoYtdGDSfgFnbT2EmRpuePZxWShS"],
      "activeTraderBuffer": ["F1ightu9cujFYo34k9CabifLrJT8qzfDVM2Q7BqhJn2W"],
      "withdrawQueue": "EMBERpYNE6ehWmXymZZS2skiFmCa9V5dp14e1iduM5qy"
    }}"#
    );
    let keys: ExchangeKeys = serde_json::from_str(&keys_json).unwrap();
    assert_eq!(keys.global_config(), ProgramIds::PROD_GLOBAL_CONFIG);
    assert_eq!(keys.canonical_mint(), ProgramIds::CANONICAL_USDC_MINT);
    assert_eq!(keys.global_trader_index().len(), 1);

    // Live-verified GET /v1/collateral/assets (quoted string slot + sentinel asset indices)
    let collateral_json = r##"{
      "slot": "485838606",
      "assets": [
        {
          "assetIndex": 4294967295,
          "symbol": "USDC",
          "decimals": 6,
          "metadata": {
            "logoUri": "https://phoenixcdn.trade/logos/USDC/logo.svg",
            "displayColor": "#0B53BF"
          }
        },
        {
          "assetIndex": 4294901760,
          "symbol": "SOL",
          "decimals": 9,
          "spot": {
            "isActive": true,
            "perpAssetIndex": 0,
            "perpMarketSymbol": "SOL",
            "maxPerTraderBalance": "1000000000000",
            "maxGlobalBalance": "50000000000000",
            "currGlobalBalance": "8101686816995",
            "minMarginDiscountBps": 2000,
            "maxMarginDiscountBps": 2000,
            "maxLiquidationDiscountBps": 150,
            "minLiquidationSlippageBps": 20,
            "maxLiquidationSize": "1000000000000"
          }
        }
      ]
    }"##;
    let collateral: CollateralAssetsResponse = serde_json::from_str(collateral_json).unwrap();
    assert_eq!(collateral.slot(), Some(StringSlotU64::new(485_838_606)));
    assert_eq!(collateral.assets().len(), 2);
    assert!(collateral.assets()[0].asset_index().is_usdc());
    assert!(collateral.assets()[1].asset_index().is_native_sol());
    assert_eq!(collateral.assets()[1].symbol(), "SOL");

    // Live-verified GET /v1/view/exchange/markets (crypto + equity + commodity + pre-IPO null assetClass)
    let markets_json = r#"[
      {
        "symbol": "SOL",
        "assetId": 0,
        "marketStatus": "active",
        "metadata": {"assetClass": "crypto", "tokensXyzAssetId": null},
        "marketPubkey": "EtrnLzgbS7nMMy5fbD42kXiUzGg8XQzJ972Xtk1cjWih",
        "splinePubkey": "RiSeVw3ZjNfsaXPRb4mgaqYaEEt41pNNJoDvVh7pgQj",
        "tickSize": 100,
        "baseLotsDecimals": 2,
        "takerFee": 0.00035,
        "makerFee": 0.00005,
        "leverageTiers": [{"maxLeverage": 25.0, "maxSizeBaseLots": 52119528, "limitOrderRiskFactor": 100.0, "limitOrderRiskFactorBps": 10000}],
        "riskFactors": {"maintenance": 50.0, "maintenanceBps": 5000, "backstop": 20.0, "backstopBps": 2000, "highRisk": 10.0, "highRiskBps": 1000, "upnl": 100.0, "upnlBps": 10000, "upnlForWithdrawals": 70.0, "upnlForWithdrawalsBps": 7000, "cancelOrder": 75.0, "cancelOrderBps": 7500},
        "fundingIntervalSeconds": 3600,
        "fundingPeriodSeconds": 28800,
        "maxFundingRatePerInterval": 1305.0,
        "openInterestCapBaseLots": "52119528",
        "maxLiquidationSizeBaseLots": "500000",
        "isolatedOnly": false
      },
      {
        "symbol": "NVDA",
        "assetId": 58,
        "marketStatus": "active",
        "commodityMetadata": {
          "isCommodity": true,
          "isReopen": false,
          "isAfterHours": true,
          "status": "afterHours",
          "afterHoursRadius": {"value": "500", "decimals": 4, "ui": 0.05},
          "lastKnownIndexPrice": {"value": "13951", "decimals": 2, "ui": 139.51},
          "markPriceBand": {"min": {"value": "13253", "decimals": 2, "ui": 132.53}, "max": {"value": "14648", "decimals": 2, "ui": 146.48}}
        },
        "metadata": {
          "assetClass": "equities",
          "name": "NVIDIA",
          "tokensXyzAssetId": null,
          "earningsDatesV2": [{"date": "2026-11-18", "time": "amc"}],
          "calendar": {"id": "us_equities_extended", "description": "US Equities Extended", "calendarUri": "https://cdn.phoenix.trade/cal.json", "contentSha256": "abc123"}
        },
        "marketPubkey": "phDEVv4w6BcfkLrLNeXr8HhhgQxnxziVGXpGPcaadMf",
        "splinePubkey": "RiSeVw3ZjNfsaXPRb4mgaqYaEEt41pNNJoDvVh7pgQj",
        "tickSize": 100,
        "baseLotsDecimals": 3,
        "takerFee": 0.0005,
        "makerFee": 0.0001,
        "leverageTiers": [],
        "riskFactors": {"maintenance": 50.0, "backstop": 20.0, "highRisk": 10.0, "upnl": 100.0, "upnlForWithdrawals": 70.0, "cancelOrder": 75.0},
        "fundingIntervalSeconds": 3600,
        "fundingPeriodSeconds": 28800,
        "maxFundingRatePerInterval": 1305.0,
        "openInterestCapBaseLots": "100000",
        "maxLiquidationSizeBaseLots": "10000",
        "isolatedOnly": false
      },
      {
        "symbol": "SPCX",
        "assetId": 116,
        "marketStatus": "active",
        "metadata": {"assetClass": "other"},
        "marketPubkey": "FLickryJ5sBSyBRj7sSzMnsP93jvPxEqNKjvG49q9CEU",
        "splinePubkey": "RiSeVw3ZjNfsaXPRb4mgaqYaEEt41pNNJoDvVh7pgQj",
        "tickSize": 100,
        "baseLotsDecimals": 2,
        "takerFee": 0.0005,
        "makerFee": 0.0001,
        "leverageTiers": [],
        "riskFactors": {"maintenance": 50.0, "backstop": 20.0, "highRisk": 10.0, "upnl": 100.0, "upnlForWithdrawals": 70.0, "cancelOrder": 75.0},
        "fundingIntervalSeconds": 3600,
        "fundingPeriodSeconds": 28800,
        "maxFundingRatePerInterval": 1305.0,
        "openInterestCapBaseLots": "100000",
        "maxLiquidationSizeBaseLots": "10000",
        "isolatedOnly": true
      }
    ]"#;
    let markets: ThinVec<MarketInfo> = serde_json::from_str(markets_json).unwrap();
    assert_eq!(markets.len(), 3);
    assert_eq!(markets[0].market_status(), &MarketStatus::Active);
    assert_eq!(
      markets[0].metadata().unwrap().asset_class(),
      Some(&AssetClass::Crypto)
    );
    assert_eq!(
      markets[1].commodity_metadata().unwrap().status(),
      CommodityMarketState::AfterHours
    );
    assert_eq!(markets[1].metadata().unwrap().earnings_dates_v2().len(), 1);
    assert_eq!(
      markets[2].metadata().unwrap().asset_class(),
      Some(&AssetClass::Misc)
    );

    // Live-verified GET /v1/view/exchange
    let exchange_view: ExchangeView = serde_json::from_str(&format!(
      r#"{{"keys":{keys_json},"markets":{markets_json}}}"#
    ))
    .unwrap();
    assert_eq!(exchange_view.markets().len(), 3);

    // Live-verified GET /v1/view/orderbook/SOL (integer slot + float [price, size] tuples)
    let book_json = r#"{
      "slot": 480290759,
      "symbol": "SOL",
      "bids": [[179.67000000000002, 12.5], [179.66, 25.0]],
      "asks": [[179.68, 8.25], [179.69, 40.0]],
      "mid": 179.675
    }"#;
    let book: OrderbookSnapshot = serde_json::from_str(book_json).unwrap();
    assert_eq!(book.slot(), SlotU64::new(480_290_759));
    assert_eq!(book.symbol(), "SOL");
    assert_eq!(
      book.best_bid().unwrap(),
      &OrderbookLevel::new(
        Decimal::from_str("179.67000000000002").unwrap(),
        Decimal::from_str("12.5").unwrap(),
      )
    );
    assert_eq!(book.best_ask().unwrap().price().to_string(), "179.68");
    let book_from_val: OrderbookSnapshot =
      serde_json::from_value(serde_json::from_str(book_json).unwrap()).unwrap();
    assert_eq!(book_from_val, book);

    // Live-verified GET /v1/markets/stats/latest (snake_case + quoted timestamp_ms)
    let stats_json = r#"{
      "symbol": "SOL",
      "timestamp_ms": "1798210661000",
      "mark_price": 61.06,
      "oracle_price": 61.06,
      "prev_day_mark_price": 61.16,
      "open_interest": 228655.22,
      "day_volume_usd": 3312573.9,
      "day_volume_base": 54049.3,
      "current_funding_rate": 0.0013101867016,
      "eight_hour_funding_rate": 0.0104814936128,
      "annualized_funding_rate": 11.4772355061,
      "circulating_supply": 587296838.8226068,
      "market_cap": 35860344978.50837
    }"#;
    let stats: MarketStatsLatest = serde_json::from_str(stats_json).unwrap();
    assert_eq!(stats.symbol(), "SOL");
    assert_eq!(
      stats.timestamp_ms(),
      StringTimestampMs::new(1_798_210_661_000)
    );
    assert_eq!(stats.mark_price().to_string(), "61.06");

    // Calendar, Transition, Candle, Fill, Funding, MarkPrice, ExchangeSnapshot
    let cal: MarketCalendar = serde_json::from_str(
      r#"{"market":"AAPL","marketCalendarId":"us_equities_extended","kind":"equities","loadedAt":"2026-12-25T14:57:37Z","rawJson":"{}","calendar":{"weeklySchedule":{"Mon":{"sessions":[{"start":"09:30:00","end":"16:00:00","mode":"CASH_SESSION"}]}},"dateOverrides":{}}}"#,
    )
    .unwrap();
    assert_eq!(cal.market(), Some("AAPL"));
    assert_eq!(
      cal
        .calendar()
        .unwrap()
        .weekly_schedule()
        .get(&Utf8Bytes::from_static("Mon"))
        .unwrap()
        .sessions()
        .len(),
      1
    );

    let trans: MarketCalendarTransition = serde_json::from_str(
      r#"{"market":"cme_commodities","loadedAt":"2026-12-25T14:56:37Z","utcNextTransition":"2026-12-27T23:00:00Z","nextMarketState":"open","currentState":"afterHours"}"#,
    )
    .unwrap();
    assert_eq!(trans.current_state(), &CalendarSessionKind::AfterHours);
    assert_eq!(trans.next_market_state(), Some(&CalendarSessionKind::Open));

    let candle: Candle = serde_json::from_str(
      r#"{"time":1798189200000,"open":62.07,"high":62.4,"low":61.84,"close":62.09,"markOpen":62.07,"markHigh":62.37,"markLow":61.81,"markClose":62.07,"volume":870.38,"volumeQuote":54085.2227,"tradeCount":237,"isFinal":true}"#,
    )
    .unwrap();
    assert_eq!(candle.time(), 1_798_189_200_000);
    assert_eq!(candle.is_final(), Some(true));

    let fill: TradeFill = serde_json::from_str(
      r#"{"marketSymbol":"SOL","baseQty":"-0.04","quoteQty":"2.4472","price":"61.18","timestamp":"2026-12-25T14:57:07Z","transactionSignature":"2ji4pnqWmGMho6BxCpDurZuFqPkFYWcvgmbFaQksCHEC4Nx3tBk5UJBAFArYnW7E3ADaR7UKUZNXzRoXADjcEyrW","instructionType":"PlaceMarketOrder"}"#,
    )
    .unwrap();
    assert_eq!(fill.market_symbol(), "SOL");
    assert_eq!(fill.price().to_string(), "61.18");

    let funding: FundingOverview = serde_json::from_str(
      r#"{"marketId":1,"symbol":"SOL","points":[{"timestamp":1797606000,"fundingAmountPerUnit":"0.0007","markPrice":"55.58","fundingRate":"0.1259"}]}"#,
    )
    .unwrap();
    assert_eq!(funding.symbol(), "SOL");
    assert_eq!(funding.points().len(), 1);

    let funding_pt: FundingRatePoint =
      serde_json::from_str(r#"{"timestamp":1798192800,"fundingRatePercentage":"0.001289"}"#)
        .unwrap();
    assert_eq!(funding_pt.timestamp(), TimestampSec::new(1_798_192_800));

    let mark: MarkPriceSnapshot = serde_json::from_str(
      r#"{"slot":485838651,"slotIndex":174,"symbol":"SOL","markPrice":{"price":61.08,"slot":485838651}}"#,
    )
    .unwrap();
    assert_eq!(mark.mark_price().unwrap().price().to_string(), "61.08");

    let snap: ExchangeSnapshot = serde_json::from_str(&format!(
      r#"{{"version":1,"slot":485840060,"slotIndex":198,"exchange":{{"programId":"EtrnLzgbS7nMMy5fbD42kXiUzGg8XQzJ972Xtk1cjWih","globalConfig":"2zskx2iyCvb6Stg7RBZkt1f6MrF4dpYtMG3yMvKwqtUZ","currentAuthorities":{auth_set},"canonicalMint":"PhUsd11YkbjSaWjFncfAAmatntsjx3MgDR9B6g1ks3A","usdcMint":"EPjFWdd5AufqSSqeM2qN1xzybapC8G4wEGGkZwyTDt1v","globalVault":"PhUsd11YkbjSaWjFncfAAmatntsjx3MgDR9B6g1ks3A","perpAssetMap":"EtrnLzgbS7nMMy5fbD42kXiUzGg8XQzJ972Xtk1cjWih","globalTraderIndex":[],"activeTraderBuffer":[],"withdrawQueue":"EMBERpYNE6ehWmXymZZS2skiFmCa9V5dp14e1iduM5qy","pendingWithdrawThrottleReplenishment":"0","exchangeStatusBits":131,"exchangeStatusFeatures":["initialized","active","gated"],"runningState":"active","active":true,"gated":true,"withdrawalsAvailable":true}},"markets":[],"spotCollaterals":[]}}"#
    ))
    .unwrap();
    assert_eq!(snap.slot(), SlotU64::new(485_840_060));
  }

  #[test]
  fn rest_trader_ix_auth_and_companion_round_trips() {
    let caps_view = r#"{"placeLimitOrder":{"immediate":false,"viaColdActivation":true},"placeMarketOrder":{"immediate":true},"riskIncreasingTrade":{"immediate":true},"riskReducingTrade":{"immediate":true},"depositCollateral":{"immediate":true},"withdrawCollateral":{"immediate":true}}"#;
    let trader_json = format!(
      r#"{{
      "version": 1,
      "capabilities": {{"flags": 62, "state": "cold", "capabilities": {caps_view}}},
      "makerFeeOverrideMultiplier": 1.0,
      "takerFeeOverrideMultiplier": 0.0,
      "subaccounts": [{{
        "subaccountIndex": 0,
        "sequence": 0,
        "collateral": "75374367",
        "spotCollaterals": [{{"assetIndex": 4294901760, "symbol": "SOL", "balance": "0", "decimals": 9, "maxBalance": "1000000000000"}}],
        "lockedDeposit": {{"lockedQuoteLots": "0", "consumedQuoteLots": "0"}},
        "escrowRequests": [{{
          "sequenceNumber": "2",
          "senderAuthority": "GdxfTLSsdSY37G6fZoYtdGDSfgFnbT2EmRpuePZxWShS",
          "senderPdaIndex": 0,
          "senderSubaccountIndex": 0,
          "expirationOffset": null,
          "initialSlot": "466203942",
          "expirationSlot": null,
          "actions": [{{"kind": "cash", "amount": "241"}}, {{"kind": "lockedDeposit", "amount": "10"}}, {{"kind": "noop"}}]
        }}],
        "cooldownStatus": {{"lastDepositSlot": 485786828, "cooldownPeriodInSlots": 0}}
      }}]
    }}"#
    );
    let state: TraderState = serde_json::from_str(&trader_json).unwrap();
    assert_eq!(state.subaccounts().len(), 1);
    assert_eq!(state.subaccounts()[0].escrow_requests().len(), 1);
    assert_eq!(
      state.subaccounts()[0].escrow_requests()[0].actions().len(),
      3
    );
    let rt_action =
      serde_json::to_string(&state.subaccounts()[0].escrow_requests()[0].actions()[0]).unwrap();
    assert_eq!(
      serde_json::from_str::<TraderStateEscrowAction>(&rt_action).unwrap(),
      state.subaccounts()[0].escrow_requests()[0].actions()[0]
    );

    let caps: TraderCapabilities = serde_json::from_str(
      r#"{"capabilities":[{"key":"placeLimitOrder","displayName":"Place Limit Orders","description":"Allows resting liquidity on the book."}]}"#,
    )
    .unwrap();
    assert_eq!(caps.capabilities().len(), 1);

    let hist: OrderHistoryV2 = serde_json::from_str(
      r#"{"data":[{"sortKey":"ohp1:1:2:3:4:5:0","userId":11,"traderId":221567,"traderPdaIndex":0,"traderSubaccountIndex":7,"slot":485839181,"slotIndex":164,"instructionIndex":1,"eventIndex":3,"marketSymbol":"PEARL","instructionType":"PlaceMarketOrder","orderType":"market","createdAt":"2026-12-25T14:59:37Z","price":"1.4231","intended":{"orderKind":"ImmediateOrCancel","side":"sell","priceInTicks":14188,"priceUsd":"1.4188","hasPriceLimit":true,"baseLots":20,"baseQty":"2","clientOrderId":"cf45fc3e75189473ec58ec690a4b0df9","orderFlags":0,"isReduceOnly":false,"isStopLoss":false,"isStopLossDirection":false,"isConditionalOrder":false,"isPostOnly":false,"isTakeOnly":false,"cancelExisting":false},"isReduceOnly":false,"isStopLoss":false,"status":"filled"}],"nextCursor":"cursor-2","hasMore":true}"#,
    )
    .unwrap();
    assert_eq!(hist.data().len(), 1);
    assert_eq!(
      hist.data()[0].intended().client_order_id(),
      Some("cf45fc3e75189473ec58ec690a4b0df9")
    );

    let coll_entry: CollateralHistoryEntry = serde_json::from_str(
      r#"{"slot":485839298,"slotIndex":263,"eventIndex":191,"traderPdaIndex":0,"traderSubaccountIndex":0,"assetIndex":4294967295,"symbol":"USDC","category":"transfer","amount":61683,"valueUsd":null,"balanceAfter":75393424,"excess":0,"signature":"2pyN5ALGLwgC6gpW9fiLMF7LvvsHY7rbbDZ62HH49DY6fNcbpcdcuJDfcBzkmq8KdgDvPBW1yfQoQG2qg5u257GM","timestamp":"2026-12-25T15:00:02Z"}"#,
    )
    .unwrap();
    assert!(coll_entry.asset_index().is_usdc());

    let totals: CollateralTotals = serde_json::from_str(
      r#"{"totalDeposited":13228.681348,"totalWithdrawn":0.0,"assets":[{"assetIndex":4294967295,"symbol":"USDC","decimals":6,"deposited":{"amount":13228681348,"value":13228.681348},"withdrawn":{"amount":0,"value":0.0},"unpricedEvents":0}]}"#,
    )
    .unwrap();
    assert_eq!(totals.assets().len(), 1);

    let liq: LiquidationRecord = serde_json::from_str(
      r#"{"kind":"market_order","type":"market","ixName":"LiquidateViaMarketOrder","role":"liquidatee","slot":484754212,"slotIndex":196,"eventIndex":8,"timestamp":1797975981,"symbol":"ANSEM","market":"ANSEM","subaccountIndex":19,"side":"LONG","size":"2","price":"0.02007","positionClosed":true,"baseLotsFilled":"2","quoteLotsFilled":"40580"}"#,
    )
    .unwrap();
    assert_eq!(liq.kind(), LiquidationKind::MarketOrder);
    assert_eq!(liq.event_type(), LiquidationType::Market);
    assert_eq!(liq.role(), LiquidationRole::Liquidatee);

    let pnl: PnlSummary = serde_json::from_str(
      r#"{"timestamp":1797606000,"startTime":1797602400,"endTime":1797605999,"cumulativePnl":-11500.397467,"unrealizedPnl":-0.49234,"cumulativeFundingPayment":-32.888645,"cumulativeTakerFee":2226.646883,"cumulativeMakerFee":0.668756}"#,
    )
    .unwrap();
    assert_eq!(pnl.cumulative_pnl().to_string(), "-11500.397467");

    let ack =
      NotificationsAckRequest::new().with_up_to_timestamp(TimestampMs::new(1_797_011_100_000));
    let ack_json = serde_json::to_string(&ack).unwrap();
    assert_eq!(
      serde_json::from_str::<NotificationsAckRequest>(&ack_json).unwrap(),
      ack
    );

    // /v1/ix/* request/response round-trips
    let limit_req = PlaceIsolatedLimitOrderRequest::new(
      ProgramIds::PROD_LOG_AUTHORITY,
      MarketSymbol::from_static("SOL"),
      Side::Bid,
      Decimal::from_str("175.5").unwrap(),
      Decimal::from(10_u32),
      Decimal::from(350_u32),
    )
    .with_builder(ProgramIds::FLIGHT)
    .with_builder_fee_bps(Bps::new(5));
    let cond_req = PlaceIsolatedLimitOrderWithConditionalsRequest::new(limit_req)
      .with_take_profit(AttachedConditionalSpec::new(
        ConditionalOrderKind::TakeProfit,
        Decimal::from(200_u32),
      ))
      .with_stop_loss(AttachedConditionalSpec::new(
        ConditionalOrderKind::StopLoss,
        Decimal::from(165_u32),
      ));
    let cond_json = serde_json::to_string(&cond_req).unwrap();
    assert_eq!(
      serde_json::from_str::<PlaceIsolatedLimitOrderWithConditionalsRequest>(&cond_json).unwrap(),
      cond_req
    );

    let mkt_req = PlaceIsolatedMarketOrderRequest::new(
      ProgramIds::PROD_LOG_AUTHORITY,
      MarketSymbol::from_static("SOL"),
      Side::Ask,
      Decimal::from(5_u32),
      Decimal::from(200_u32),
    )
    .with_max_slippage_bps(Bps::new(50));
    assert_eq!(
      serde_json::from_str::<PlaceIsolatedMarketOrderRequest>(
        &serde_json::to_string(&mkt_req).unwrap()
      )
      .unwrap(),
      mkt_req
    );

    let sl_req = PlaceStopLossOrderRequest::new(
      ProgramIds::PROD_LOG_AUTHORITY,
      MarketSymbol::from_static("SOL"),
      Side::Ask,
      Decimal::from(160_u32),
    );
    assert_eq!(
      serde_json::from_str::<PlaceStopLossOrderRequest>(&serde_json::to_string(&sl_req).unwrap())
        .unwrap(),
      sl_req
    );

    let cancel_cond = CancelConditionalOrderRequest::new(
      ProgramIds::PROD_LOG_AUTHORITY,
      MarketSymbol::from_static("SOL"),
      OrderSequenceNumber::new(99),
    );
    assert_eq!(
      serde_json::from_str::<CancelConditionalOrderRequest>(
        &serde_json::to_string(&cancel_cond).unwrap()
      )
      .unwrap(),
      cancel_cond
    );

    let swap_req = CollateralSwapRequest::new(
      ProgramIds::PROD_LOG_AUTHORITY,
      AssetSymbol::from_static("SOL"),
      AssetSymbol::from_static("USDC"),
      Decimal::from(2_u32),
    )
    .with_slippage_bps(Bps::new(25));
    assert_eq!(
      serde_json::from_str::<CollateralSwapRequest>(&serde_json::to_string(&swap_req).unwrap())
        .unwrap(),
      swap_req
    );

    let reg_req =
      BuildRegisterIxsRequest::new(ProgramIds::PROD_LOG_AUTHORITY).with_builder(ProgramIds::FLIGHT);
    assert_eq!(
      serde_json::from_str::<BuildRegisterIxsRequest>(&serde_json::to_string(&reg_req).unwrap())
        .unwrap(),
      reg_req
    );

    let tx_resp: BuildTxResponse = serde_json::from_str(
      r#"{"transaction":"AQABAg==","recentBlockhash":"11111111111111111111111111111111","lastValidBlockHeight":300000000}"#,
    )
    .unwrap();
    assert_eq!(tx_resp.transaction(), Some("AQABAg=="));

    let invite: InviteCheckResponse = serde_json::from_str(
      r#"{"whitelisted":true,"whitelisted_at":"2025-11-19T23:07:29Z","invite_code_used":"PHOENIX-0003"}"#,
    )
    .unwrap();
    assert!(invite.whitelisted());

    let ref_perm: ReferralActivationPermission = serde_json::from_str(
      r#"{"trader_onboarder":"GdxfTLSsdSY37G6fZoYtdGDSfgFnbT2EmRpuePZxWShS","risk_authority":"2zskx2iyCvb6Stg7RBZkt1f6MrF4dpYtMG3yMvKwqtUZ","permission_account":"EMBERpYNE6ehWmXymZZS2skiFmCa9V5dp14e1iduM5qy"}"#,
    )
    .unwrap();
    assert_eq!(ref_perm.trader_onboarder(), ProgramIds::PROD_LOG_AUTHORITY);

    // /v1/auth/* round-trips + AuthSession Debug redaction
    let nonce: AuthNonce = serde_json::from_str(
      r#"{"nonce_id":"n-1","message":"Sign in to Phoenix","expires_at":"2026-12-25T15:04:46Z"}"#,
    )
    .unwrap();
    assert_eq!(nonce.message(), "Sign in to Phoenix");

    let login = WalletLoginRequest::new(
      ProgramIds::PROD_LOG_AUTHORITY,
      Signature::new_from_array([7; 64]),
      nonce.nonce_id().clone(),
    );
    assert_eq!(
      serde_json::from_str::<WalletLoginRequest>(&serde_json::to_string(&login).unwrap()).unwrap(),
      login
    );

    let session: AuthSession = serde_json::from_str(
      r#"{"token_type":"Bearer","access_token":"secret-access","expires_in":900,"refresh_token":"secret-refresh","refresh_expires_in":604800}"#,
    )
    .unwrap();
    assert_eq!(session.expires_in(), 900);
    let session_dbg = format!("{session:?}");
    assert!(!session_dbg.contains("secret-access"));
    assert!(!session_dbg.contains("secret-refresh"));

    let jwks: JwksResponse = serde_json::from_str(
      r#"{"keys":[{"kty":"OKP","kid":"k1","use":"sig","alg":"EdDSA","crv":"Ed25519","x":"AAAA"}]}"#,
    )
    .unwrap();
    assert_eq!(jwks.keys().len(), 1);
    assert_eq!(jwks.keys()[0].key_use(), Some("sig"));

    // Companion models (Flight, Ember, Hawkeye, Flicker)
    let fcfg =
      FlightBuilderConfig::new(ProgramIds::FLIGHT, Bps::new(5)).with_use_fee_override(true);
    assert_eq!(
      serde_json::from_str::<FlightBuilderConfig>(&serde_json::to_string(&fcfg).unwrap()).unwrap(),
      fcfg
    );
    let fstate: FlightBuilderStateSummary = serde_json::from_str(
      r#"{"builderAuthority":"F1ightu9cujFYo34k9CabifLrJT8qzfDVM2Q7BqhJn2W","builderStatePda":"2zskx2iyCvb6Stg7RBZkt1f6MrF4dpYtMG3yMvKwqtUZ","feeRecipientTrader":"GdxfTLSsdSY37G6fZoYtdGDSfgFnbT2EmRpuePZxWShS","feeSchedule":{"takerFeeBps":5,"makerFeeBps":2,"maxFeeBps":50}}"#,
    )
    .unwrap();
    assert_eq!(fstate.fee_schedule().taker_fee_bps(), Bps::new(5));
    let fescrow: FlightEscrowSummary = serde_json::from_str(
      r#"{"escrowPubkey":"F1ightu9cujFYo34k9CabifLrJT8qzfDVM2Q7BqhJn2W","builderAuthority":"GdxfTLSsdSY37G6fZoYtdGDSfgFnbT2EmRpuePZxWShS","claimableAmount":125.5}"#,
    )
    .unwrap();
    assert_eq!(fescrow.claimable_amount().to_string(), "125.5");

    let ember_sum: EmberVaultSummary = serde_json::from_str(
      r#"{"statePda":"EMBERpYNE6ehWmXymZZS2skiFmCa9V5dp14e1iduM5qy","vaultPda":"2zskx2iyCvb6Stg7RBZkt1f6MrF4dpYtMG3yMvKwqtUZ","tvl":5000000,"sharePrice":1.052,"depositsOpen":true}"#,
    )
    .unwrap();
    assert!(ember_sum.deposits_open());
    let ember_pos: EmberVaultPosition = serde_json::from_str(
      r#"{"depositor":"GdxfTLSsdSY37G6fZoYtdGDSfgFnbT2EmRpuePZxWShS","vaultStatePda":"EMBERpYNE6ehWmXymZZS2skiFmCa9V5dp14e1iduM5qy","shares":1000,"equity":1052}"#,
    )
    .unwrap();
    assert_eq!(ember_pos.equity(), Decimal::from(1052_u32));
    let ember_dep = EmberVaultDepositRequest::new(
      ProgramIds::PROD_LOG_AUTHORITY,
      ProgramIds::EMBER,
      Decimal::from(1000_u32),
    );
    let ember_wd = EmberVaultWithdrawRequest::new(
      ProgramIds::PROD_LOG_AUTHORITY,
      ProgramIds::EMBER,
      Decimal::from(500_u32),
    );
    assert_eq!(ember_dep.amount(), Decimal::from(1000_u32));
    assert_eq!(ember_wd.shares(), Decimal::from(500_u32));

    let margin = HawkeyeMarginView::new(
      Decimal::from(1000_u32),
      Decimal::from(200_u32),
      Decimal::from(100_u32),
      Decimal::from(800_u32),
      SlotU64::new(480_290_759),
    );
    let liq_v = HawkeyeLiquidationView::new(
      MarketSymbol::from_static("SOL"),
      Some(Decimal::from(120_u32)),
      SlotU64::new(480_290_759),
    );
    let bbo = HawkeyeBboView::new(
      MarketSymbol::from_static("SOL"),
      Some(Decimal::from_str("179.67").unwrap()),
      Some(Decimal::from_str("179.68").unwrap()),
      SlotU64::new(480_290_759),
    );
    let quote = HawkeyeOrderQuote::new(
      MarketSymbol::from_static("SOL"),
      Side::Bid,
      Decimal::from(10_u32),
      Decimal::from(10_u32),
      Decimal::from_str("179.68").unwrap(),
      Decimal::from_str("0.90").unwrap(),
      SlotU64::new(480_290_759),
    );
    assert_eq!(margin.free_collateral(), Decimal::from(800_u32));
    assert_eq!(liq_v.liquidation_price(), Some(Decimal::from(120_u32)));
    assert!(bbo.best_bid().is_some());
    assert_eq!(quote.filled_size(), Decimal::from(10_u32));

    let twap_cfg = FlickerTwapConfig::new(
      MarketSymbol::from_static("SOL"),
      Side::Bid,
      Decimal::from(100_u32),
      3600,
      60,
    );
    assert_eq!(
      serde_json::from_str::<FlickerTwapConfig>(&serde_json::to_string(&twap_cfg).unwrap())
        .unwrap(),
      twap_cfg
    );
    let twap_status: FlickerTwapStatus = serde_json::from_str(
      r#"{"twapAccount":"FLickryJ5sBSyBRj7sSzMnsP93jvPxEqNKjvG49q9CEU","slicesExecuted":15,"slicesTotal":60,"filledSize":25.0}"#,
    )
    .unwrap();
    assert_eq!(twap_status.slices_executed(), 15);
  }

  #[test]
  fn websocket_client_server_out_of_order_and_from_value() {
    // Client subscribe/unsubscribe in-order, out-of-order, and from_value
    let sub_req = WsClientMessage::subscribe(WsSubscription::L2Book(
      WsL2BookSubscription::new(MarketSymbol::from_static("SOL")).with_bypass_execution_band(true),
    ));
    let sub_json = serde_json::to_string(&sub_req).unwrap();
    assert_eq!(
      serde_json::from_str::<WsClientMessage>(&sub_json).unwrap(),
      sub_req
    );
    // Out-of-order: subscription before type, and coin/bypassExecutionBand before channel!
    let ooo_req = r#"{"subscription":{"bypassExecutionBand":true,"coin":"SOL","channel":"l2Book"},"type":"subscribe"}"#;
    assert_eq!(
      serde_json::from_str::<WsClientMessage>(ooo_req).unwrap(),
      sub_req
    );
    let val_req: WsClientMessage =
      serde_json::from_value(serde_json::from_str(ooo_req).unwrap()).unwrap();
    assert_eq!(val_req, sub_req);

    // Parameterless channels: allMids & spotCollateralStats
    let all_mids_sub: WsSubscription = serde_json::from_str(r#"{"channel":"allMids"}"#).unwrap();
    assert_eq!(all_mids_sub, WsSubscription::AllMids);
    let all_mids_extra =
      serde_json::from_str::<WsSubscription>(r#"{"extra":1,"channel":"allMids"}"#);
    #[cfg(feature = "strict-serde")]
    assert!(all_mids_extra.is_err());
    #[cfg(not(feature = "strict-serde"))]
    assert_eq!(all_mids_extra.unwrap(), WsSubscription::AllMids);

    // Candles, exchange, traderState subscriptions round-trip
    let subs = [
      WsSubscription::Exchange(WsExchangeSubscription::new().with_encoding(WsEncoding::Json)),
      WsSubscription::SpotCollateralStats,
      WsSubscription::Candles(WsCandlesSubscription::new(
        MarketSymbol::from_static("SOL"),
        CandleTimeframe::M5,
      )),
      WsSubscription::TraderState(WsTraderSubscription::new(
        ProgramIds::PROD_LOG_AUTHORITY,
        TraderPdaIndex::new(0),
      )),
    ];
    for sub in subs {
      let json = serde_json::to_string(&sub).unwrap();
      assert_eq!(serde_json::from_str::<WsSubscription>(&json).unwrap(), sub);
    }

    // Live-verified subscriptionStatus control frame (in-order, out-of-order, from_value)
    let sub_status_live = r#"{"channel":"subscriptionStatus","status":"subscribed","subscription":{"channel":"l2Book","coin":"SOL"},"clientId":"8564ecb1-1234-4321-abcd-000000000001"}"#;
    let parsed_status: WsServerMessage = serde_json::from_str(sub_status_live).unwrap();
    assert_eq!(parsed_status.channel(), WsChannel::SubscriptionStatus);
    assert_eq!(
      serde_json::from_value::<WsServerMessage>(serde_json::from_str(sub_status_live).unwrap())
        .unwrap(),
      parsed_status
    );
    let sub_status_ooo = r#"{"clientId":"8564ecb1-1234-4321-abcd-000000000001","subscription":{"coin":"SOL","channel":"l2Book"},"status":"subscribed","channel":"subscriptionStatus"}"#;
    assert_eq!(
      serde_json::from_str::<WsServerMessage>(sub_status_ooo).unwrap(),
      parsed_status
    );
    assert_eq!(
      serde_json::from_str::<WsServerMessage>(&serde_json::to_string(&parsed_status).unwrap())
        .unwrap(),
      parsed_status
    );

    // Live-verified error control frame
    let err_frame = r#"{"channel":"error","error":"unknown coin","code":400,"subscription":{"channel":"l2Book","coin":"BAD"}}"#;
    let parsed_err: WsServerMessage = serde_json::from_str(err_frame).unwrap();
    assert!(parsed_err.is_error());
    assert_eq!(
      serde_json::from_str::<WsServerMessage>(&serde_json::to_string(&parsed_err).unwrap())
        .unwrap(),
      parsed_err
    );

    // Live-verified l2Book frame (Unix seconds timestamp, integer slot/slotIndex, float tuples, out-of-order!)
    let l2_ooo = r#"{"asks":[[179.68,8.0]],"bids":[[179.67000000000002,12.5]],"slotIndex":2,"slot":480290759,"timestamp":1797011100,"coin":"SOL","channel":"l2Book"}"#;
    let l2_msg: WsServerMessage = serde_json::from_str(l2_ooo).unwrap();
    assert!(l2_msg.is_l2_book());
    let l2_rt = serde_json::to_string(&l2_msg).unwrap();
    assert_eq!(
      serde_json::from_str::<WsServerMessage>(&l2_rt).unwrap(),
      l2_msg
    );
    assert_eq!(
      serde_json::from_value::<WsServerMessage>(serde_json::from_str(l2_ooo).unwrap()).unwrap(),
      l2_msg
    );

    // Live-verified allMids frame with binary-float tails
    let mids_json = r#"{"mids":{"SOL":179.67000000000002,"HYPE":82.00999999999999},"channel":"allMids","slot":480290760}"#;
    let mids_msg: WsServerMessage = serde_json::from_str(mids_json).unwrap();
    assert_eq!(
      serde_json::from_value::<WsServerMessage>(serde_json::from_str(mids_json).unwrap()).unwrap(),
      mids_msg
    );
    let mids = mids_msg.unwrap_all_mids();
    assert_eq!(
      mids
        .mids()
        .get(&MarketSymbol::from_static("HYPE"))
        .unwrap()
        .to_string(),
      "82.00999999999999"
    );

    // Exchange channel: encodedSnapshot (base64+zstd) & delta with completely reversed keys!
    let ex_encoded_ooo = r#"{"slot":480290759,"sequenceNumber":"100","payload":"KLUv/Q==","encoding":"base64+zstd","messageType":"encodedSnapshot","channel":"exchange"}"#;
    let ex_encoded: WsServerMessage = serde_json::from_str(ex_encoded_ooo).unwrap();
    assert_eq!(
      serde_json::from_value::<WsServerMessage>(serde_json::from_str(ex_encoded_ooo).unwrap())
        .unwrap(),
      ex_encoded
    );
    let ex_encoded_rt = serde_json::to_string(&ex_encoded).unwrap();
    assert_eq!(
      serde_json::from_str::<WsServerMessage>(&ex_encoded_rt).unwrap(),
      ex_encoded
    );
    let inner_ex: Box<WsExchangeMessage> = ex_encoded.unwrap_exchange();
    assert!(inner_ex.is_encoded_snapshot());
    assert_eq!(inner_ex.sequence_number().get(), 100);
    assert_eq!(inner_ex.slot(), SlotU64::new(480_290_759));

    let ex_delta = r#"{"channel":"exchange","messageType":"delta","version":1,"sequenceNumber":"101","slot":480290760,"slotIndex":3,"ops":[{"kind":"marketDeleted","symbol":"OLD","assetId":99}]}"#;
    let parsed_delta: WsServerMessage = serde_json::from_str(ex_delta).unwrap();
    assert_eq!(
      serde_json::from_str::<WsServerMessage>(&serde_json::to_string(&parsed_delta).unwrap())
        .unwrap(),
      parsed_delta
    );

    // Unknown channel behavior (both fast-path and out-of-order-path!)
    let unknown_fast =
      serde_json::from_str::<WsServerMessage>(r#"{"channel":"futureFeed","foo":1}"#);
    let unknown_ooo =
      serde_json::from_str::<WsServerMessage>(r#"{"foo":1,"channel":"futureFeed"}"#);
    #[cfg(feature = "strict-serde")]
    {
      assert!(unknown_fast.is_err());
      assert!(unknown_ooo.is_err());
    }
    #[cfg(not(feature = "strict-serde"))]
    {
      assert_eq!(
        unknown_fast.unwrap(),
        WsServerMessage::Other(Utf8Bytes::from_static("futureFeed"))
      );
      assert_eq!(
        unknown_ooo.unwrap(),
        WsServerMessage::Other(Utf8Bytes::from_static("futureFeed"))
      );
    }
  }

  #[test]
  fn solana_json_rpc_and_generic_non_default_bound() {
    #[derive(Debug, PartialEq, Eq, Deserialize)]
    struct NonDefaultPayload {
      key: Pubkey,
    }

    // Proves JsonRpcRequest/JsonRpcResponse do NOT impose a spurious T: Default bound.
    let req_raw = r#"{"jsonrpc":"2.0","id":1,"method":"getAccountInfo","params":{"key":"EtrnLzgbS7nMMy5fbD42kXiUzGg8XQzJ972Xtk1cjWih"}}"#;
    let parsed_req: JsonRpcRequest<NonDefaultPayload> = serde_json::from_str(req_raw).unwrap();
    assert_eq!(parsed_req.params().unwrap().key, ProgramIds::PROD_PHOENIX);

    let no_params: JsonRpcRequest<NonDefaultPayload> =
      serde_json::from_str(r#"{"jsonrpc":"2.0","id":"2","method":"getHealth"}"#).unwrap();
    assert_eq!(no_params.id(), JsonRpcId::new(2));
    assert!(no_params.params().is_none());

    let err_resp: JsonRpcResponse<NonDefaultPayload> = serde_json::from_str(
      r#"{"jsonrpc":"2.0","id":3,"error":{"code":-32602,"message":"invalid params"}}"#,
    )
    .unwrap();
    assert!(err_resp.result().is_none());
    assert_eq!(err_resp.into_result().unwrap_err().code(), -32602);

    // Live-style getAccountInfo response for GlobalConfiguration (space 2560, base64 tuple)
    let acct_rpc = r#"{
      "jsonrpc": "2.0",
      "id": 1,
      "result": {
        "context": {"slot": 480290759, "apiVersion": "2.2.0"},
        "value": {
          "lamports": 18691200,
          "owner": "EtrnLzgbS7nMMy5fbD42kXiUzGg8XQzJ972Xtk1cjWih",
          "data": ["JZLU0i+IbxQ=", "base64"],
          "executable": false,
          "rentEpoch": 18446744073709551615,
          "space": 2560
        }
      }
    }"#;
    let resp: JsonRpcResponse<RpcContextValue<Option<AccountInfoResult>>> =
      serde_json::from_str(acct_rpc).unwrap();
    let (ctx, val) = resp.into_result().unwrap().into_parts();
    assert_eq!(ctx.slot(), SlotU64::new(480_290_759));
    let info = val.unwrap();
    assert_eq!(info.owner(), ProgramIds::PROD_PHOENIX);
    assert_eq!(info.space(), Some(2560));
    assert_eq!(
      info.data(),
      &EncodedAccountData::new("JZLU0i+IbxQ=", AccountEncoding::Base64)
    );

    let bh: LatestBlockhash = serde_json::from_str(
      r#"{"blockhash":"2zskx2iyCvb6Stg7RBZkt1f6MrF4dpYtMG3yMvKwqtUZ","lastValidBlockHeight":310000000}"#,
    )
    .unwrap();
    assert_eq!(bh.last_valid_block_height(), 310_000_000);

    let sig_ok: SignatureStatus = serde_json::from_str(
      r#"{"slot":480290760,"confirmations":null,"err":null,"confirmationStatus":"finalized"}"#,
    )
    .unwrap();
    assert!(sig_ok.is_ok());

    let sig_err: SignatureStatus = serde_json::from_str(
      r#"{"slot":480290761,"err":{"InstructionError":[0,{"Custom":42}]},"confirmationStatus":"processed"}"#,
    )
    .unwrap();
    assert!(!sig_err.is_ok());
    assert!(
      sig_err
        .err()
        .unwrap()
        .summary()
        .contains("InstructionError")
    );

    let sim: SimulateTransactionResult = serde_json::from_str(
      r#"{"err":null,"logs":["Program EtrnLzgb... invoke [1]","Program EtrnLzgb... success"],"unitsConsumed":45000,"returnData":{"programId":"RiSeVw3ZjNfsaXPRb4mgaqYaEEt41pNNJoDvVh7pgQj","data":["AQID","base64"]}}"#,
    )
    .unwrap();
    assert!(sim.is_ok());
    assert_eq!(sim.units_consumed(), Some(45_000));
    assert_eq!(sim.return_data().unwrap().program_id(), ProgramIds::HAWKEYE);

    let send_cfg = SendTransactionConfig::new()
      .with_skip_preflight(true)
      .with_encoding(AccountEncoding::Base64)
      .with_preflight_commitment(Commitment::Confirmed);
    let cfg_json = serde_json::to_string(&send_cfg).unwrap();
    assert_eq!(
      serde_json::from_str::<SendTransactionConfig>(&cfg_json).unwrap(),
      send_cfg
    );
  }

  fn assert_open_enum_serde<T>(known: &T, wire: &str)
  where
    T: fmt::Debug + Eq + serde::Serialize + serde::de::DeserializeOwned + for<'a> From<&'a str>,
  {
    let json = serde_json::to_string(known).unwrap();
    assert_eq!(json, format!("\"{wire}\""));
    assert_eq!(&serde_json::from_str::<T>(&json).unwrap(), known);
    assert_eq!(
      &serde_json::from_value::<T>(serde_json::json!(wire)).unwrap(),
      known
    );
    assert!(serde_json::from_str::<T>("123").is_err());

    let unknown_str = serde_json::from_str::<T>(r#""__unknown__""#);
    let unknown_val = serde_json::from_value::<T>(serde_json::json!("__unknown__"));
    #[cfg(feature = "strict-serde")]
    {
      assert!(unknown_str.is_err());
      assert!(unknown_val.is_err());
    }
    #[cfg(not(feature = "strict-serde"))]
    {
      let expected = T::from("__unknown__");
      assert_eq!(unknown_str.unwrap(), expected);
      assert_eq!(unknown_val.unwrap(), expected);
    }
    let other = T::from("__other__");
    assert_eq!(serde_json::to_string(&other).unwrap(), r#""__other__""#);
  }

  #[test]
  fn buffered_value_decimal_ids_empty_and_open_enum_serde() {
    // Round-trip every BufferedValue variant through BufferedDeserializer back to BufferedValue.
    assert!(matches!(
      BufferedValue::Null
        .deserialize_into::<BufferedValue, serde_json::Error>()
        .unwrap(),
      BufferedValue::Null
    ));
    assert!(matches!(
      BufferedValue::Bool(true)
        .deserialize_into::<BufferedValue, serde_json::Error>()
        .unwrap(),
      BufferedValue::Bool(true)
    ));
    assert!(matches!(
      BufferedValue::I64(-7)
        .deserialize_into::<BufferedValue, serde_json::Error>()
        .unwrap(),
      BufferedValue::I64(-7)
    ));
    assert!(matches!(
      BufferedValue::U64(7)
        .deserialize_into::<BufferedValue, serde_json::Error>()
        .unwrap(),
      BufferedValue::U64(7)
    ));
    assert!(matches!(
      BufferedValue::I128(-99)
        .deserialize_into::<BufferedValue, serde_json::Error>()
        .unwrap(),
      BufferedValue::I128(-99)
    ));
    assert!(matches!(
      BufferedValue::U128(99)
        .deserialize_into::<BufferedValue, serde_json::Error>()
        .unwrap(),
      BufferedValue::U128(99)
    ));
    assert!(matches!(
      BufferedValue::F64(1.25)
        .deserialize_into::<BufferedValue, serde_json::Error>()
        .unwrap(),
      BufferedValue::F64(_)
    ));
    assert!(matches!(
      BufferedValue::Char('z')
        .deserialize_into::<BufferedValue, serde_json::Error>()
        .unwrap(),
      BufferedValue::Char('z')
    ));
    assert!(matches!(
      BufferedValue::Str(String::from("hi"))
        .deserialize_into::<BufferedValue, serde_json::Error>()
        .unwrap(),
      BufferedValue::Str(ref s) if s == "hi"
    ));
    assert!(matches!(
      BufferedValue::Bytes(vec![1, 2])
        .deserialize_into::<BufferedValue, serde_json::Error>()
        .unwrap(),
      BufferedValue::Bytes(ref b) if b.as_slice() == [1, 2]
    ));
    assert!(matches!(
      BufferedValue::Seq(vec![BufferedValue::Null])
        .deserialize_into::<BufferedValue, serde_json::Error>()
        .unwrap(),
      BufferedValue::Seq(ref items) if items.len() == 1
    ));
    assert!(matches!(
      BufferedValue::Map(vec![(
        BufferedValue::Str(String::from("k")),
        BufferedValue::Bool(false)
      )])
      .deserialize_into::<BufferedValue, serde_json::Error>()
      .unwrap(),
      BufferedValue::Map(ref entries) if entries.len() == 1
    ));

    enum CustomBufferedDe {
      Bytes,
      None,
      Some,
      Newtype,
      Bad,
    }

    impl<'de> serde::Deserializer<'de> for CustomBufferedDe {
      type Error = serde_json::Error;

      fn deserialize_any<V: serde::de::Visitor<'de>>(
        self,
        visitor: V,
      ) -> Result<V::Value, Self::Error> {
        match self {
          Self::Bytes => visitor.visit_bytes(b"xy"),
          Self::None => visitor.visit_none(),
          Self::Some => visitor.visit_some(Self::Bytes),
          Self::Newtype => visitor.visit_newtype_struct(Self::None),
          Self::Bad => Err(serde::de::Error::invalid_type(
            serde::de::Unexpected::Other("bad"),
            &visitor,
          )),
        }
      }

      serde::forward_to_deserialize_any! {
        bool i8 i16 i32 i64 i128 u8 u16 u32 u64 u128 f32 f64 char str string
        bytes byte_buf option unit unit_struct newtype_struct seq tuple
        tuple_struct map struct enum identifier ignored_any
      }
    }

    assert!(matches!(
      BufferedValue::deserialize(CustomBufferedDe::Bytes).unwrap(),
      BufferedValue::Bytes(ref b) if b.as_slice() == b"xy"
    ));
    assert!(matches!(
      BufferedValue::deserialize(CustomBufferedDe::None).unwrap(),
      BufferedValue::Null
    ));
    assert!(matches!(
      BufferedValue::deserialize(CustomBufferedDe::Some).unwrap(),
      BufferedValue::Bytes(ref b) if b.as_slice() == b"xy"
    ));
    assert!(matches!(
      BufferedValue::deserialize(CustomBufferedDe::Newtype).unwrap(),
      BufferedValue::Null
    ));
    assert!(BufferedValue::deserialize(CustomBufferedDe::Bad).is_err());

    // BufferedDeserializer: option, newtype_struct, enum (str/map/other), ignored_any.
    assert_eq!(
      BufferedValue::Null
        .deserialize_into::<Option<u64>, serde_json::Error>()
        .unwrap(),
      None
    );
    assert_eq!(
      BufferedValue::U64(5)
        .deserialize_into::<Option<u64>, serde_json::Error>()
        .unwrap(),
      Some(5)
    );
    #[derive(Debug, PartialEq, Eq, Deserialize)]
    struct NewtypeWrap(u64);
    assert_eq!(
      BufferedValue::U64(7)
        .deserialize_into::<NewtypeWrap, serde_json::Error>()
        .unwrap(),
      NewtypeWrap(7)
    );
    #[derive(Debug, PartialEq, Eq, Deserialize)]
    enum MapEnum {
      Unit,
      Val(u64),
    }
    assert_eq!(
      BufferedValue::Str(String::from("Unit"))
        .deserialize_into::<MapEnum, serde_json::Error>()
        .unwrap(),
      MapEnum::Unit
    );
    assert_eq!(
      BufferedValue::Map(vec![(
        BufferedValue::Str(String::from("Val")),
        BufferedValue::U64(9)
      )])
      .deserialize_into::<MapEnum, serde_json::Error>()
      .unwrap(),
      MapEnum::Val(9)
    );
    assert!(
      BufferedValue::U64(9)
        .deserialize_into::<MapEnum, serde_json::Error>()
        .is_err()
    );
    let _ignored: serde::de::IgnoredAny = BufferedValue::U64(9)
      .deserialize_into::<serde::de::IgnoredAny, serde_json::Error>()
      .unwrap();

    // Decimal i128/u128/non-finite f64 visitors via BufferedValue.
    assert_eq!(
      BufferedValue::I128(-12345)
        .deserialize_into::<Decimal, serde_json::Error>()
        .unwrap(),
      Decimal::from(-12345_i32)
    );
    assert!(
      BufferedValue::I128(i128::MAX)
        .deserialize_into::<Decimal, serde_json::Error>()
        .is_err()
    );
    assert_eq!(
      BufferedValue::U128(12345)
        .deserialize_into::<Decimal, serde_json::Error>()
        .unwrap(),
      Decimal::from(12345_u32)
    );
    assert!(
      BufferedValue::U128(u128::MAX)
        .deserialize_into::<Decimal, serde_json::Error>()
        .is_err()
    );
    assert!(
      BufferedValue::F64(f64::NAN)
        .deserialize_into::<Decimal, serde_json::Error>()
        .is_err()
    );
    assert!(
      BufferedValue::F64(f64::INFINITY)
        .deserialize_into::<Decimal, serde_json::Error>()
        .is_err()
    );

    // ClientOrderId u128/i64 visitors via BufferedValue.
    assert_eq!(
      BufferedValue::U128(u128::MAX)
        .deserialize_into::<ClientOrderId, serde_json::Error>()
        .unwrap(),
      ClientOrderId::new(u128::MAX)
    );
    assert_eq!(
      BufferedValue::I64(42)
        .deserialize_into::<ClientOrderId, serde_json::Error>()
        .unwrap(),
      ClientOrderId::new(42)
    );

    // Empty with non-string map key triggers RejectKey::expecting under strict-serde.
    let map_non_str = BufferedValue::Map(vec![(BufferedValue::U64(1), BufferedValue::Null)])
      .deserialize_into::<Empty, serde_json::Error>();
    #[cfg(feature = "strict-serde")]
    assert!(map_non_str.is_err());
    #[cfg(not(feature = "strict-serde"))]
    assert_eq!(map_non_str.unwrap(), Empty);

    // Open enum serde (visit_str, visit_string via from_value, Serialize, expecting).
    assert_open_enum_serde(&RunningState::Active, "active");
    assert_open_enum_serde(&MarketStatus::Active, "active");
    assert_open_enum_serde(&AssetClass::Crypto, "crypto");
    assert_open_enum_serde(&WsChannel::Exchange, "exchange");
    assert_open_enum_serde(&OrderType::Limit, "limit");
    assert_open_enum_serde(&OrderStatus::Open, "open");
    assert_open_enum_serde(&CollateralEventKind::Deposit, "deposit");
    assert_open_enum_serde(&CalendarSessionKind::Regular, "regular");

    // Default triggerPriceKind on AttachedConditionalSpec when omitted.
    let spec: AttachedConditionalSpec =
      serde_json::from_str(r#"{"kind":"takeProfit","triggerPrice":200}"#).unwrap();
    assert_eq!(spec.trigger_price_kind(), TriggerPriceKind::Mark);
  }

  #[test]
  fn rpc_exhaustive_serde_and_error_paths() {
    // JsonRpcId serde visitors and error paths.
    assert_eq!(
      BufferedValue::I64(7)
        .deserialize_into::<JsonRpcId, serde_json::Error>()
        .unwrap(),
      JsonRpcId::new(7)
    );
    assert!(serde_json::from_str::<JsonRpcId>("false").is_err());
    assert!(serde_json::from_str::<JsonRpcId>("-1").is_err());
    assert!(serde_json::from_str::<JsonRpcId>(r#""bad""#).is_err());

    // JsonRpcResponse missing both result and error.
    let missing: JsonRpcResponse<u64> =
      serde_json::from_str(r#"{"jsonrpc":"2.0","id":1}"#).unwrap();
    assert_eq!(missing.into_result().unwrap_err().code(), -32603);

    // EncodedAccountData serialize, legacy base58 str/string, and seq errors.
    let enc = EncodedAccountData::new("AQ==", AccountEncoding::Base64);
    assert_eq!(serde_json::to_string(&enc).unwrap(), r#"["AQ==","base64"]"#);
    let legacy_str: EncodedAccountData = serde_json::from_str(r#""1111""#).unwrap();
    assert_eq!(legacy_str.encoding(), AccountEncoding::Base58);
    assert_eq!(legacy_str.data(), "1111");
    let legacy_val: EncodedAccountData = serde_json::from_value(serde_json::json!("1111")).unwrap();
    assert_eq!(legacy_val, legacy_str);
    assert!(serde_json::from_str::<EncodedAccountData>("123").is_err());
    assert!(serde_json::from_str::<EncodedAccountData>("[]").is_err());
    assert!(serde_json::from_str::<EncodedAccountData>(r#"["AQ=="]"#).is_err());
    assert!(serde_json::from_str::<EncodedAccountData>(r#"["AQ==","base64","extra"]"#).is_err());

    // RpcTransactionError serialize, expecting, visit_str, visit_string, visit_seq, and all BufferedValue variants.
    let tx_str: RpcTransactionError = serde_json::from_str(r#""AccountNotFound""#).unwrap();
    assert_eq!(tx_str.summary(), "AccountNotFound");
    assert_eq!(
      serde_json::to_string(&tx_str).unwrap(),
      r#""AccountNotFound""#
    );
    let tx_val: RpcTransactionError =
      serde_json::from_value(serde_json::json!("AccountNotFound")).unwrap();
    assert_eq!(tx_val, tx_str);
    assert!(serde_json::from_str::<RpcTransactionError>("123").is_err());

    let tx_seq: RpcTransactionError =
      serde_json::from_str(r#"["err",null,true,-1,2,1.5,{"a":1,"b":2}]"#).unwrap();
    assert!(tx_seq.summary().contains("null"));
    assert!(tx_seq.summary().contains("true"));

    let all_buffered_err: RpcTransactionError = BufferedValue::Seq(vec![
      BufferedValue::Null,
      BufferedValue::Bool(false),
      BufferedValue::I64(-1),
      BufferedValue::U64(2),
      BufferedValue::I128(-3),
      BufferedValue::U128(4),
      BufferedValue::F64(1.5),
      BufferedValue::Char('c'),
      BufferedValue::Str(String::from("s")),
      BufferedValue::Bytes(vec![1, 2]),
      BufferedValue::Map(vec![
        (
          BufferedValue::Str(String::from("k1")),
          BufferedValue::U64(1),
        ),
        (
          BufferedValue::Str(String::from("k2")),
          BufferedValue::U64(2),
        ),
      ]),
    ])
    .deserialize_into::<RpcTransactionError, serde_json::Error>()
    .unwrap();
    assert!(all_buffered_err.summary().contains("-3"));
    assert!(all_buffered_err.summary().contains("'c'"));
    assert!(all_buffered_err.summary().contains("[1, 2]"));
  }

  #[test]
  fn ws_subscriptions_client_exchange_and_server_exhaustive() {
    let trader = WsTraderSubscription::new(ProgramIds::PROD_LOG_AUTHORITY, TraderPdaIndex::new(0));
    let sub_pairs: [(WsSubscription, &str, &str); 12] = [
      (
        WsSubscription::Exchange(WsExchangeSubscription::new().with_encoding(WsEncoding::Json)),
        r#"{"channel":"exchange","encoding":"json"}"#,
        r#"{"encoding":"json","channel":"exchange"}"#,
      ),
      (
        WsSubscription::L2Book(
          WsL2BookSubscription::new(MarketSymbol::from_static("SOL"))
            .with_bypass_execution_band(true),
        ),
        r#"{"channel":"l2Book","coin":"SOL","bypassExecutionBand":true}"#,
        r#"{"bypassExecutionBand":true,"coin":"SOL","channel":"l2Book"}"#,
      ),
      (
        WsSubscription::Orderbook(
          WsOrderbookSubscription::new(MarketSymbol::from_static("SOL"))
            .with_bypass_execution_band(false),
        ),
        r#"{"channel":"orderbook","symbol":"SOL","bypassExecutionBand":false}"#,
        r#"{"bypassExecutionBand":false,"symbol":"SOL","channel":"orderbook"}"#,
      ),
      (
        WsSubscription::MarketStatsV2(
          WsMarketStatsV2Subscription::new()
            .with_symbols(ThinVec::from_slice(&[MarketSymbol::from_static("SOL")])),
        ),
        r#"{"channel":"marketStatsV2","symbols":["SOL"]}"#,
        r#"{"symbols":["SOL"],"channel":"marketStatsV2"}"#,
      ),
      (
        WsSubscription::MarkPrice(
          WsOptionalSymbolSubscription::new().with_symbol(MarketSymbol::from_static("SOL")),
        ),
        r#"{"channel":"markPrice","symbol":"SOL"}"#,
        r#"{"symbol":"SOL","channel":"markPrice"}"#,
      ),
      (
        WsSubscription::FundingRate(
          WsOptionalSymbolSubscription::new().with_symbol(MarketSymbol::from_static("SOL")),
        ),
        r#"{"channel":"fundingRate","symbol":"SOL"}"#,
        r#"{"symbol":"SOL","channel":"fundingRate"}"#,
      ),
      (
        WsSubscription::Fills(
          WsFillsSubscription::new().with_market_symbol(MarketSymbol::from_static("SOL")),
        ),
        r#"{"channel":"fills","marketSymbol":"SOL"}"#,
        r#"{"marketSymbol":"SOL","channel":"fills"}"#,
      ),
      (
        WsSubscription::Trades(
          WsOptionalSymbolSubscription::new().with_symbol(MarketSymbol::from_static("SOL")),
        ),
        r#"{"channel":"trades","symbol":"SOL"}"#,
        r#"{"symbol":"SOL","channel":"trades"}"#,
      ),
      (
        WsSubscription::Candles(WsCandlesSubscription::new(
          MarketSymbol::from_static("SOL"),
          CandleTimeframe::M1,
        )),
        r#"{"channel":"candles","symbol":"SOL","timeframe":"1m"}"#,
        r#"{"timeframe":"1m","symbol":"SOL","channel":"candles"}"#,
      ),
      (
        WsSubscription::Market(
          WsOptionalSymbolSubscription::new().with_symbol(MarketSymbol::from_static("SOL")),
        ),
        r#"{"channel":"market","symbol":"SOL"}"#,
        r#"{"symbol":"SOL","channel":"market"}"#,
      ),
      (
        WsSubscription::TraderState(trader),
        r#"{"channel":"traderState","authority":"GdxfTLSsdSY37G6fZoYtdGDSfgFnbT2EmRpuePZxWShS","traderPdaIndex":0}"#,
        r#"{"traderPdaIndex":0,"authority":"GdxfTLSsdSY37G6fZoYtdGDSfgFnbT2EmRpuePZxWShS","channel":"traderState"}"#,
      ),
      (
        WsSubscription::Twap(trader),
        r#"{"channel":"twap","authority":"GdxfTLSsdSY37G6fZoYtdGDSfgFnbT2EmRpuePZxWShS","traderPdaIndex":0}"#,
        r#"{"traderPdaIndex":0,"authority":"GdxfTLSsdSY37G6fZoYtdGDSfgFnbT2EmRpuePZxWShS","channel":"twap"}"#,
      ),
    ];
    for (sub, fast, ooo) in sub_pairs {
      assert_eq!(serde_json::from_str::<WsSubscription>(fast).unwrap(), sub);
      assert_eq!(serde_json::from_str::<WsSubscription>(ooo).unwrap(), sub);
      let rt = serde_json::to_string(&sub).unwrap();
      assert_eq!(serde_json::from_str::<WsSubscription>(&rt).unwrap(), sub);
    }

    // Parameterless, unknown, and error WsSubscription paths.
    let spot_extra =
      serde_json::from_str::<WsSubscription>(r#"{"extra":1,"channel":"spotCollateralStats"}"#);
    #[cfg(feature = "strict-serde")]
    assert!(spot_extra.is_err());
    #[cfg(not(feature = "strict-serde"))]
    assert_eq!(spot_extra.unwrap(), WsSubscription::SpotCollateralStats);

    let sub_other_fast = serde_json::from_str::<WsSubscription>(r#"{"channel":"futureSub","a":1}"#);
    let sub_other_ooo = serde_json::from_str::<WsSubscription>(r#"{"a":1,"channel":"futureSub"}"#);
    #[cfg(feature = "strict-serde")]
    {
      assert!(sub_other_fast.is_err());
      assert!(sub_other_ooo.is_err());
    }
    #[cfg(not(feature = "strict-serde"))]
    {
      let expected = WsSubscription::Other(Utf8Bytes::from_static("futureSub"));
      assert_eq!(sub_other_fast.unwrap(), expected);
      assert_eq!(sub_other_ooo.unwrap(), expected);
    }
    assert_eq!(
      serde_json::to_string(&WsSubscription::Other(Utf8Bytes::from_static("custom"))).unwrap(),
      r#"{"channel":"custom"}"#
    );
    assert!(serde_json::from_str::<WsSubscription>("123").is_err());
    assert!(serde_json::from_str::<WsSubscription>("{}").is_err());
    assert!(serde_json::from_str::<WsSubscription>(r#"{"coin":"SOL"}"#).is_err());
    assert!(
      serde_json::from_str::<WsSubscription>(
        r#"{"coin":"SOL","channel":"l2Book","channel":"l2Book"}"#,
      )
      .is_err()
    );

    // WsClientMessage unsubscribe + error paths.
    let unsub = WsClientMessage::unsubscribe(WsSubscription::AllMids);
    let unsub_json = serde_json::to_string(&unsub).unwrap();
    assert_eq!(
      serde_json::from_str::<WsClientMessage>(&unsub_json).unwrap(),
      unsub
    );
    assert!(serde_json::from_str::<WsClientMessage>("123").is_err());
    assert!(
      serde_json::from_str::<WsClientMessage>(
        r#"{"type":"subscribe","type":"unsubscribe","subscription":{"channel":"allMids"}}"#,
      )
      .is_err()
    );
    assert!(
      serde_json::from_str::<WsClientMessage>(
        r#"{"type":"subscribe","subscription":{"channel":"allMids"},"subscription":{"channel":"allMids"}}"#,
      )
      .is_err()
    );
    assert!(
      serde_json::from_str::<WsClientMessage>(r#"{"subscription":{"channel":"allMids"}}"#).is_err()
    );
    assert!(serde_json::from_str::<WsClientMessage>(r#"{"type":"subscribe"}"#).is_err());
    let client_extra = serde_json::from_str::<WsClientMessage>(
      r#"{"type":"subscribe","subscription":{"channel":"allMids"},"extra":1}"#,
    );
    #[cfg(feature = "strict-serde")]
    assert!(client_extra.is_err());
    #[cfg(not(feature = "strict-serde"))]
    assert_eq!(
      client_extra.unwrap(),
      WsClientMessage::subscribe(WsSubscription::AllMids)
    );

    // WsExchangeMessage standalone: EncodedSnapshot (with slotIndex), Snapshot, Delta (all ops), and errors.
    let ex_enc_json = r#"{"messageType":"encodedSnapshot","version":1,"encoding":"base64+zstd","payload":"AA==","sequenceNumber":"10","slot":100,"slotIndex":5,"reason":"snapshot"}"#;
    let ex_enc: WsExchangeMessage = serde_json::from_str(ex_enc_json).unwrap();
    assert_eq!(
      serde_json::from_str::<WsExchangeMessage>(&serde_json::to_string(&ex_enc).unwrap()).unwrap(),
      ex_enc
    );

    let ex_state_json = r#"{"programId":"EtrnLzgbS7nMMy5fbD42kXiUzGg8XQzJ972Xtk1cjWih","globalConfig":"2zskx2iyCvb6Stg7RBZkt1f6MrF4dpYtMG3yMvKwqtUZ","currentAuthorities":{"rootAuthority":"GPgADQrhzGoUgLqxsZMKvSpwcLaJFVTq6gEixKhmcwpm","riskAuthority":"8wTcJdg4Xw3wnvmBu7Sokn3c2UnnHUhuB5g9sfeCMidR","marketAuthority":"8wTcJdg4Xw3wnvmBu7Sokn3c2UnnHUhuB5g9sfeCMidR","oracleAuthority":"8wTcJdg4Xw3wnvmBu7Sokn3c2UnnHUhuB5g9sfeCMidR"},"canonicalMint":"PhUsd11YkbjSaWjFncfAAmatntsjx3MgDR9B6g1ks3A","usdcMint":"EPjFWdd5AufqSSqeM2qN1xzybapC8G4wEGGkZwyTDt1v","globalVault":"PhUsd11YkbjSaWjFncfAAmatntsjx3MgDR9B6g1ks3A","perpAssetMap":"EtrnLzgbS7nMMy5fbD42kXiUzGg8XQzJ972Xtk1cjWih","globalTraderIndex":[],"activeTraderBuffer":[],"withdrawQueue":"EMBERpYNE6ehWmXymZZS2skiFmCa9V5dp14e1iduM5qy","pendingWithdrawThrottleReplenishment":"0","exchangeStatusBits":131,"exchangeStatusFeatures":["initialized","active"],"runningState":"active","active":true,"gated":false,"withdrawalsAvailable":true}"#;
    let ex_snap_fast = format!(
      r#"{{"messageType":"snapshot","version":1,"sequenceNumber":"50","slot":10,"slotIndex":2,"reason":"snapshot","exchange":{ex_state_json},"markets":[],"spotCollaterals":[]}}"#
    );
    let ex_snap_ooo = format!(
      r#"{{"spotCollaterals":[],"markets":[],"exchange":{ex_state_json},"reason":"snapshot","slotIndex":2,"slot":10,"sequenceNumber":"50","version":1,"messageType":"snapshot"}}"#
    );
    let ex_snap: WsExchangeMessage = serde_json::from_str(&ex_snap_fast).unwrap();
    assert_eq!(
      serde_json::from_str::<WsExchangeMessage>(&ex_snap_ooo).unwrap(),
      ex_snap
    );
    assert_eq!(ex_snap.message_type(), ExchangeMessageType::Snapshot);
    assert_eq!(ex_snap.sequence_number().get(), 50);
    assert_eq!(ex_snap.slot(), SlotU64::new(10));
    assert_eq!(
      serde_json::from_str::<WsExchangeMessage>(&serde_json::to_string(&ex_snap).unwrap()).unwrap(),
      ex_snap
    );

    let ex_delta_fast = r#"{"messageType":"delta","version":1,"sequenceNumber":"51","slot":11,"slotIndex":1,"ops":[{"kind":"exchangeStatusChanged","previousBits":128,"newBits":129,"previousFeatures":["initialized"],"newFeatures":["initialized","active"],"enabledFeatures":["active"],"disabledFeatures":[],"active":true,"gated":false},{"kind":"marketParameterUpdated","symbol":"SOL","update":{"kind":"cancelRiskFactorUpdated","previous":70.0,"new":60.0,"previousBps":7000,"newBps":6000}},{"kind":"marketStatusChanged","symbol":"SOL","previousMarketStatus":"paused","newMarketStatus":"active"},{"kind":"marketClosed","symbol":"OLD","previousMarketStatus":"active","finalizedMarkPrice":"10000"},{"kind":"marketTombstoned","symbol":"OLD","previousMarketStatus":"closed","finalSequenceNumber":"1","finalTradeSequenceNumber":"2","finalOrderSequenceNumber":"3"},{"kind":"marketDeleted","symbol":"OLD","assetId":99},{"kind":"marketMetadataUpdated","symbol":"SOL","metadata":null}]}"#;
    let ex_delta_ooo = r#"{"ops":[{"kind":"marketDeleted","symbol":"OLD","assetId":99}],"slotIndex":1,"slot":11,"sequenceNumber":"51","version":1,"messageType":"delta"}"#;
    let ex_delta: WsExchangeMessage = serde_json::from_str(ex_delta_fast).unwrap();
    let ex_delta_2: WsExchangeMessage = serde_json::from_str(ex_delta_ooo).unwrap();
    assert_eq!(ex_delta_2.message_type(), ExchangeMessageType::Delta);
    assert_eq!(ex_delta.message_type(), ExchangeMessageType::Delta);
    assert_eq!(ex_delta.sequence_number().get(), 51);
    assert_eq!(ex_delta.slot(), SlotU64::new(11));
    assert_eq!(
      serde_json::from_str::<WsExchangeMessage>(&serde_json::to_string(&ex_delta).unwrap())
        .unwrap(),
      ex_delta
    );

    assert!(serde_json::from_str::<WsExchangeMessage>("123").is_err());
    assert!(serde_json::from_str::<WsExchangeMessage>("{}").is_err());
    assert!(serde_json::from_str::<WsExchangeMessage>(r#"{"slot":1}"#).is_err());
    assert!(
      serde_json::from_str::<WsExchangeMessage>(
        r#"{"slot":1,"messageType":"delta","messageType":"delta"}"#,
      )
      .is_err()
    );

    // WsServerMessage: all 16 known channels (fast path, out-of-order path, Serialize, channel/channel_name).
    let ex_ch_fast = format!(
      r#"{{"channel":"exchange","messageType":"snapshot","version":1,"sequenceNumber":"50","slot":10,"slotIndex":2,"reason":"snapshot","exchange":{ex_state_json},"markets":[],"spotCollaterals":[]}}"#
    );
    let ex_ch_ooo = format!(
      r#"{{"spotCollaterals":[],"markets":[],"exchange":{ex_state_json},"reason":"snapshot","slotIndex":2,"slot":10,"sequenceNumber":"50","version":1,"messageType":"snapshot","channel":"exchange"}}"#
    );
    let caps_view = r#"{"placeLimitOrder":{"immediate":true},"placeMarketOrder":{"immediate":true},"riskIncreasingTrade":{"immediate":true},"riskReducingTrade":{"immediate":true},"depositCollateral":{"immediate":true},"withdrawCollateral":{"immediate":true}}"#;
    let ts_ch_fast = format!(
      r#"{{"channel":"traderState","authority":"GdxfTLSsdSY37G6fZoYtdGDSfgFnbT2EmRpuePZxWShS","traderPdaIndex":0,"slot":100,"slotIndex":1,"messageType":"snapshot","version":1,"capabilities":{{"flags":63,"state":"active","capabilities":{caps_view}}},"makerFeeOverrideMultiplier":1.0,"takerFeeOverrideMultiplier":1.0,"subaccounts":[]}}"#
    );
    let ts_ch_ooo = format!(
      r#"{{"subaccounts":[],"takerFeeOverrideMultiplier":1.0,"makerFeeOverrideMultiplier":1.0,"capabilities":{{"flags":63,"state":"active","capabilities":{caps_view}}},"version":1,"messageType":"snapshot","slotIndex":1,"slot":100,"traderPdaIndex":0,"authority":"GdxfTLSsdSY37G6fZoYtdGDSfgFnbT2EmRpuePZxWShS","channel":"traderState"}}"#
    );

    let server_cases: [(&str, WsChannel, &str, &str); 16] = [
      (
        "subscriptionStatus",
        WsChannel::SubscriptionStatus,
        r#"{"channel":"subscriptionStatus","status":"unsubscribed","subscription":{"channel":"allMids"}}"#,
        r#"{"subscription":{"channel":"allMids"},"status":"unsubscribed","channel":"subscriptionStatus"}"#,
      ),
      ("exchange", WsChannel::Exchange, &ex_ch_fast, &ex_ch_ooo),
      (
        "l2Book",
        WsChannel::L2Book,
        r#"{"channel":"l2Book","coin":"SOL","timestamp":1797011100,"slot":100,"slotIndex":1,"bids":[[100.5,2.0]],"asks":[[101.0,3.0]]}"#,
        r#"{"asks":[[101.0,3.0]],"bids":[[100.5,2.0]],"slotIndex":1,"slot":100,"timestamp":1797011100,"coin":"SOL","channel":"l2Book"}"#,
      ),
      (
        "orderbook",
        WsChannel::Orderbook,
        r#"{"channel":"orderbook","symbol":"SOL","orderbook":{"bids":[[100.5,2.0]],"asks":[[101.0,3.0]],"mid":100.75},"slot":100,"slotIndex":2}"#,
        r#"{"slotIndex":2,"slot":100,"orderbook":{"bids":[[100.5,2.0]],"asks":[[101.0,3.0]],"mid":100.75},"symbol":"SOL","channel":"orderbook"}"#,
      ),
      (
        "allMids",
        WsChannel::AllMids,
        r#"{"channel":"allMids","mids":{"SOL":179.5},"slot":100,"slotIndex":1,"timestamp":1797011100}"#,
        r#"{"timestamp":1797011100,"slotIndex":1,"slot":100,"mids":{"SOL":179.5},"channel":"allMids"}"#,
      ),
      (
        "marketStatsV2",
        WsChannel::MarketStatsV2,
        r#"{"channel":"marketStatsV2","symbols":["SOL"],"slot":100,"slotIndex":1,"stats":[{"cumulativeFundingQuoteLotsPerBaseLot":"55309","symbol":"SOL","timestamp":1797011106,"openInterest":1000.0,"markPrice":180.0,"midPrice":180.05,"oraclePrice":179.9,"oraclePriceSlot":100,"markPriceSlot":100,"prevDayMarkPrice":175.0,"dayVolumeUsd":50000.0,"dayVolumeBase":280.0,"currentFundingRate":0.001,"eightHourFundingRate":0.008,"annualizedFundingRate":8.76}]}"#,
        r#"{"stats":[{"cumulativeFundingQuoteLotsPerBaseLot":"55309","symbol":"SOL","timestamp":1797011106,"openInterest":1000.0,"markPrice":180.0,"midPrice":180.05,"oraclePrice":179.9,"oraclePriceSlot":100,"markPriceSlot":100,"prevDayMarkPrice":175.0,"dayVolumeUsd":50000.0,"dayVolumeBase":280.0,"currentFundingRate":0.001,"eightHourFundingRate":0.008,"annualizedFundingRate":8.76}],"slotIndex":1,"slot":100,"symbols":["SOL"],"channel":"marketStatsV2"}"#,
      ),
      (
        "spotCollateralStats",
        WsChannel::SpotCollateralStats,
        r#"{"channel":"spotCollateralStats","slot":100,"slotIndex":1,"assets":[{"assetIndex":4294901760,"symbol":"SOL","decimals":9,"perpAssetIndex":0,"maxGlobalBalance":"50000000000000","currGlobalBalance":"8101686816995","remainingGlobalBalance":"41898313183005","oraclePrice":{"ticks":"6105","tickSize":"100","baseLotDecimals":2,"lastUpdateSlot":"485839689","lastUpdateTimestamp":"1798210887","staleThresholdSlots":"50","hardStaleMultiplier":10}}]}"#,
        r#"{"assets":[{"assetIndex":4294901760,"symbol":"SOL","decimals":9,"perpAssetIndex":0,"maxGlobalBalance":"50000000000000","currGlobalBalance":"8101686816995","remainingGlobalBalance":"41898313183005","oraclePrice":{"ticks":"6105","tickSize":"100","baseLotDecimals":2,"lastUpdateSlot":"485839689","lastUpdateTimestamp":"1798210887","staleThresholdSlots":"50","hardStaleMultiplier":10}}],"slotIndex":1,"slot":100,"channel":"spotCollateralStats"}"#,
      ),
      (
        "markPrice",
        WsChannel::MarkPrice,
        r#"{"channel":"markPrice","slot":100,"slotIndex":1,"symbol":"SOL","markPrice":180.0}"#,
        r#"{"markPrice":180.0,"symbol":"SOL","slotIndex":1,"slot":100,"channel":"markPrice"}"#,
      ),
      (
        "fundingRate",
        WsChannel::FundingRate,
        r#"{"channel":"fundingRate","symbol":"SOL","funding":0.0001}"#,
        r#"{"funding":0.0001,"symbol":"SOL","channel":"fundingRate"}"#,
      ),
      (
        "fills",
        WsChannel::Fills,
        r#"{"channel":"fills","symbol":"SOL","fills":[{"marketSymbol":"SOL","baseQty":"-0.04","quoteQty":"2.4472","price":"61.18","timestamp":"2026-12-25T14:57:07Z","transactionSignature":"2ji4pnqWmGMho6BxCpDurZuFqPkFYWcvgmbFaQksCHEC4Nx3tBk5UJBAFArYnW7E3ADaR7UKUZNXzRoXADjcEyrW","instructionType":"PlaceMarketOrder"}]}"#,
        r#"{"fills":[{"marketSymbol":"SOL","baseQty":"-0.04","quoteQty":"2.4472","price":"61.18","timestamp":"2026-12-25T14:57:07Z","transactionSignature":"2ji4pnqWmGMho6BxCpDurZuFqPkFYWcvgmbFaQksCHEC4Nx3tBk5UJBAFArYnW7E3ADaR7UKUZNXzRoXADjcEyrW","instructionType":"PlaceMarketOrder"}],"symbol":"SOL","channel":"fills"}"#,
      ),
      (
        "trades",
        WsChannel::Trades,
        r#"{"channel":"trades","symbol":"SOL","trades":[{"slot":"485840088","slotIndex":50,"timestamp":"1798210973","symbol":"SOL","taker":"GdxfTLSsdSY37G6fZoYtdGDSfgFnbT2EmRpuePZxWShS","tradeSequenceNumber":"76616","side":"ask","baseLotsFilled":"6","quoteLotsFilled":"3007200","feeInQuoteLots":"0","baseAmount":0.006,"quoteAmount":3.0072,"numFills":1}]}"#,
        r#"{"trades":[{"slot":"485840088","slotIndex":50,"timestamp":"1798210973","symbol":"SOL","taker":"GdxfTLSsdSY37G6fZoYtdGDSfgFnbT2EmRpuePZxWShS","tradeSequenceNumber":"76616","side":"ask","baseLotsFilled":"6","quoteLotsFilled":"3007200","feeInQuoteLots":"0","baseAmount":0.006,"quoteAmount":3.0072,"numFills":1}],"symbol":"SOL","channel":"trades"}"#,
      ),
      (
        "candle",
        WsChannel::Candles,
        r#"{"channel":"candle","symbol":"SOL","timeframe":"1m","candle":{"time":1798210860,"open":61.1,"high":61.1,"low":61.08,"close":61.08,"markOpen":61.07,"markHigh":61.1,"markLow":61.05,"markClose":61.05,"volume":4.07,"volumeQuote":248.6766,"tradeCount":2}}"#,
        r#"{"candle":{"time":1798210860,"open":61.1,"high":61.1,"low":61.08,"close":61.08,"markOpen":61.07,"markHigh":61.1,"markLow":61.05,"markClose":61.05,"volume":4.07,"volumeQuote":248.6766,"tradeCount":2},"timeframe":"1m","symbol":"SOL","channel":"candle"}"#,
      ),
      (
        "market",
        WsChannel::Market,
        r#"{"channel":"market","symbol":"SOL","dayNtlVlm":3310292.58,"prevDayPx":61.15,"markPx":61.07,"midPx":61.095,"funding":0.0013,"openInterest":228655.12,"oraclePx":61.07}"#,
        r#"{"oraclePx":61.07,"openInterest":228655.12,"funding":0.0013,"midPx":61.095,"markPx":61.07,"prevDayPx":61.15,"dayNtlVlm":3310292.58,"symbol":"SOL","channel":"market"}"#,
      ),
      (
        "traderState",
        WsChannel::TraderState,
        &ts_ch_fast,
        &ts_ch_ooo,
      ),
      (
        "twap",
        WsChannel::Twap,
        r#"{"channel":"twap","authority":"GdxfTLSsdSY37G6fZoYtdGDSfgFnbT2EmRpuePZxWShS","traderPdaIndex":0,"slot":100,"accounts":[]}"#,
        r#"{"accounts":[],"slot":100,"traderPdaIndex":0,"authority":"GdxfTLSsdSY37G6fZoYtdGDSfgFnbT2EmRpuePZxWShS","channel":"twap"}"#,
      ),
      (
        "error",
        WsChannel::Error,
        r#"{"channel":"error","error":"bad sub","code":400,"subscription":{"channel":"allMids"}}"#,
        r#"{"subscription":{"channel":"allMids"},"code":400,"error":"bad sub","channel":"error"}"#,
      ),
    ];

    for (name, ch, fast, ooo) in server_cases {
      let msg_fast: WsServerMessage = serde_json::from_str(fast).unwrap();
      let msg_ooo: WsServerMessage = serde_json::from_str(ooo).unwrap();
      assert_eq!(msg_fast, msg_ooo);
      assert_eq!(msg_fast.channel_name(), name);
      assert_eq!(msg_fast.channel(), ch);
      let rt = serde_json::to_string(&msg_fast).unwrap();
      assert_eq!(
        serde_json::from_str::<WsServerMessage>(&rt).unwrap(),
        msg_fast
      );
    }

    let other_server = WsServerMessage::Other(Utf8Bytes::from_static("customFeed"));
    assert_eq!(other_server.channel_name(), "customFeed");
    assert_eq!(
      other_server.channel(),
      WsChannel::Other(Utf8Bytes::from_static("customFeed"))
    );
    assert_eq!(
      serde_json::to_string(&other_server).unwrap(),
      r#"{"channel":"customFeed"}"#
    );

    assert!(serde_json::from_str::<WsServerMessage>("123").is_err());
    assert!(serde_json::from_str::<WsServerMessage>("{}").is_err());
    assert!(serde_json::from_str::<WsServerMessage>(r#"{"error":"x"}"#).is_err());
    assert!(
      serde_json::from_str::<WsServerMessage>(
        r#"{"error":"x","channel":"error","channel":"error"}"#,
      )
      .is_err()
    );
  }

  #[test]
  fn live_mainnet_rest_rpc_and_ws_regression_fixtures() {
    // Sanitized offline regression fixtures covering real wire schemas verified against mainnet.

    // 1. Auth nonce (RFC 3339 expires_at) & ES256 JWKS.
    let nonce: AuthNonce = serde_json::from_str(
      r#"{"nonce_id":"nonce-00000000-0000-0000-0000-000000000001","message":"phoenix-wallet-login-v1","expires_at":"2026-12-25T15:04:46.159604690+00:00"}"#,
    )
    .unwrap();
    assert_eq!(
      nonce.expires_at(),
      Some("2026-12-25T15:04:46.159604690+00:00")
    );
    let jwks: JwksResponse = serde_json::from_str(
      r#"{"keys":[{"alg":"ES256","crv":"P-256","kid":"access-1","kty":"EC","use":"sig","x":"AAAA","y":"BBBB"}]}"#,
    )
    .unwrap();
    assert_eq!(jwks.keys()[0].y(), Some("BBBB"));

    // 2. Market stats history, latest list, candles_v2, trade fills, funding overview & rates, price history.
    let msl: MarketsStatsLatestResponse = serde_json::from_str(
      r#"{"markets":[{"symbol":"SOL","timestamp_ms":"1798210661000","mark_price":61.06,"oracle_price":61.06,"prev_day_mark_price":61.16,"open_interest":228655.22,"day_volume_usd":3312573.9,"day_volume_base":54049.3,"current_funding_rate":0.00131,"eight_hour_funding_rate":0.01048,"annualized_funding_rate":11.477,"circulating_supply":587296838.8,"market_cap":35860344978.5}]}"#,
    )
    .unwrap();
    assert_eq!(msl.markets().len(), 1);

    let msh: MarketStatsHistoryResponse = serde_json::from_str(
      r#"{"market_id":1,"symbol":"SOL","timeframe":null,"stats":[{"open_interest":228568.87,"total_maker_fees":24683.25,"total_taker_fees":314064.77,"mark_price":61.67,"spot_price":61.66,"timestamp":"2026-12-25T13:58:23Z","slot":485822182}]}"#,
    )
    .unwrap();
    assert_eq!(msh.stats().len(), 1);

    let ph: PriceHistoryResponse = serde_json::from_str(
      r#"{"market_id":1,"symbol":"SOL","timeframe":"1m","prices":[{"timestamp":"2026-12-25T13:58:23Z","mark_price":61.67,"sequence_number":1001,"exchange_spot_price":61.66}]}"#,
    )
    .unwrap();
    assert_eq!(ph.prices().len(), 1);

    let cv2: CandlesV2Response = serde_json::from_str(
      r#"{"symbol":"SOL","timeframe":"1h","from":1798124307000,"to":1798210707000,"bars":[{"time":1798124400000,"open":61.12,"high":62.25,"low":61.03,"close":61.47,"markOpen":61.07,"markHigh":62.26,"markLow":60.99,"markClose":61.4,"volume":2232.24,"volumeQuote":137761.7975,"tradeCount":302,"isFinal":true}],"page":{"hasMore":true,"nextCursor":"opaque-cursor"}}"#,
    )
    .unwrap();
    assert!(cv2.page().has_more());

    let fills_resp: TradeFillsResponse = serde_json::from_str(
      r#"{"data":[{"marketSymbol":"SOL","baseQty":"-0.04","quoteQty":"2.4472","price":"61.18","timestamp":"2026-12-25T14:57:07Z","transactionSignature":"2ji4pnqWmGMho6BxCpDurZuFqPkFYWcvgmbFaQksCHEC4Nx3tBk5UJBAFArYnW7E3ADaR7UKUZNXzRoXADjcEyrW","instructionType":"PlaceMarketOrder"}],"nextCursor":"cursor-1","hasMore":true}"#,
    )
    .unwrap();
    assert_eq!(fills_resp.data().len(), 1);

    let fo_all: FundingOverviewResponse = serde_json::from_str(
      r#"{"series":[{"marketId":1,"symbol":"SOL","points":[{"timestamp":1797606000,"fundingAmountPerUnit":"0.0007","markPrice":"55.58","fundingRate":"0.1259"}]}]}"#,
    )
    .unwrap();
    assert_eq!(fo_all.series().len(), 1);

    let fr_resp: FundingRatesResponse = serde_json::from_str(
      r#"{"marketId":1,"symbol":"SOL","rates":[{"timestamp":1798192800,"fundingRatePercentage":"0.001289"}]}"#,
    )
    .unwrap();
    assert_eq!(fr_resp.rates().len(), 1);

    // 3. Trader view, trader state snapshot, TWAP, positions + events + trades + series, PnL, history.
    let caps_view = r#"{"placeLimitOrder":{"immediate":false,"viaColdActivation":true},"placeMarketOrder":{"immediate":true},"riskIncreasingTrade":{"immediate":true},"riskReducingTrade":{"immediate":true},"depositCollateral":{"immediate":true},"withdrawCollateral":{"immediate":true}}"#;
    let ui_zero = r#"{"value":"0","decimals":6,"ui":0.0}"#;
    let trader_view: TraderView = serde_json::from_str(&format!(
      r#"{{"flags":62,"state":"cold","capabilities":{caps_view},"slot":485839100,"slotIndex":10,"traderKey":"2zskx2iyCvb6Stg7RBZkt1f6MrF4dpYtMG3yMvKwqtUZ","traderPdaIndex":0,"traderSubaccountIndex":0,"authority":"GdxfTLSsdSY37G6fZoYtdGDSfgFnbT2EmRpuePZxWShS","collateralBalance":{ui_zero},"spotCollaterals":[],"effectiveCollateral":{ui_zero},"effectiveCollateralForWithdrawals":{ui_zero},"withdrawableQuoteCollateral":{ui_zero},"lockedDepositRemaining":{ui_zero},"unrealizedPnl":{ui_zero},"discountedUnrealizedPnl":{ui_zero},"unsettledFundingOwed":{ui_zero},"accumulatedFunding":{ui_zero},"portfolioValue":{ui_zero},"maintenanceMargin":{ui_zero},"cancelMargin":{ui_zero},"initialMargin":{ui_zero},"initialMarginForWithdrawals":{ui_zero},"riskState":"healthy","riskTier":"safe","positions":[],"limitOrders":{{}},"makerFeeOverrideMultiplier":1.0,"takerFeeOverrideMultiplier":0.0,"maxPositions":16,"lastDepositSlot":485786828,"isInActiveTraders":true,"numMarketsWithSplines":0}}"#
    ))
    .unwrap();
    assert_eq!(trader_view.state(), TraderActivityState::Cold);
    assert_eq!(trader_view.risk_state(), RiskState::Healthy);
    assert_eq!(trader_view.risk_tier(), RiskTier::Safe);

    let ts_resp: TraderStateSnapshotResponse = serde_json::from_str(&format!(
      r#"{{"authority":"GdxfTLSsdSY37G6fZoYtdGDSfgFnbT2EmRpuePZxWShS","traderPdaIndex":0,"slot":485839100,"slotIndex":10,"snapshot":{{"version":1,"capabilities":{{"flags":62,"state":"cold","capabilities":{caps_view}}},"makerFeeOverrideMultiplier":1.0,"takerFeeOverrideMultiplier":0.0,"subaccounts":[]}}}}"#
    ))
    .unwrap();
    assert_eq!(ts_resp.slot(), SlotU64::new(485_839_100));

    let twap_snap: TwapSnapshot = serde_json::from_str(
      r#"{"authority":"GdxfTLSsdSY37G6fZoYtdGDSfgFnbT2EmRpuePZxWShS","traderPdaIndex":0,"slot":485839125,"accounts":[]}"#,
    )
    .unwrap();
    assert!(twap_snap.accounts().is_empty());

    let pos_json = r#"{"positionId":"9464-485839319-222-8","userPubkey":"GdxfTLSsdSY37G6fZoYtdGDSfgFnbT2EmRpuePZxWShS","traderPdaIndex":0,"subaccountIndex":2,"marketSymbol":"PONS","side":"long","status":"open","openedAt":"2026-12-25T15:00:06Z","closedAt":null,"openKey":{"slot":485839319,"slotIndex":222,"eventIndex":8},"closeKey":null,"tradesCursor":null,"closeReason":null,"reversedFrom":"9464-485838584-345-6","reversedInto":null,"entrySize":"20","avgEntryPrice":"0.13595","exitSize":"0","avgExitPrice":null,"peakSize":"20","realizedPnl":"0","fundingPayment":"0","fees":"0","netPnl":"0","complete":true}"#;
    let pos: Position = serde_json::from_str(pos_json).unwrap();
    assert_eq!(pos.status(), PositionStatus::Open);
    let pos_list: PositionListResponse = serde_json::from_str(&format!(
      r#"{{"data":[{pos_json}],"nextCursor":"c","hasMore":true}}"#
    ))
    .unwrap();
    assert_eq!(pos_list.data().len(), 1);

    let pos_events: PositionEventsResponse = serde_json::from_str(
      r#"{"data":[{"eventId":"9464-485839319-222-8/485839319-222-8","kind":"open","timestamp":"2026-12-25T15:00:06Z","slot":485839319,"instructionType":"PlaceMarketOrder","sizeBefore":"0","sizeAfter":"20","tradeSize":"20","price":"0.13595","realizedPnl":"0","fundingPayment":"0","liquidated":false,"tpsl":null}],"hasMore":false}"#,
    )
    .unwrap();
    assert_eq!(pos_events.data()[0].kind(), PositionEventKind::Open);

    let pos_trades: PositionTradesResponse = serde_json::from_str(
      r#"{"data":[{"slot":485839319,"slotIndex":222,"eventIndex":8,"timestamp":"2026-12-25T15:00:06Z","instructionType":"PlaceMarketOrder","action":"open","tradeType":"market","liquidity":"taker","tpsl":null,"size":"20","price":"0.13595","value":"2.719","realizedPnl":"0","fees":"0","sizeAfter":"20","funding":"0"}],"hasMore":false}"#,
    )
    .unwrap();
    assert_eq!(pos_trades.data()[0].action(), PositionTradeAction::Open);
    assert_eq!(pos_trades.data()[0].trade_type(), TradeType::Market);
    assert_eq!(pos_trades.data()[0].liquidity(), LiquidityRole::Taker);

    let pos_series: PositionSeries = serde_json::from_str(
      r#"{"positionId":"9464-485839319-222-8","resolution":"1h","points":[{"timestamp":"2026-12-25T15:00:06Z","size":"20","avgEntryPrice":"0.13595","markPrice":"0.13586","unrealizedPnl":"-0.0017999999999998018","realizedPnl":"0","fundingPayment":"0","fees":"0","liquidationPrice":"0.06451913999999996","takeProfitPrice":null,"stopLossPrice":null}]}"#,
    )
    .unwrap();
    assert_eq!(pos_series.resolution(), PositionSeriesResolution::H1);
    assert_eq!(pos_series.points().len(), 1);

    let mpnl: ThinVec<MarketPnl> = serde_json::from_str(
      r#"[{"marketId":1,"symbol":"SOL","tickSize":100,"baseDecimals":2,"points":[{"timestamp":1797613200,"startTime":1797609600,"endTime":1797613199,"realizedPnl":-456.0,"cumulativePnl":10122792.0,"cumulativeFundingPayment":-205446.63,"totalTakerFee":0.0,"cumulativeTakerFee":3694010.08,"unrealizedPnl":-60.0,"baseLots":5,"virtualQuoteLots":-2849000,"markPrice":5686}]}]"#,
    )
    .unwrap();
    assert_eq!(mpnl[0].points().len(), 1);

    let pv: ThinVec<PortfolioValuePoint> = serde_json::from_str(
      r#"[{"timestamp":1797609600,"startTime":1797606000,"endTime":1797609599,"value":88.491371,"positions":null,"spotCollaterals":null}]"#,
    )
    .unwrap();
    assert_eq!(pv[0].value().to_string(), "88.491371");

    let liq_hist: LiquidationHistoryResponse = serde_json::from_str(
      r#"{"data":[{"kind":"market_order","type":"market","ixName":"LiquidateViaMarketOrder","role":"liquidatee","slot":484754212,"slotIndex":196,"eventIndex":8,"timestamp":1797975981,"signature":"2ji4pnqWmGMho6BxCpDurZuFqPkFYWcvgmbFaQksCHEC4Nx3tBk5UJBAFArYnW7E3ADaR7UKUZNXzRoXADjcEyrW","symbol":"ANSEM","market":"ANSEM","subaccountIndex":19,"liquidatee":"2zskx2iyCvb6Stg7RBZkt1f6MrF4dpYtMG3yMvKwqtUZ","liquidator":"GdxfTLSsdSY37G6fZoYtdGDSfgFnbT2EmRpuePZxWShS","side":"LONG","size":"2","price":"0.02007","positionClosed":true,"baseLotsFilled":"2","quoteLotsFilled":"40580"}],"prevCursor":"p","nextCursor":"n","hasMore":true}"#,
    )
    .unwrap();
    assert_eq!(liq_hist.data().len(), 1);

    let fh: FundingHistoryResponse = serde_json::from_str(
      r#"{"events":[{"timestamp":"2026-12-25T14:00:00Z","symbol":"USDCAD","subaccountIndex":0,"fundingPayment":"-0.000015","fundingRatePercentage":"-0.000696","positionSize":"-1.5","positionSide":"Short"}],"prevCursor":"p","nextCursor":"n","hasMore":true}"#,
    )
    .unwrap();
    assert_eq!(fh.events().len(), 1);
    let _first_fh: &FundingHistoryEntry = &fh.events()[0];

    let fhourly: FundingHourlyHistoryResponse = serde_json::from_str(
      r#"{"events":[{"timestamp":1798207200,"symbol":"USDCAD","fundingPayment":"-0.000015","fundingRatePercentage":"-0.000696","positionSize":"-1.5","positionSide":"Short"}],"hasMore":false}"#,
    )
    .unwrap();
    assert_eq!(fhourly.events().len(), 1);

    let ch_v2: CollateralHistoryV2Response = serde_json::from_str(
      r#"{"data":[{"slot":485839298,"slotIndex":263,"eventIndex":191,"traderPdaIndex":0,"traderSubaccountIndex":0,"assetIndex":4294967295,"symbol":"USDC","category":"transfer","amount":61683,"valueUsd":null,"balanceAfter":75393424,"excess":0,"signature":"2pyN5ALGLwgC6gpW9fiLMF7LvvsHY7rbbDZ62HH49DY6fNcbpcdcuJDfcBzkmq8KdgDvPBW1yfQoQG2qg5u257GM","timestamp":"2026-12-25T15:00:02Z"}],"nextCursor":"n","prevCursor":"p","hasMore":true}"#,
    )
    .unwrap();
    assert_eq!(ch_v2.data().len(), 1);

    let th: TradeHistoryResponse = serde_json::from_str(
      r#"{"data":[{"userId":11,"traderId":4,"traderPdaIndex":0,"subaccountIndex":0,"marketSymbol":"GOOGL","signature":"2pyN5ALGLwgC6gpW9fiLMF7LvvsHY7rbbDZ62HH49DY6fNcbpcdcuJDfcBzkmq8KdgDvPBW1yfQoQG2qg5u257GM","fillId":"fe4663d1-bbca-3b03-9f42-b4c579f299d9","parentTwapId":null,"timestamp":"2026-12-25T15:00:15Z","slot":485839358,"slotIndex":198,"eventIndex":4,"instructionIndex":0,"instructionType":"PlaceMarketOrder","baseLotsBefore":"0.001","baseLotsAfter":"-0.014","baseLotsDelta":"-0.015","virtualQuoteLotsBefore":"-0.29014","virtualQuoteLotsAfter":"4.05902","virtualQuoteLotsDelta":"4.34916","price":"289.93","realizedPnl":"-0.00021","fees":"0","liquidity":"taker","orderSequenceNumber":null,"splineSequenceNumber":null,"tradeType":"market"}],"hasMore":false}"#,
    )
    .unwrap();
    assert_eq!(th.data().len(), 1);

    // 4. Solana Mainnet JSON-RPC live regression fixtures (status.Ok + all simulateTransaction fields).
    let sig_resp: JsonRpcResponse<RpcContextValue<ThinVec<Option<SignatureStatus>>>> =
      serde_json::from_str(
        r#"{"jsonrpc":"2.0","result":{"context":{"apiVersion":"4.5.1","slot":485839011},"value":[{"confirmationStatus":"finalized","confirmations":null,"err":null,"slot":485838490,"status":{"Ok":null}}]},"id":8}"#,
      )
      .unwrap();
    assert!(
      sig_resp.into_result().unwrap().value()[0]
        .as_ref()
        .unwrap()
        .is_ok()
    );

    let sim_resp: JsonRpcResponse<RpcContextValue<SimulateTransactionResult>> =
      serde_json::from_str(
        r#"{"jsonrpc":"2.0","result":{"context":{"apiVersion":"4.5.1","slot":485840335},"value":{"accounts":null,"err":"InvalidAccountForFee","fee":null,"innerInstructions":null,"loadedAccountsDataSize":0,"loadedAddresses":{"readonly":[],"writable":[]},"logs":[],"postBalances":[1],"postTokenBalances":[],"preBalances":[1],"preTokenBalances":[],"replacementBlockhash":{"blockhash":"EEgmP57LLsTXBTeCyu6tE61P4BFZfYQfyC8P7Kmf9xP1","lastValidBlockHeight":463840758},"returnData":null,"unitsConsumed":0}},"id":42}"#,
      )
      .unwrap();
    let sim = sim_resp.into_result().unwrap();
    assert!(!sim.value().is_ok());
    assert_eq!(sim.value().loaded_accounts_data_size(), Some(0));

    // 5. Live WS trades ack with `marketSymbol`, traderState delta, and spotCollateralStats events.
    let trades_ack: WsServerMessage = serde_json::from_str(
      r#"{"channel":"subscriptionStatus","status":"subscribed","subscription":{"channel":"trades","marketSymbol":"SOL"},"clientId":"cid-1"}"#,
    )
    .unwrap();
    assert!(trades_ack.is_subscription_status());

    let ts_delta: WsServerMessage = serde_json::from_str(
      r#"{"channel":"traderState","authority":"GdxfTLSsdSY37G6fZoYtdGDSfgFnbT2EmRpuePZxWShS","traderPdaIndex":0,"slot":485839702,"slotIndex":292,"messageType":"delta","deltas":[{"subaccountIndex":0,"sequence":1,"collateral":"75366767","spotCollaterals":[{"assetIndex":4294901760,"symbol":"SOL","balance":"0","decimals":9,"maxBalance":"1000000000000"}],"lockedDeposit":{"lockedQuoteLots":"0","consumedQuoteLots":"0"},"cooldownStatus":{"lastDepositSlot":485786828,"cooldownPeriodInSlots":0},"positions":[{"symbol":"ARB","change":"updated","position":{"positionSequenceNumber":"23","basePositionLots":"-6","entryPriceTicks":"10685","entryPriceUsd":"0.10685","virtualQuotePositionLots":"641100","unsettledFundingQuoteLots":"0","accumulatedFundingQuoteLots":"0"}}],"tradeHistory":[{"signature":"2pyN5ALGLwgC6gpW9fiLMF7LvvsHY7rbbDZ62HH49DY6fNcbpcdcuJDfcBzkmq8KdgDvPBW1yfQoQG2qg5u257GM","fillId":"b66e1747-d7ef-3401-99e0-5069126baea9","timestamp":1798210890,"slot":485839702,"slotIndex":188,"instructionIndex":0,"eventIndex":3,"market":"ARB","instructionType":"PlaceMarketOrder","tradeType":"market","baseQtyBefore":"38","baseQtyAfter":"-6","size":"44","liquidity":"taker","price":"0.10685","fee":"0","realizedPnl":"0.01"}]}]}"#,
    )
    .unwrap();
    let rt_delta = serde_json::to_string(&ts_delta).unwrap();
    assert_eq!(
      serde_json::from_str::<WsServerMessage>(&rt_delta).unwrap(),
      ts_delta
    );

    let spot_ev: SpotCollateralStatsEvent = serde_json::from_str(
      r#"{"kind":"paramsChanged","assetIndex":4294836225,"symbol":"JitoSOL","slot":382910445,"slotIndex":12,"changes":[{"field":"maxGlobalBalance","before":"5000000000000","after":"10000000000000"},{"field":"isActive","before":false,"after":true}]}"#,
    )
    .unwrap();
    let rt_spot_ev = serde_json::to_string(&spot_ev).unwrap();
    assert_eq!(
      serde_json::from_str::<SpotCollateralStatsEvent>(&rt_spot_ev).unwrap(),
      spot_ev
    );

    // Exercise ExchangeMarketParameterUpdate, ExchangeDeltaOp, SpotCollateralParamChange, & new closed enums.
    let p_upd: ExchangeMarketParameterUpdate = serde_json::from_str(
      r#"{"kind":"openInterestCapUpdated","previousBaseLots":"1000","newBaseLots":"2000"}"#,
    )
    .unwrap();
    assert_eq!(
      serde_json::from_str::<ExchangeMarketParameterUpdate>(
        &serde_json::to_string(&p_upd).unwrap()
      )
      .unwrap(),
      p_upd
    );
    let d_op: ExchangeDeltaOp =
      serde_json::from_str(r#"{"kind":"marketDeleted","symbol":"SOL","assetId":0}"#).unwrap();
    assert_eq!(
      serde_json::from_str::<ExchangeDeltaOp>(&serde_json::to_string(&d_op).unwrap()).unwrap(),
      d_op
    );
    let pc: SpotCollateralParamChange =
      serde_json::from_str(r#"{"field":"staleThresholdSlots","before":"50","after":"100"}"#)
        .unwrap();
    assert_eq!(
      serde_json::from_str::<SpotCollateralParamChange>(&serde_json::to_string(&pc).unwrap())
        .unwrap(),
      pc
    );
    assert_eq!(EarningsTime::Bmo.as_str(), "bmo");
    assert_eq!(EarningsTime::Amc.as_str(), "amc");
    assert_eq!(PnlResolution::Month1.as_str(), "1M");
    assert_eq!(ValidationRule::Forbid.as_str(), "forbid");
    assert_eq!(PositionCloseReason::Reversed.as_str(), "reversed");
    assert_eq!(ExchangeSnapshotReason::Snapshot.as_str(), "snapshot");
    assert_eq!(TraderStateMessageType::Delta.as_str(), "delta");
    assert_eq!(TraderStateRowChangeKind::Closed.as_str(), "closed");
    assert_eq!(CandleTimeframe::S1.as_str(), "1s");
    assert_eq!(CandleTimeframe::S5.as_str(), "5s");
    assert_eq!(WsChannel::from("candle"), WsChannel::Candles);
  }
}
