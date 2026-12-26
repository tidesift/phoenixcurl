//! Minimal Solana JSON-RPC 2.0 request and response envelopes (`getAccountInfo`,
//! `getMultipleAccounts`, `getLatestBlockhash`, `simulateTransaction`, `sendTransaction`,
//! `getSignatureStatuses`).

use core::{fmt, str::FromStr};

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};
use vitrina::View;

use crate::{
  ThinVec, Utf8Bytes,
  decimal::SlotU64,
  enums::{AccountEncoding, Commitment},
  error::JsonRpcError,
  solana::Pubkey,
};

/// Solana JSON-RPC 2.0 request / response correlation identifier (`u64`).
///
/// Serializes canonically as an unsigned JSON integer and deserializes both JSON unsigned integers
/// and decimal numeric strings.
#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Default, View)]
#[view(view = copy, skip)]
#[repr(transparent)]
pub struct JsonRpcId(u64);

impl JsonRpcId {
  /// Creates a [`JsonRpcId`] from a raw `u64`.
  #[inline]
  pub const fn new(id: u64) -> Self {
    Self(id)
  }

  /// Returns the raw numeric JSON-RPC request ID.
  #[inline]
  pub const fn get(self) -> u64 {
    self.0
  }
}

impl From<u64> for JsonRpcId {
  #[inline]
  fn from(id: u64) -> Self {
    Self(id)
  }
}

impl From<JsonRpcId> for u64 {
  #[inline]
  fn from(id: JsonRpcId) -> Self {
    id.0
  }
}

impl fmt::Display for JsonRpcId {
  #[inline]
  fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
    fmt::Display::fmt(&self.0, f)
  }
}

impl FromStr for JsonRpcId {
  type Err = core::num::ParseIntError;

  #[inline]
  fn from_str(s: &str) -> Result<Self, core::num::ParseIntError> {
    s.parse::<u64>().map(Self)
  }
}

#[cfg(feature = "serde")]
const _: () = {
  use serde::{
    Deserializer, Serializer,
    de::{Error as DeError, Visitor},
  };

  impl Serialize for JsonRpcId {
    #[inline]
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
      serializer.serialize_u64(self.0)
    }
  }

  impl<'de> Deserialize<'de> for JsonRpcId {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
      struct RpcIdVisitor;

      impl Visitor<'_> for RpcIdVisitor {
        type Value = JsonRpcId;

        fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
          formatter.write_str("a u64 JSON-RPC id or decimal numeric string")
        }

        fn visit_u64<E: DeError>(self, value: u64) -> Result<Self::Value, E> {
          Ok(JsonRpcId(value))
        }

        fn visit_i64<E: DeError>(self, value: i64) -> Result<Self::Value, E> {
          u64::try_from(value)
            .map(JsonRpcId)
            .map_err(|_| E::custom(format_args!("negative JSON-RPC id `{value}`")))
        }

        fn visit_str<E: DeError>(self, value: &str) -> Result<Self::Value, E> {
          value
            .parse::<u64>()
            .map(JsonRpcId)
            .map_err(|_| E::custom(format_args!("invalid numeric JSON-RPC id string `{value}`")))
        }
      }

      deserializer.deserialize_any(RpcIdVisitor)
    }
  }
};

/// Solana JSON-RPC 2.0 request envelope (`{"jsonrpc":"2.0","id":...,"method":...,"params"?:...}`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(bound(deserialize = "T: Deserialize<'de>")))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct JsonRpcRequest<T> {
  /// Protocol version string (always `"2.0"`).
  #[view(get(const = false))]
  jsonrpc: Utf8Bytes,
  /// Request correlation identifier.
  id: JsonRpcId,
  /// Solana RPC method name (for example, `"getAccountInfo"`).
  #[view(get(const = false))]
  method: Utf8Bytes,
  /// Optional method parameters.
  #[view(get(by = as_ref))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  params: Option<T>,
}

impl<T> JsonRpcRequest<T> {
  /// Constructs a JSON-RPC `2.0` request with `params`.
  #[inline]
  pub fn new(id: JsonRpcId, method: impl Into<Utf8Bytes>, params: T) -> Self {
    Self {
      jsonrpc: Utf8Bytes::from_static("2.0"),
      id,
      method: method.into(),
      params: Some(params),
    }
  }

