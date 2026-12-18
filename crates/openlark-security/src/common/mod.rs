//! Security crate 内部共用 helper。

pub(crate) mod serialize_body;

pub(crate) use serialize_body::serialize_request_body;
