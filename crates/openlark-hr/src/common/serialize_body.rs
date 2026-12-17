//! 请求体序列化 helper（离线可注入失败臂）。
//!
//! 各 API `execute_with_options` 内联的 `serde_json::to_value(...).map_err` 在真实
//! 请求体下几乎总能成功；提取到此处后可用非可序列化类型覆盖 Err 臂。

use openlark_core::SDKResult;
use openlark_core::error::validation_error;
use serde::Serialize;
use serde_json::Value;

/// 将请求体序列化为 JSON Value；失败时返回与历史内联路径一致的 `validation_error`。
pub(crate) fn serialize_request_body<T: Serialize>(body: &T) -> SDKResult<Value> {
    serde_json::to_value(body)
        .map_err(|e| validation_error("请求体序列化失败", format!("无法序列化请求参数: {e}")))
}

#[cfg(test)]
mod offline_unit102 {
    use super::serialize_request_body;
    use serde::ser::{Error as _, Serialize, Serializer};

    struct FailSerialize;

    impl Serialize for FailSerialize {
        fn serialize<S: Serializer>(&self, _serializer: S) -> Result<S::Ok, S::Error> {
            Err(S::Error::custom(
                "unit102 forced request body serialize failure",
            ))
        }
    }

    #[test]
    fn serialize_request_body_falls_back_on_serialize_err() {
        let err = serialize_request_body(&FailSerialize).expect_err("should fail");
        let msg = err.to_string();
        assert!(
            msg.contains("无法序列化") || msg.contains("请求体序列化"),
            "{msg}"
        );
    }

    #[test]
    fn serialize_request_body_ok_for_plain_map() {
        let v = serialize_request_body(&serde_json::json!({"a": 1})).expect("ok");
        assert_eq!(v["a"], 1);
    }
}