  /// Constructs a parameterless JSON-RPC `2.0` request.
  #[inline]
  pub fn without_params(id: JsonRpcId, method: impl Into<Utf8Bytes>) -> Self {
    Self {
      jsonrpc: Utf8Bytes::from_static("2.0"),
      id,
      method: method.into(),
      params: None,
    }
  }
}

/// Solana JSON-RPC 2.0 response envelope (`{"jsonrpc":"2.0","id":...,"result"?:...,"error"?:...}`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(bound(deserialize = "T: Deserialize<'de>")))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct JsonRpcResponse<T> {
  /// Protocol version string (`"2.0"`).
  #[view(get(const = false))]
  jsonrpc: Utf8Bytes,
  /// Correlated request identifier.
  id: JsonRpcId,
  /// Successful RPC result payload, when present.
  #[view(get(by = as_ref))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  result: Option<T>,
  /// Structured JSON-RPC error payload, when the call failed.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  error: Option<JsonRpcError>,
}

impl<T> JsonRpcResponse<T> {
  /// Converts this response into `Ok(result)` or `Err(JsonRpcError)`.
  #[inline]
  pub fn into_result(self) -> Result<T, JsonRpcError> {
    if let Some(err) = self.error {
      return Err(err);
    }
    self
      .result
      .ok_or_else(|| JsonRpcError::new(-32603, Utf8Bytes::from_static("missing JSON-RPC result")))
  }
}

/// Solana RPC response context pairing a `slot` with an optional node `apiVersion`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct RpcContext {
  /// Solana slot at which the RPC node evaluated the query.
  slot: SlotU64,
  /// Optional Solana validator RPC API version string.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  api_version: Option<Utf8Bytes>,
}

/// Context-wrapped Solana RPC result (`{"context": {...}, "value": ...}`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(
  feature = "serde",
  serde(rename_all = "camelCase", bound(deserialize = "T: Deserialize<'de>"))
)]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct RpcContextValue<T> {
  /// Slot and API version context.
  context: RpcContext,
  /// Inner RPC value (for example, `Option<AccountInfoResult>` or `LatestBlockhash`).
  #[view(get(by = ref))]
  value: T,
}

impl<T> RpcContextValue<T> {
  /// Consumes this wrapper and returns `(context, value)`.
  #[inline]
  pub fn into_parts(self) -> (RpcContext, T) {
    (self.context, self.value)
  }
}

/// Encoded Solana account data payload returned by `getAccountInfo` / `getMultipleAccounts` as
/// either a 2-element tuple `["<encoded>", "base64"]` or a legacy Base58 string.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(new(attrs(inline)), get(const, attrs(inline)))]
pub struct EncodedAccountData {
  /// Encoded account byte payload string.
  #[view(new(into), get(const = false))]
  data: Utf8Bytes,
  /// Wire encoding scheme (`base64`, `base64+zstd`, `base58`, or `jsonParsed`).
  encoding: AccountEncoding,
}

#[cfg(feature = "serde")]
const _: () = {
  use serde::{
    Deserializer, Serializer,
    de::{Error as DeError, SeqAccess, Visitor},
    ser::SerializeTuple,
  };

  impl Serialize for EncodedAccountData {
    #[inline]
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
      let mut seq = serializer.serialize_tuple(2)?;
      seq.serialize_element(&self.data)?;
      seq.serialize_element(&self.encoding)?;
      seq.end()
    }
  }

  impl<'de> Deserialize<'de> for EncodedAccountData {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
      struct EncodedAccountDataVisitor;

      impl<'de> Visitor<'de> for EncodedAccountDataVisitor {
        type Value = EncodedAccountData;

        fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
          formatter.write_str("a [data, encoding] tuple or Base58 string")
        }

        fn visit_str<E: DeError>(self, value: &str) -> Result<Self::Value, E> {
          let data = Utf8Bytes::try_copy_from_str(value).map_err(E::custom)?;
          Ok(EncodedAccountData {
            data,
            encoding: AccountEncoding::Base58,
          })
        }

        fn visit_string<E: DeError>(self, value: std::string::String) -> Result<Self::Value, E> {
          let data = crate::try_utf8_from_string(value).map_err(E::custom)?;
          Ok(EncodedAccountData {
            data,
            encoding: AccountEncoding::Base58,
          })
        }

        fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Self::Value, A::Error> {
          let data: Utf8Bytes = seq
            .next_element()?
            .ok_or_else(|| A::Error::invalid_length(0, &self))?;
          let encoding: AccountEncoding = seq
            .next_element()?
            .ok_or_else(|| A::Error::invalid_length(1, &self))?;
          if seq.next_element::<serde::de::IgnoredAny>()?.is_some() {
            return Err(A::Error::invalid_length(3, &self));
          }
          Ok(EncodedAccountData { data, encoding })
        }
      }

      deserializer.deserialize_any(EncodedAccountDataVisitor)
    }
  }
};

