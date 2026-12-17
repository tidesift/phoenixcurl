//! Transport-blind Solana JSON-RPC 2.0 HTTP operations (`getAccountInfo`, `getMultipleAccounts`,
//! `getLatestBlockhash`, `simulateTransaction`, `sendTransaction`, `getSignatureStatuses`).

#[cfg(feature = "serde")]
use phoenixcurl_types::rpc::JsonRpcRequest;
use phoenixcurl_types::{
  AccountEncoding, Commitment, Pubkey, Signature, ThinVec, Utf8Bytes,
  rpc::{
    AccountInfoResult, JsonRpcId, LatestBlockhash, RpcContextValue, SendTransactionConfig,
    SignatureStatus, SimulateTransactionResult,
  },
};
use vitrina::View;

#[cfg(feature = "serde")]
use crate::{
  error::{DecodeError, EncodeError},
  http::{
    body::EncodedBody,
    codec::{JsonCodec, decode_solana_rpc_response},
    operation::EncodedRequest,
  },
  network::HttpMethod,
};
use crate::{http::operation::HttpOperation, network::EndpointSurface};

#[cfg(feature = "serde")]
#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct AccountQueryConfig {
  encoding: AccountEncoding,
  #[serde(skip_serializing_if = "Option::is_none")]
  commitment: Option<Commitment>,
}

#[cfg(feature = "serde")]
#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct CommitmentConfig {
  #[serde(skip_serializing_if = "Option::is_none")]
  commitment: Option<Commitment>,
}

#[cfg(feature = "serde")]
#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct SimulateTxConfig {
  encoding: AccountEncoding,
  #[serde(skip_serializing_if = "Option::is_none")]
  commitment: Option<Commitment>,
  sig_verify: bool,
  replace_recent_blockhash: bool,
}

#[cfg(feature = "serde")]
#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct SignatureStatusesConfig {
  search_transaction_history: bool,
}

/// Solana JSON-RPC `getAccountInfo` — fetches raw encoded on-chain Solana account data for one
/// address (defaults to `base64` encoding).
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(
  view = copy,
  new(const, attrs(inline)),
  with(attrs(inline)),
  get(const, attrs(inline))
)]
pub struct GetAccountInfo {
  /// JSON-RPC correlation ID.
  id: JsonRpcId,
  /// Target Solana account public key.
  pubkey: Pubkey,
  /// Wire encoding for returned account bytes (defaults to `AccountEncoding::Base64`).
  #[view(new(init(value = AccountEncoding::Base64)))]
  encoding: AccountEncoding,
  /// Optional Solana cluster commitment level.
  #[view(option, skip(ref, ref_mut), new(init(value = None)))]
  commitment: Option<Commitment>,
}

impl HttpOperation for GetAccountInfo {
  type Response = RpcContextValue<Option<AccountInfoResult>>;
  const SURFACE: EndpointSurface = EndpointSurface::SolanaRpc;

  #[cfg(feature = "serde")]
  fn encode<C: JsonCodec>(&self, codec: &C) -> Result<EncodedRequest, EncodeError> {
    let params = (
      self.pubkey,
      AccountQueryConfig {
        encoding: self.encoding,
        commitment: self.commitment,
      },
    );
    let req = JsonRpcRequest::new(self.id, Utf8Bytes::from_static("getAccountInfo"), params);
    let bytes = codec.encode_vec(&req)?;
    Ok(EncodedRequest::new(
      Self::SURFACE,
      HttpMethod::Post,
      "/",
      EncodedBody::Json(bytes),
      Self::REQUIRES_AUTH,
      Self::WEIGHT,
    ))
  }

  #[cfg(feature = "serde")]
  fn decode<C: JsonCodec>(
    &self,
    codec: &C,
    status: u16,
    body: &[u8],
  ) -> Result<Self::Response, DecodeError> {
    decode_solana_rpc_response(codec, status, body)
  }
}

/// Solana JSON-RPC `getMultipleAccounts` — batch-fetches raw encoded on-chain Solana accounts.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(new(attrs(inline)), with(attrs(inline)), get(attrs(inline)))]
pub struct GetMultipleAccounts {
  /// JSON-RPC correlation ID.
  #[view(get(const))]
  id: JsonRpcId,
  /// Target Solana account public keys.
  pubkeys: ThinVec<Pubkey>,
  /// Wire encoding for returned account bytes (defaults to `AccountEncoding::Base64`).
  #[view(new(init(value = AccountEncoding::Base64)), get(const))]
  encoding: AccountEncoding,
  /// Optional Solana cluster commitment level.
  #[view(option, skip(ref, ref_mut), new(init(value = None)), get(const))]
  commitment: Option<Commitment>,
}

impl HttpOperation for GetMultipleAccounts {
  type Response = RpcContextValue<ThinVec<Option<AccountInfoResult>>>;
  const SURFACE: EndpointSurface = EndpointSurface::SolanaRpc;

