// `packvec::Utf8Bytes` has immutable `Eq`/`Ord`/`Hash`; its internal `UnsafeCell` is layout-only.
#![allow(clippy::mutable_key_type)]

use core::{mem::size_of, str::FromStr, time::Duration};
use std::string::ToString;

use crate::{
  AccountEncoding, AccountMeta, AssetId, Base58Error, BaseLots, Bps, CandleTimeframe,
  ClientOrderId, CollateralAssetIndex, Commitment, CompiledInstruction, ConditionalOrderHeader,
  ConditionalOrderKind, Decimal, EmberInstructionKind, EmberVaultState, EscrowHeader,
  ExchangeMessageType, FlickerInstructionKind, FlickerTwapAccount, FlightAccountKind,
  FlightBuilderState, FlightGlobalState, FlightInstructionKind, GlobalConfiguration,
  HawkeyeInstructionKind, Instruction, MarginMode, MarketHeader, OnChainPosition,
  OrderSequenceNumber, OrderbookHeader, PROD_REST_URL, PROD_WS_URL, PermissionAccount,
  PerpAssetMap, PerpAssetMapEntry, PhoenixAccountKind, PhoenixInstructionKind, PositionSide,
  ProgramIds, Pubkey, QuoteAtoms, RestingOrder, SelfTradeBehavior, Side, Signature, SignedBaseLots,
  SignedQuoteAtoms, SlotU64, SplineCollectionHeader, StopLossesHeader, StringSequenceNumber,
  StringSlotU64, StringTimestampMs, SubaccountIndex, ThinVec, Ticks, TimeInForce, TimestampMs,
  TimestampSec, TraderAccount, TraderPdaIndex, TriggerPriceKind, UiValue, Utf8Bytes,
  WsClientAction, WsEncoding, WsSubscriptionStatusKind,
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
}

#[cfg(any(feature = "std", feature = "alloc"))]
mod alloc_tests {
  #[cfg(target_has_atomic = "ptr")]
  use std::{borrow::Cow, boxed::Box};
  use std::{format, string::String};

  use super::*;
  use crate::{
    ApiError, ApiErrorCode, AssetClass, AssetSymbol, CalendarSessionKind, ClientId,
    CollateralEventKind, MarketStatus, MarketSymbol, NonceId, OrderStatus, OrderType, RunningState,
    WsChannel,
    rest::auth::{PrivyLoginRequest, RefreshTokenRequest},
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
}

#[cfg(all(feature = "serde", any(feature = "std", feature = "alloc")))]
mod serde_full_tests {
  use std::{boxed::Box, format};

  use serde::Deserialize;

