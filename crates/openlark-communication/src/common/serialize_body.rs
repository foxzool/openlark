//! 请求体序列化 helper（离线可注入失败臂）。

use openlark_core::SDKResult;
use openlark_core::error::validation_error;
use serde::Serialize;
use serde_json::Value;

/// 将请求体序列化为 JSON Value；`operation` 保留历史 validation_error 操作名。
pub(crate) fn serialize_request_body<T: Serialize>(
    operation: &'static str,
    body: &T,
) -> SDKResult<Value> {
    serde_json::to_value(body)
        .map_err(|e| validation_error(operation, format!("请求体序列化失败: {e}")))
}

#[cfg(test)]
mod offline_unit113_communication {
    use super::serialize_request_body;
    use serde::ser::{Error as _, Serialize, Serializer};

    struct FailSerialize;
    impl Serialize for FailSerialize {
        fn serialize<S: Serializer>(&self, _serializer: S) -> Result<S::Ok, S::Error> {
            Err(S::Error::custom(
                "unit113 communication forced serialize failure",
            ))
        }
    }

    #[test]
    fn serialize_request_body_falls_back_on_serialize_err() {
        let err = serialize_request_body("搜索群组", &FailSerialize).expect_err("should fail");
        let msg = err.to_string();
        assert!(
            msg.contains("请求体序列化失败") || msg.contains("搜索群组"),
            "{msg}"
        );
    }

    #[test]
    fn serialize_request_body_ok_for_plain_map() {
        let v = serialize_request_body("ok", &serde_json::json!({"a": 1})).expect("ok");
        assert_eq!(v["a"], 1);
    }
}