  #[cfg(feature = "serde")]
  fn encode<C: JsonCodec>(&self, codec: &C) -> Result<EncodedRequest, EncodeError> {
    if self.pubkeys.is_empty() {
      return Err(EncodeError::InvalidParameter(Utf8Bytes::from_static(
        "pubkeys must not be empty",
      )));
    }
    let params = (
      &self.pubkeys,
      AccountQueryConfig {
        encoding: self.encoding,
        commitment: self.commitment,
      },
    );
    let req = JsonRpcRequest::new(
      self.id,
      Utf8Bytes::from_static("getMultipleAccounts"),
      params,
    );
    let bytes = codec.encode_vec(&req)?;
    Ok(EncodedRequest::new(
      Self::SURFACE,
      HttpMethod::Post,
      "/",
      EncodedBody::Json(bytes),
      Self::REQUIRES_AUTH,
      Self::WEIGHT,
    ))
  }

  #[cfg(feature = "serde")]
  fn decode<C: JsonCodec>(
    &self,
    codec: &C,
    status: u16,
    body: &[u8],
  ) -> Result<Self::Response, DecodeError> {
    decode_solana_rpc_response(codec, status, body)
  }
}

/// Solana JSON-RPC `getLatestBlockhash` — fetches a recent blockhash and last valid block height.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, View)]
#[view(
  view = copy,
  new(const, attrs(inline)),
  with(attrs(inline)),
  get(const, attrs(inline))
)]
pub struct GetLatestBlockhash {
  /// JSON-RPC correlation ID.
  id: JsonRpcId,
  /// Optional Solana cluster commitment level.
  #[view(option, skip(ref, ref_mut), new(init(value = None)))]
  commitment: Option<Commitment>,
}

impl HttpOperation for GetLatestBlockhash {
  type Response = RpcContextValue<LatestBlockhash>;
  const SURFACE: EndpointSurface = EndpointSurface::SolanaRpc;

  #[cfg(feature = "serde")]
  fn encode<C: JsonCodec>(&self, codec: &C) -> Result<EncodedRequest, EncodeError> {
    let bytes = if self.commitment.is_some() {
      let req = JsonRpcRequest::new(
        self.id,
        Utf8Bytes::from_static("getLatestBlockhash"),
        (CommitmentConfig {
          commitment: self.commitment,
        },),
      );
      codec.encode_vec(&req)?
    } else {
      let req =
        JsonRpcRequest::<()>::without_params(self.id, Utf8Bytes::from_static("getLatestBlockhash"));
      codec.encode_vec(&req)?
    };
    Ok(EncodedRequest::new(
      Self::SURFACE,
      HttpMethod::Post,
      "/",
      EncodedBody::Json(bytes),
      Self::REQUIRES_AUTH,
      Self::WEIGHT,
    ))
  }

  #[cfg(feature = "serde")]
  fn decode<C: JsonCodec>(
    &self,
    codec: &C,
    status: u16,
    body: &[u8],
  ) -> Result<Self::Response, DecodeError> {
    decode_solana_rpc_response(codec, status, body)
  }
}

/// Solana JSON-RPC `simulateTransaction` — simulates a serialized transaction (including Hawkeye
/// on-chain view simulations returning `returnData`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(new(attrs(inline)), with(attrs(inline)), get(attrs(inline)))]
pub struct SimulateTransaction {
  /// JSON-RPC correlation ID.
  #[view(get(const))]
  id: JsonRpcId,
  /// Base64-encoded serialized Solana transaction.
  #[view(new(into))]
  encoded_transaction: Utf8Bytes,
  /// Wire encoding of `encoded_transaction` (defaults to `AccountEncoding::Base64`).
  #[view(new(init(value = AccountEncoding::Base64)), get(const))]
  encoding: AccountEncoding,
  /// Optional Solana cluster commitment level.
  #[view(option, skip(ref, ref_mut), new(init(value = None)), get(const))]
  commitment: Option<Commitment>,
  /// Whether to verify signatures during simulation (`false` by default for view simulations).
  #[view(new(init(value = false)), get(const))]
  sig_verify: bool,
  /// Whether to replace the transaction's blockhash with the validator's latest blockhash.
  #[view(new(init(value = false)), get(const))]
  replace_recent_blockhash: bool,
}

impl HttpOperation for SimulateTransaction {
  type Response = RpcContextValue<SimulateTransactionResult>;
  const SURFACE: EndpointSurface = EndpointSurface::SolanaRpc;

