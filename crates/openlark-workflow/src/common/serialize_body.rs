//! 请求体序列化 helper（离线可注入失败臂）。

use openlark_core::SDKResult;
use serde::Serialize;
use serde_json::Value;

use super::api_utils::request_serialization_error;

/// 将请求体序列化为 JSON Value；失败文案与历史内联路径一致。
///
/// 仅 `v1` / `board` 调用站点与离线测试需要；`--no-default-features` 下不编入。
#[cfg(any(feature = "v1", feature = "board", test))]
pub(crate) fn serialize_request_body<T: Serialize>(body: &T) -> SDKResult<Value> {
    use openlark_core::error::validation_error;
    serde_json::to_value(body)
        .map_err(|e| validation_error("序列化请求体失败", e.to_string().as_str()))
}

/// 序列化请求体；失败时走 `request_serialization_error`（approval v4 历史路径）。
pub(crate) fn serialize_request_body_as<T: Serialize>(
    resource: &'static str,
    body: &T,
) -> SDKResult<Value> {
    serde_json::to_value(body).map_err(|e| request_serialization_error(resource, e))
}

#[cfg(test)]
mod offline_unit112 {
    use super::serialize_request_body;
    use serde::ser::{Error as _, Serialize, Serializer};

    struct FailSerialize;

    impl Serialize for FailSerialize {
        fn serialize<S: Serializer>(&self, _serializer: S) -> Result<S::Ok, S::Error> {
            Err(S::Error::custom(
                "unit112 forced request body serialize failure",
            ))
        }
    }

    #[test]
    fn serialize_request_body_falls_back_on_serialize_err() {
        let err = serialize_request_body(&FailSerialize).expect_err("should fail");
        let msg = err.to_string();
        assert!(msg.contains("序列化请求体失败"), "{msg}");
    }

    #[test]
    fn serialize_request_body_ok_for_plain_map() {
        let v = serialize_request_body(&serde_json::json!({"a": 1})).expect("ok");
        assert_eq!(v["a"], 1);
    }
}

#[cfg(test)]
mod offline_unit116_as {
    use super::serialize_request_body_as;
    use openlark_core::error::ErrorTrait;
    use serde::ser::{Error as _, Serialize, Serializer};

    struct FailSerialize;
    impl Serialize for FailSerialize {
        fn serialize<S: Serializer>(&self, _serializer: S) -> Result<S::Ok, S::Error> {
            Err(S::Error::custom(
                "unit116 forced approval serialize failure",
            ))
        }
    }

    #[test]
    fn serialize_request_body_as_falls_back_on_serialize_err() {
        let err = serialize_request_body_as("转交审批任务", &FailSerialize).expect_err("fail");
        assert_eq!(err.context().operation(), Some("serialize_params"));
        assert_eq!(err.context().get_context("resource"), Some("转交审批任务"));
    }

    #[test]
    fn serialize_request_body_as_ok_for_plain_map() {
        let v = serialize_request_body_as("ok", &serde_json::json!({"a": 1})).expect("ok");
        assert_eq!(v["a"], 1);
    }
}
