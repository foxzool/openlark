//! 请求体 / 查询数组序列化 helper（离线可注入失败臂）。
//!
//! 各 API `execute_with_options` 内联的 `serde_json::to_value` / `to_string(...).map_err`
//! 在真实请求下几乎总能成功；提取到此处后可用非可序列化类型覆盖 Err 臂。

use openlark_core::SDKResult;
use openlark_core::error::validation_error;
use serde::Serialize;
use serde_json::Value;

/// 将请求体序列化为 JSON Value；失败时返回与历史内联路径一致的 `validation_error`。
pub(crate) fn serialize_request_body<T: Serialize>(body: &T) -> SDKResult<Value> {
    serde_json::to_value(body)
        .map_err(|e| validation_error("请求体序列化失败", format!("无法序列化请求参数: {e}")))
}

/// 将数组查询参数序列化为 JSON 字符串；`field` 保留历史 validation_error 字段名。
pub(crate) fn serialize_query_array<T: Serialize>(
    field: &'static str,
    value: &T,
) -> SDKResult<String> {
    serde_json::to_string(value)
        .map_err(|e| validation_error(field, format!("无法序列化数组查询参数: {e}")))
}

/// 将请求体序列化为 JSON Value；`field` 保留历史 validation_error 字段名（hire referral 等）。
pub(crate) fn serialize_request_body_field<T: Serialize>(
    field: &'static str,
    body: &T,
) -> SDKResult<Value> {
    serde_json::to_value(body)
        .map_err(|e| validation_error(field, format!("无法序列化请求体: {e}")))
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

#[cfg(test)]
mod offline_unit114_query {
    use super::serialize_query_array;
    use serde::ser::{Error as _, Serialize, Serializer};

    struct FailSerialize;

    impl Serialize for FailSerialize {
        fn serialize<S: Serializer>(&self, _serializer: S) -> Result<S::Ok, S::Error> {
            Err(S::Error::custom(
                "unit114 forced query array serialize failure",
            ))
        }
    }

    #[test]
    fn serialize_query_array_falls_back_on_serialize_err() {
        let err = serialize_query_array("user_ids", &FailSerialize).expect_err("should fail");
        let msg = err.to_string();
        assert!(
            msg.contains("无法序列化数组查询参数") || msg.contains("user_ids"),
            "{msg}"
        );
    }

    #[test]
    fn serialize_query_array_ok_for_plain_list() {
        let s = serialize_query_array("ids", &vec!["a", "b"]).expect("ok");
        assert_eq!(s, r#"["a","b"]"#);
    }
}

#[cfg(test)]
mod offline_unit115_field {
    use super::serialize_request_body_field;
    use serde::ser::{Error as _, Serialize, Serializer};

    struct FailSerialize;
    impl Serialize for FailSerialize {
        fn serialize<S: Serializer>(&self, _serializer: S) -> Result<S::Ok, S::Error> {
            Err(S::Error::custom(
                "unit115 forced body field serialize failure",
            ))
        }
    }

    #[test]
    fn serialize_request_body_field_falls_back_on_serialize_err() {
        let err =
            serialize_request_body_field("request_body", &FailSerialize).expect_err("should fail");
        let msg = err.to_string();
        assert!(
            msg.contains("无法序列化请求体") || msg.contains("request_body"),
            "{msg}"
        );
    }

    #[test]
    fn serialize_request_body_field_ok_for_plain_map() {
        let v =
            serialize_request_body_field("request_body", &serde_json::json!({"a": 1})).expect("ok");
        assert_eq!(v["a"], 1);
    }
}
