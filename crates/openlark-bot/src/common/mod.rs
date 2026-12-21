//! Bot crate 内部共用 helper。

pub(crate) mod serialize_body;

#[cfg(any(feature = "v3", feature = "v4"))]
pub(crate) use serialize_body::serialize_request_body;