/// Solana account metadata and encoded byte payload returned by `getAccountInfo` and
/// `getMultipleAccounts`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct AccountInfoResult {
  /// Account balance in lamports.
  lamports: u64,
  /// Owning Solana program ID.
  owner: Pubkey,
  /// Encoded raw account byte buffer and encoding tag.
  data: EncodedAccountData,
  /// Whether this account contains an executable program.
  executable: bool,
  /// Next epoch at which rent is due.
  rent_epoch: u64,
  /// Allocated account data byte length (`space`, e.g. `2560` for mainnet `GlobalConfiguration`).
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  space: Option<u64>,
}

/// Recent blockhash and expiry block height returned by `getLatestBlockhash`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(new(attrs(inline)), get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct LatestBlockhash {
  /// Base58-encoded recent blockhash.
  #[view(new(into), get(const = false))]
  blockhash: Utf8Bytes,
  /// Last block height at which a transaction using this blockhash remains valid.
  last_valid_block_height: u64,
}

/// Opaque transaction execution error summary returned in `getSignatureStatuses` and
/// `simulateTransaction` (`err` field).
///
/// Solana encodes transaction errors either as a string (for example, `"AccountNotFound"`) or as a
/// nested JSON object (for example, `{"InstructionError":[0,{"Custom":1}]}`). Both forms
/// deserialize losslessly into a human-readable [`Utf8Bytes`] summary without requiring
/// `serde_json` in the runtime dependency tree.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(new(attrs(inline)), get(const, attrs(inline)))]
pub struct RpcTransactionError {
  /// Summarized Solana transaction error payload.
  #[view(new(into), get(const = false))]
  summary: Utf8Bytes,
}

#[cfg(feature = "serde")]
const _: () = {
  use core::fmt::Write as _;
  use std::string::String;

  use serde::{
    Deserializer, Serializer,
    de::{Error as DeError, MapAccess, SeqAccess, Visitor},
  };

  use crate::utils::serde::BufferedValue;

  fn write_buffered_summary(out: &mut String, value: &BufferedValue) {
    match value {
      BufferedValue::Null => out.push_str("null"),
      BufferedValue::Bool(v) => {
        let _ = write!(out, "{v}");
      }
      BufferedValue::I64(v) => {
        let _ = write!(out, "{v}");
      }
      BufferedValue::U64(v) => {
        let _ = write!(out, "{v}");
      }
      BufferedValue::I128(v) => {
        let _ = write!(out, "{v}");
      }
      BufferedValue::U128(v) => {
        let _ = write!(out, "{v}");
      }
      BufferedValue::F64(v) => {
        let _ = write!(out, "{v}");
      }
      BufferedValue::Char(v) => {
        let _ = write!(out, "{v:?}");
      }
      BufferedValue::Str(s) => {
        let _ = write!(out, "{s:?}");
      }
      BufferedValue::Bytes(bytes) => {
        let _ = write!(out, "{bytes:?}");
      }
      BufferedValue::Seq(items) => {
        out.push('[');
        for (idx, item) in items.iter().enumerate() {
          if idx > 0 {
            out.push(',');
          }
          write_buffered_summary(out, item);
        }
        out.push(']');
      }
      BufferedValue::Map(entries) => {
        out.push('{');
        for (idx, (k, v)) in entries.iter().enumerate() {
          if idx > 0 {
            out.push(',');
          }
          write_buffered_summary(out, k);
          out.push(':');
          write_buffered_summary(out, v);
        }
        out.push('}');
      }
    }
  }

  impl Serialize for RpcTransactionError {
    #[inline]
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
      serializer.serialize_str(self.summary.as_str())
    }
  }

  impl<'de> Deserialize<'de> for RpcTransactionError {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
      struct TxErrorVisitor;

      impl<'de> Visitor<'de> for TxErrorVisitor {
        type Value = RpcTransactionError;

        fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
          formatter.write_str("a Solana transaction error string or JSON object")
        }

        fn visit_str<E: DeError>(self, value: &str) -> Result<Self::Value, E> {
          let summary = Utf8Bytes::try_copy_from_str(value).map_err(E::custom)?;
          Ok(RpcTransactionError { summary })
        }

        fn visit_string<E: DeError>(self, value: String) -> Result<Self::Value, E> {
          let summary = crate::try_utf8_from_string(value).map_err(E::custom)?;
          Ok(RpcTransactionError { summary })
        }

        fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
          let mut entries = std::vec::Vec::new();
          while let Some(entry) = map.next_entry::<BufferedValue, BufferedValue>()? {
            entries.push(entry);
          }
          let mut out = String::new();
          write_buffered_summary(&mut out, &BufferedValue::Map(entries));
          let summary = crate::try_utf8_from_string(out).map_err(A::Error::custom)?;
          Ok(RpcTransactionError { summary })
        }

        fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Self::Value, A::Error> {
          let mut items = std::vec::Vec::new();
          while let Some(item) = seq.next_element::<BufferedValue>()? {
            items.push(item);
          }
          let mut out = String::new();
          write_buffered_summary(&mut out, &BufferedValue::Seq(items));
          let summary = crate::try_utf8_from_string(out).map_err(A::Error::custom)?;
          Ok(RpcTransactionError { summary })
        }
      }

      deserializer.deserialize_any(TxErrorVisitor)
    }
  }
};

