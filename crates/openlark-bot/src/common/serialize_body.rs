//! 请求体序列化 helper（离线可注入失败臂）。

/// 将请求体序列化为 JSON Value；`operation` 保留历史 validation_error 操作名。
///
/// 仅 `v3` / `v4` 调用站点与离线测试需要；`--no-default-features` 下不编入。
#[cfg(any(feature = "v3", feature = "v4", test))]
pub(crate) fn serialize_request_body<T: serde::Serialize>(
    operation: &'static str,
    body: &T,
) -> openlark_core::SDKResult<serde_json::Value> {
    use openlark_core::error::validation_error;
    serde_json::to_value(body)
        .map_err(|e| validation_error(operation, format!("请求体序列化失败: {e}")))
}

#[cfg(test)]
mod offline_unit111 {
    use super::serialize_request_body;
    use serde::ser::{Error as _, Serialize, Serializer};

    struct FailSerialize;

    impl Serialize for FailSerialize {
        fn serialize<S: Serializer>(&self, _serializer: S) -> Result<S::Ok, S::Error> {
            Err(S::Error::custom(
                "unit111 forced request body serialize failure",
            ))
        }
    }

    #[test]
    fn serialize_request_body_falls_back_on_serialize_err() {
        let err =
            serialize_request_body("创建千人千面菜单", &FailSerialize).expect_err("should fail");
        let msg = err.to_string();
        assert!(
            msg.contains("请求体序列化失败") || msg.contains("创建千人千面菜单"),
            "{msg}"
        );
    }

    #[test]
    fn serialize_request_body_ok_for_plain_map() {
        let v = serialize_request_body("搜索机器人", &serde_json::json!({"a": 1})).expect("ok");
        assert_eq!(v["a"], 1);
    }
}