  #[cfg(feature = "serde")]
  fn encode<C: JsonCodec>(&self, codec: &C) -> Result<EncodedRequest, EncodeError> {
    if self.encoded_transaction.as_str().trim().is_empty() {
      return Err(EncodeError::InvalidParameter(Utf8Bytes::from_static(
        "encoded_transaction must not be empty",
      )));
    }
    let params = (
      self.encoded_transaction.as_str(),
      SimulateTxConfig {
        encoding: self.encoding,
        commitment: self.commitment,
        sig_verify: self.sig_verify,
        replace_recent_blockhash: self.replace_recent_blockhash,
      },
    );
    let req = JsonRpcRequest::new(
      self.id,
      Utf8Bytes::from_static("simulateTransaction"),
      params,
    );
    let bytes = codec.encode_vec(&req)?;
    Ok(EncodedRequest::new(
      Self::SURFACE,
      HttpMethod::Post,
      "/",
      EncodedBody::Json(bytes),
      Self::REQUIRES_AUTH,
      Self::WEIGHT,
    ))
  }

  #[cfg(feature = "serde")]
  fn decode<C: JsonCodec>(
    &self,
    codec: &C,
    status: u16,
    body: &[u8],
  ) -> Result<Self::Response, DecodeError> {
    decode_solana_rpc_response(codec, status, body)
  }
}

/// Solana JSON-RPC `sendTransaction` — submits a signed Base64-encoded Solana transaction.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(new(attrs(inline)), with(attrs(inline)), get(attrs(inline)))]
pub struct SendTransaction {
  /// JSON-RPC correlation ID.
  #[view(get(const))]
  id: JsonRpcId,
  /// Base64-encoded signed Solana transaction.
  #[view(new(into))]
  signed_transaction: Utf8Bytes,
  /// Optional Solana `sendTransaction` submission configuration.
  #[view(option, skip(ref, ref_mut), new(init(value = None)), get(by = copy))]
  config: Option<SendTransactionConfig>,
}

impl HttpOperation for SendTransaction {
  type Response = Signature;
  const SURFACE: EndpointSurface = EndpointSurface::SolanaRpc;

  #[cfg(feature = "serde")]
  fn encode<C: JsonCodec>(&self, codec: &C) -> Result<EncodedRequest, EncodeError> {
    if self.signed_transaction.as_str().trim().is_empty() {
      return Err(EncodeError::InvalidParameter(Utf8Bytes::from_static(
        "signed_transaction must not be empty",
      )));
    }
    let cfg = self
      .config
      .unwrap_or_else(|| SendTransactionConfig::default().with_encoding(AccountEncoding::Base64));
    let params = (self.signed_transaction.as_str(), cfg);
    let req = JsonRpcRequest::new(self.id, Utf8Bytes::from_static("sendTransaction"), params);
    let bytes = codec.encode_vec(&req)?;
    Ok(EncodedRequest::new(
      Self::SURFACE,
      HttpMethod::Post,
      "/",
      EncodedBody::Json(bytes),
      Self::REQUIRES_AUTH,
      Self::WEIGHT,
    ))
  }

  #[cfg(feature = "serde")]
  fn decode<C: JsonCodec>(
    &self,
    codec: &C,
    status: u16,
    body: &[u8],
  ) -> Result<Self::Response, DecodeError> {
    decode_solana_rpc_response(codec, status, body)
  }
}

/// Solana JSON-RPC `getSignatureStatuses` — checks confirmation status for one or more transaction
/// signatures.
#[derive(Debug, Clone, PartialEq, Eq, Hash, View)]
#[view(new(attrs(inline)), with(attrs(inline)), get(attrs(inline)))]
pub struct GetSignatureStatuses {
  /// JSON-RPC correlation ID.
  #[view(get(const))]
  id: JsonRpcId,
  /// Transaction signatures to query.
  signatures: ThinVec<Signature>,
  /// Whether the validator should search historical transaction ledger storage.
  #[view(new(init(value = false)), get(const))]
  search_transaction_history: bool,
}

impl HttpOperation for GetSignatureStatuses {
  type Response = RpcContextValue<ThinVec<Option<SignatureStatus>>>;
  const SURFACE: EndpointSurface = EndpointSurface::SolanaRpc;

  #[cfg(feature = "serde")]
  fn encode<C: JsonCodec>(&self, codec: &C) -> Result<EncodedRequest, EncodeError> {
    if self.signatures.is_empty() {
      return Err(EncodeError::InvalidParameter(Utf8Bytes::from_static(
        "signatures must not be empty",
      )));
    }
    let params = (
      &self.signatures,
      SignatureStatusesConfig {
        search_transaction_history: self.search_transaction_history,
      },
    );
    let req = JsonRpcRequest::new(
      self.id,
      Utf8Bytes::from_static("getSignatureStatuses"),
      params,
    );
    let bytes = codec.encode_vec(&req)?;
    Ok(EncodedRequest::new(
      Self::SURFACE,
      HttpMethod::Post,
      "/",
      EncodedBody::Json(bytes),
      Self::REQUIRES_AUTH,
      Self::WEIGHT,
    ))
  }

  #[cfg(feature = "serde")]
  fn decode<C: JsonCodec>(
    &self,
    codec: &C,
    status: u16,
    body: &[u8],
  ) -> Result<Self::Response, DecodeError> {
    decode_solana_rpc_response(codec, status, body)
  }
}