/// Deprecated Solana `status` result object echoed alongside `err` on `getSignatureStatuses`
/// (`{"Ok": null}` or `{"Err": <TransactionError>}`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(is(attrs(inline)))]
pub enum RpcSignatureStatus {
  /// Transaction executed without error (`{"Ok": null}`).
  Ok,
  /// Transaction failed with an execution error (`{"Err": ...}`).
  Err(RpcTransactionError),
}

#[cfg(feature = "serde")]
const _: () = {
  use serde::{
    Deserializer, Serializer,
    de::{Error as DeError, MapAccess, Visitor},
    ser::SerializeMap,
  };

  impl Serialize for RpcSignatureStatus {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
      let mut map = serializer.serialize_map(Some(1))?;
      match self {
        Self::Ok => map.serialize_entry("Ok", &())?,
        Self::Err(err) => map.serialize_entry("Err", err)?,
      }
      map.end()
    }
  }

  impl<'de> Deserialize<'de> for RpcSignatureStatus {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
      struct StatusVisitor;

      impl<'de> Visitor<'de> for StatusVisitor {
        type Value = RpcSignatureStatus;

        fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
          formatter.write_str(r#"a Solana signature status object `{"Ok":null}` or `{"Err":...}`"#)
        }

        fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
          let Some(key) = map.next_key::<Utf8Bytes>()? else {
            return Err(A::Error::missing_field("Ok"));
          };
          let result = match key.as_str() {
            "Ok" => {
              let (): () = map.next_value()?;
              RpcSignatureStatus::Ok
            }
            "Err" => RpcSignatureStatus::Err(map.next_value()?),
            unknown => return Err(A::Error::unknown_variant(unknown, &["Ok", "Err"])),
          };
          if map.next_key::<serde::de::IgnoredAny>()?.is_some() {
            return Err(A::Error::custom("unexpected extra key in signature status"));
          }
          Ok(result)
        }
      }

      deserializer.deserialize_map(StatusVisitor)
    }
  }
};

/// Single transaction confirmation status entry returned by `getSignatureStatuses`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct SignatureStatus {
  /// Slot in which the transaction was processed.
  slot: SlotU64,
  /// Number of blocks since signature confirmation (`None` if rooted/finalized).
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  confirmations: Option<u64>,
  /// Execution error if the transaction failed (`None` on success).
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  err: Option<RpcTransactionError>,
  /// Legacy Solana execution status object (`{"Ok": null}` or `{"Err": ...}`).
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  status: Option<RpcSignatureStatus>,
  /// Cluster confirmation commitment level (`processed`, `confirmed`, `finalized`).
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  confirmation_status: Option<Commitment>,
}

