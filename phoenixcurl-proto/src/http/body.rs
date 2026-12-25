//! Request body containers, path-segment escaping, and RFC 3986 query-string formatting backed by
//! `tidecurl_utils`.

#[cfg(feature = "serde")]
use std::string::String;

pub use tidecurl_utils::EncodedBody;
#[cfg(feature = "serde")]
pub(crate) use tidecurl_utils::QueryBuilder;
#[cfg(feature = "serde")]
pub(crate) use tidecurl_utils::http::encode_path_segment as encode_path_with_segment;

#[cfg(feature = "serde")]
pub(crate) fn encode_path_with_middle_segment(prefix: &str, segment: &str, suffix: &str) -> String {
  let mut out = String::with_capacity(prefix.len() + segment.len() + suffix.len());
  out.push_str(prefix);
  tidecurl_utils::http::push_percent_encoded(&mut out, segment);
  out.push_str(suffix);
  out
}

#[cfg(feature = "serde")]
pub(crate) fn encode_path_with_two_segments(
  prefix: &str,
  first: &str,
  middle: &str,
  second: &str,
  suffix: &str,
) -> String {
  let mut out =
    String::with_capacity(prefix.len() + first.len() + middle.len() + second.len() + suffix.len());
  out.push_str(prefix);
  tidecurl_utils::http::push_percent_encoded(&mut out, first);
  out.push_str(middle);
  tidecurl_utils::http::push_percent_encoded(&mut out, second);
  out.push_str(suffix);
  out
}

#[cfg(feature = "serde")]
pub(crate) fn validate_non_empty_segment<'a>(
  field: &'static str,
  value: &'a str,
) -> Result<&'a str, crate::error::EncodeError> {
  if value.trim().is_empty() {
    let mut msg = String::from(field);
    msg.push_str(" must not be empty");
    return Err(crate::error::EncodeError::InvalidParameter(
      tidecurl_utils::utf8_from_string(msg),
    ));
  }
  Ok(value)
}
