//! 请求体序列化 helper（离线可注入失败臂）。

/// 将请求体序列化为 JSON Value；`message` 保留历史 serialization_error 文案。
///
/// 仅 `baike` / `lingo` / `bitable` 调用站点与离线测试需要；`--no-default-features` 下不编入。
#[cfg(any(feature = "baike", feature = "lingo", feature = "bitable", test))]
pub(crate) fn serialize_request_body<T: serde::Serialize>(
    message: &'static str,
    body: &T,
) -> openlark_core::SDKResult<serde_json::Value> {
    use openlark_core::error::serialization_error;
    serde_json::to_value(body).map_err(|e| serialization_error(message, Some(e)))
}

#[cfg(test)]
mod offline_unit113_docs {
    use super::serialize_request_body;
    use serde::ser::{Error as _, Serialize, Serializer};

    struct FailSerialize;
    impl Serialize for FailSerialize {
        fn serialize<S: Serializer>(&self, _serializer: S) -> Result<S::Ok, S::Error> {
            Err(S::Error::custom("unit113 docs forced serialize failure"))
        }
    }

    #[test]
    fn serialize_request_body_falls_back_on_serialize_err() {
        let err = serialize_request_body("序列化创建免审词条请求体失败", &FailSerialize)
            .expect_err("should fail");
        let msg = err.to_string();
        assert!(msg.contains("序列化") || msg.contains("创建免审"), "{msg}");
    }

    #[test]
    fn serialize_request_body_ok_for_plain_map() {
        let v = serialize_request_body("ok", &serde_json::json!({"a": 1})).expect("ok");
        assert_eq!(v["a"], 1);
    }
}