impl SignatureStatus {
  /// Returns `true` if the transaction succeeded without an execution error.
  #[inline]
  pub const fn is_ok(&self) -> bool {
    self.err.is_none()
  }
}

/// Program return data emitted by `simulateTransaction` (used by Hawkeye view simulations).
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct RpcReturnData {
  /// Executing program ID that set the return data.
  program_id: Pubkey,
  /// Encoded return-data payload (`` `["<base64>", "base64"]` ``).
  data: EncodedAccountData,
}

/// Address lookup table addresses resolved during `simulateTransaction`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct RpcLoadedAddresses {
  /// Writable addresses loaded from lookup tables.
  #[view(get(const = false))]
  #[cfg_attr(feature = "serde", serde(default))]
  writable: ThinVec<Pubkey>,
  /// Read-only addresses loaded from lookup tables.
  #[view(get(const = false))]
  #[cfg_attr(feature = "serde", serde(default))]
  readonly: ThinVec<Pubkey>,
}

/// Simulation result value returned by `simulateTransaction`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(get(const, attrs(inline)))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct SimulateTransactionResult {
  /// Execution error, if simulation failed (`None` on success).
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  err: Option<RpcTransactionError>,
  /// Program execution log lines.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  logs: Option<ThinVec<Utf8Bytes>>,
  /// Post-simulation snapshots of requested accounts, when configured.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  accounts: Option<ThinVec<Option<AccountInfoResult>>>,
  /// Compute units consumed by the simulated transaction.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  units_consumed: Option<u64>,
  /// Optional Solana `sol_set_return_data` output (used by Hawkeye views).
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  return_data: Option<RpcReturnData>,
  /// Optional inner CPI instructions trace, summarized per entry.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  inner_instructions: Option<ThinVec<RpcTransactionError>>,
  /// Replacement blockhash substituted when `replaceRecentBlockhash` was enabled.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  replacement_blockhash: Option<LatestBlockhash>,
  /// Total loaded account data bytes read during simulation.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  loaded_accounts_data_size: Option<u64>,
  /// Lookup-table addresses loaded during simulation.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  loaded_addresses: Option<RpcLoadedAddresses>,
  /// Estimated transaction fee in lamports, when reported by the validator.
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  fee: Option<u64>,
  /// Account lamport balances before simulation.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  pre_balances: Option<ThinVec<u64>>,
  /// Account lamport balances after simulation.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  post_balances: Option<ThinVec<u64>>,
  /// SPL token balances before simulation, summarized per entry.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  pre_token_balances: Option<ThinVec<RpcTransactionError>>,
  /// SPL token balances after simulation, summarized per entry.
  #[view(get(const = false))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  post_token_balances: Option<ThinVec<RpcTransactionError>>,
}

impl SimulateTransactionResult {
  /// Returns `true` if simulation succeeded without error.
  #[inline]
  pub const fn is_ok(&self) -> bool {
    self.err.is_none()
  }
}

/// Optional configuration object passed to Solana `sendTransaction`.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(
  new(const, attrs(inline)),
  default,
  with(attrs(inline)),
  get(const, attrs(inline))
)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
#[cfg_attr(feature = "strict-serde", serde(deny_unknown_fields))]
pub struct SendTransactionConfig {
  /// Skip preflight transaction simulation when `true`.
  #[view(default(value = false))]
  #[cfg_attr(feature = "serde", serde(default))]
  skip_preflight: bool,
  /// Commitment level used for preflight simulation.
  #[view(option, default(value = None))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  preflight_commitment: Option<Commitment>,
  /// Wire encoding of the submitted signed transaction (`base64` recommended).
  #[view(option, default(value = None))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  encoding: Option<AccountEncoding>,
  /// Maximum RPC node retry count.
  #[view(option, default(value = None))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  max_retries: Option<usize>,
  /// Minimum slot at which preflight simulation may evaluate.
  #[view(option, default(value = None))]
  #[cfg_attr(
    feature = "serde",
    serde(default, skip_serializing_if = "Option::is_none")
  )]
  min_context_slot: Option<SlotU64>,
}