  use super::*;
  use crate::{
    AssetClass, AssetSymbol, MarketStatus, MarketSymbol, RunningState, WsChannel,
    rest::{
      auth::{AuthNonce, AuthSession, JwksResponse, WalletLoginRequest},
      companion::{
        EmberVaultDepositRequest, EmberVaultPosition, EmberVaultSummary, EmberVaultWithdrawRequest,
        FlickerTwapConfig, FlickerTwapStatus, FlightBuilderConfig, FlightBuilderStateSummary,
        FlightEscrowSummary, HawkeyeBboView, HawkeyeLiquidationView, HawkeyeMarginView,
        HawkeyeOrderQuote,
      },
      exchange::{
        CollateralAssetsResponse, ExchangeKeys, ExchangeSnapshot, ExchangeStatus, MarketCalendar,
        MarketInfo,
      },
      ix::{
        AttachedConditionalSpec, BuildRegisterIxsRequest, BuildTxResponse,
        CancelConditionalOrderRequest, CollateralSwapRequest, InviteCheckResponse,
        PlaceIsolatedLimitOrderRequest, PlaceIsolatedLimitOrderWithConditionalsRequest,
        PlaceIsolatedMarketOrderRequest, PlaceStopLossOrderRequest, ReferralActivationPermission,
      },
      market::{
        Candle, FundingOverview, FundingRatePoint, MarkPriceSnapshot, MarketStatsLatest,
        OrderbookLevel, OrderbookSnapshot, TradeFill,
      },
      trader::{
        CollateralHistoryEntry, CollateralTotals, LiquidationRecord, NotificationsAckRequest,
        OrderHistoryV2, PnlSummary, TraderCapabilities, TraderState,
      },
    },
    rpc::{
      AccountInfoResult, EncodedAccountData, JsonRpcId, JsonRpcRequest, JsonRpcResponse,
      LatestBlockhash, RpcContextValue, SendTransactionConfig, SignatureStatus,
      SimulateTransactionResult,
    },
    ws::{
      WsCandlesSubscription, WsClientMessage, WsExchangeMessage, WsExchangeSubscription,
      WsL2BookSubscription, WsServerMessage, WsSubscription, WsTraderSubscription,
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
    let keys_json = r#"{
      "globalConfiguration": "2zskx2iyCvb6Stg7RBZkt1f6MrF4dpYtMG3yMvKwqtUZ",
      "canonicalMint": "EPjFWdd5AufqSSqeM2qN1xzybapC8G4wEGGkZwyTDt1v",
      "globalVault": "PhUsd11YkbjSaWjFncfAAmatntsjx3MgDR9B6g1ks3A",
      "perpAssetMap": "EtrnLzgbS7nMMy5fbD42kXiUzGg8XQzJ972Xtk1cjWih",
      "globalTraderIndex": ["GdxfTLSsdSY37G6fZoYtdGDSfgFnbT2EmRpuePZxWShS"],
      "activeTraderBuffer": ["F1ightu9cujFYo34k9CabifLrJT8qzfDVM2Q7BqhJn2W"],
      "withdrawQueue": "EMBERpYNE6ehWmXymZZS2skiFmCa9V5dp14e1iduM5qy"
    }"#;
    let keys: ExchangeKeys = serde_json::from_str(keys_json).unwrap();
    assert_eq!(keys.global_configuration(), ProgramIds::PROD_GLOBAL_CONFIG);
    assert_eq!(keys.canonical_mint(), ProgramIds::CANONICAL_USDC_MINT);
    assert_eq!(keys.global_trader_index().len(), 1);

    // Live-verified GET /v1/collateral/assets (quoted string slot + sentinel asset indices)
    let collateral_json = r#"{
      "slot": "480290723",
      "assets": [
        {
          "assetIndex": 4294967295,
          "symbol": "USDC",
          "mint": "EPjFWdd5AufqSSqeM2qN1xzybapC8G4wEGGkZwyTDt1v",
          "decimals": 6,
          "collateralWeight": "1.0",
          "priceUsd": 1.0,
          "depositsEnabled": true,
          "withdrawalsEnabled": true
        },
        {
          "assetIndex": 4294901760,
          "symbol": "SOL",
          "mint": "11111111111111111111111111111111",
          "decimals": 9,
          "collateralWeight": 0.9,
          "priceUsd": 179.67000000000002
        }
      ]
    }"#;
    let collateral: CollateralAssetsResponse = serde_json::from_str(collateral_json).unwrap();
    assert_eq!(collateral.slot(), StringSlotU64::new(480_290_723));
    assert_eq!(collateral.assets().len(), 2);
    assert!(collateral.assets()[0].asset_index().is_usdc());
    assert!(collateral.assets()[1].asset_index().is_native_sol());
    assert_eq!(collateral.assets()[1].symbol(), "SOL");

    // Live-verified GET /v1/view/exchange/markets (crypto + equity + commodity + pre-IPO null assetClass)
    let markets_json = r#"[
      {
        "symbol": "SOL",
        "assetId": 1,
        "marketPubkey": "EtrnLzgbS7nMMy5fbD42kXiUzGg8XQzJ972Xtk1cjWih",
        "splinePubkey": "RiSeVw3ZjNfsaXPRb4mgaqYaEEt41pNNJoDvVh7pgQj",
        "status": "active",
        "tickSize": 0.01,
        "baseLotsDecimals": 2,
        "leverageTiers": [{"maxNotional": 1000000, "maxLeverage": 50}],
        "riskFactors": {"initialMarginFraction": 0.02, "maintenanceMarginFraction": 0.01},
        "metadata": {"assetClass": "crypto", "tokensXyzAssetId": null},
        "slot": 480290759
      },
      {
        "symbol": "NVDA",
        "assetId": 58,
        "marketPubkey": "phDEVv4w6BcfkLrLNeXr8HhhgQxnxziVGXpGPcaadMf",
        "status": "active",
        "tickSize": 0.01,
        "baseLotsDecimals": 3,
        "afterHoursRadius": {"value": "500", "decimals": 4, "ui": 0.05},
        "metadata": {"assetClass": "equities", "displayName": "NVIDIA", "tokensXyzAssetId": null},
        "earningsDatesV2": [{"date": "2026-11-18", "timing": "afterClose"}]
      },
      {
        "symbol": "GOLD",
        "assetId": 110,
        "marketPubkey": "EMBERpYNE6ehWmXymZZS2skiFmCa9V5dp14e1iduM5qy",
        "status": "active",
        "tickSize": 0.1,
        "baseLotsDecimals": 3,
        "metadata": {"assetClass": "commodities"},
        "commodityMetadata": {"unit": "oz", "referenceExchange": "COMEX", "referenceTicker": "GC"}
      },
      {
        "symbol": "SPCX",
        "assetId": 116,
        "marketPubkey": "FLickryJ5sBSyBRj7sSzMnsP93jvPxEqNKjvG49q9CEU",
        "status": "active",
        "tickSize": 0.05,
        "baseLotsDecimals": 2,
        "metadata": {"assetClass": null, "isPreIpo": true}
      }
    ]"#;
    let markets: ThinVec<MarketInfo> = serde_json::from_str(markets_json).unwrap();
    assert_eq!(markets.len(), 4);
    assert_eq!(markets[0].status(), &MarketStatus::Active);
    assert_eq!(
      markets[0].metadata().unwrap().asset_class(),
      Some(&AssetClass::Crypto)
    );
    assert_eq!(markets[1].after_hours_radius().unwrap().decimals(), 4);
    assert_eq!(markets[1].earnings_dates_v2().len(), 1);
    assert_eq!(markets[2].commodity_metadata().unwrap().unit(), Some("oz"));
    assert_eq!(markets[3].metadata().unwrap().asset_class(), None);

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
      "mark_price": 179.67000000000002,
      "index_price": 179.65,
      "last_price": 179.67,
      "funding_rate": 0.000125,
      "open_interest": 45000000.5,
      "volume_24h": 120000000.0,
      "timestamp_ms": "1797011106000"
    }"#;
    let stats: MarketStatsLatest = serde_json::from_str(stats_json).unwrap();
    assert_eq!(stats.symbol(), "SOL");
    assert_eq!(
      stats.timestamp_ms(),
      StringTimestampMs::new(1_797_011_106_000)
    );
    assert_eq!(stats.mark_price().to_string(), "179.67000000000002");

    // Calendar, Candle, Fill, Funding, MarkPrice, ExchangeSnapshot
    let cal: MarketCalendar = serde_json::from_str(
      r#"{"id":"us_equities","currentSession":"afterHours","isOpen":true,"afterHoursRadius":{"value":500,"decimals":4,"ui":0.05}}"#,
    )
    .unwrap();
    assert!(cal.is_open());

    let candle: Candle = serde_json::from_str(
      r#"{"timestamp":1797011100,"open":179.5,"high":180.1,"low":179.2,"close":179.9,"volume":1234.5,"timeframe":"1m"}"#,
    )
    .unwrap();
    assert_eq!(candle.timeframe(), Some(CandleTimeframe::M1));

    let fill: TradeFill = serde_json::from_str(
      r#"{"symbol":"SOL","side":"bid","price":179.67,"size":5.5,"slot":480290759,"isSpline":true}"#,
    )
    .unwrap();
    assert_eq!(fill.is_spline(), Some(true));

    let funding: FundingOverview = serde_json::from_str(
      r#"{"symbol":"SOL","fundingRate":0.0001,"predictedFundingRate":0.00012,"nextFundingTime":1797014400}"#,
    )
    .unwrap();
    assert_eq!(funding.symbol(), "SOL");

    let funding_pt: FundingRatePoint =
      serde_json::from_str(r#"{"symbol":"SOL","fundingRate":0.0001,"timestamp":1797010800}"#)
        .unwrap();
    assert_eq!(funding_pt.timestamp(), TimestampSec::new(1_797_010_800));

    let mark: MarkPriceSnapshot = serde_json::from_str(
      r#"{"symbol":"SOL","markPrice":179.67,"indexPrice":179.65,"slot":480290759,"timestamp":1797011100}"#,
    )
    .unwrap();
    assert_eq!(mark.mark_price().to_string(), "179.67");

    let snap: ExchangeSnapshot = serde_json::from_str(&format!(
      r#"{{"slot":480290759,"status":{status_json},"markets":{markets_json}}}"#
    ))
    .unwrap();
    assert_eq!(snap.markets().len(), 4);
  }

  #[test]
  fn rest_trader_ix_auth_and_companion_round_trips() {
    let trader_json = r#"{
      "authority": "GdxfTLSsdSY37G6fZoYtdGDSfgFnbT2EmRpuePZxWShS",
      "traderPubkey": "2zskx2iyCvb6Stg7RBZkt1f6MrF4dpYtMG3yMvKwqtUZ",
      "traderPdaIndex": 0,
      "slot": 480290759,
      "equity": 25000.5,
      "collateralBalance": 24000.0,
      "freeCollateral": 18500.25,
      "positions": [{
        "symbol": "SOL",
        "side": "long",
        "marginMode": "cross",
        "size": 100.0,
        "entryPrice": 170.0,
        "unrealizedPnl": 967.0
      }],
      "conditionalOrders": [{
        "orderSequenceNumber": 99,
        "symbol": "SOL",
        "kind": "takeProfit",
        "side": "ask",
        "triggerPriceKind": "mark",
        "triggerPrice": 200.0,
        "status": "open",
        "isAttached": true
      }],
      "stopLosses": [{
        "symbol": "SOL",
        "orderSequenceNumber": 100,
        "side": "ask",
        "triggerPrice": 160.0,
        "status": "open"
      }]
    }"#;
    let state: TraderState = serde_json::from_str(trader_json).unwrap();
    assert_eq!(state.positions().len(), 1);
    assert_eq!(state.conditional_orders().len(), 1);
    assert_eq!(state.stop_losses().len(), 1);

    let caps: TraderCapabilities = serde_json::from_str(
      r#"{"authority":"GdxfTLSsdSY37G6fZoYtdGDSfgFnbT2EmRpuePZxWShS","registered":true,"canTrade":true,"canWithdraw":true,"isolatedSubaccountsEnabled":true}"#,
    )
    .unwrap();
    assert!(caps.registered());

    let hist: OrderHistoryV2 = serde_json::from_str(
      r#"{"orders":[{"symbol":"SOL","orderSequenceNumber":42,"clientOrderId":"18446744073709551616","side":"bid","orderType":"limit","status":"filled","price":175.0,"size":10.0,"filledSize":10.0,"createdAt":1797011100000}],"pagination":{"nextCursor":"cursor-2","hasMore":true}}"#,
    )
    .unwrap();
    assert_eq!(hist.orders().len(), 1);
    assert_eq!(
      hist.orders()[0].client_order_id(),
      Some(ClientOrderId::new(18_446_744_073_709_551_616))
    );

    let coll_entry: CollateralHistoryEntry = serde_json::from_str(
      r#"{"kind":"deposit","asset":"USDC","assetIndex":4294967295,"amount":5000.0,"timestamp":1797011100000}"#,
    )
    .unwrap();
    assert!(coll_entry.asset_index().unwrap().is_usdc());

    let totals: CollateralTotals = serde_json::from_str(
      r#"{"totalDeposits":10000.0,"totalWithdrawals":2000.0,"netDeposits":8000.0}"#,
    )
    .unwrap();
    assert_eq!(totals.net_deposits(), Decimal::from(8000_u32));

    let liq: LiquidationRecord = serde_json::from_str(
      r#"{"symbol":"SOL","side":"long","size":50.0,"price":150.0,"fee":75.0,"slot":480290759,"timestamp":1797011100000}"#,
    )
    .unwrap();
    assert_eq!(liq.side(), PositionSide::Long);

    let pnl: PnlSummary =
      serde_json::from_str(r#"{"realizedPnl":1200.5,"unrealizedPnl":300.25,"totalPnl":1500.75}"#)
        .unwrap();
    assert_eq!(pnl.total_pnl().to_string(), "1500.75");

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
      r#"{"wallet":"GdxfTLSsdSY37G6fZoYtdGDSfgFnbT2EmRpuePZxWShS","invited":true}"#,
    )
    .unwrap();
    assert!(invite.invited());

    let ref_perm: ReferralActivationPermission =
      serde_json::from_str(r#"{"allowed":true}"#).unwrap();
    assert!(ref_perm.allowed());

    // /v1/auth/* round-trips + AuthSession Debug redaction
    let nonce: AuthNonce = serde_json::from_str(
      r#"{"nonce_id":"n-1","message":"Sign in to Phoenix","expires_at":1797012000}"#,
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

    let ex_delta = r#"{"channel":"exchange","messageType":"delta","sequenceNumber":"101","slot":480290760,"slotIndex":3,"market":"SOL","bids":[[179.7,5.0]]}"#;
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
}
