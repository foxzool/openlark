//! 内容序列化 helper（离线可注入失败臂）。

use serde::Serialize;
use serde_json::{Value, json};

/// 将内容序列化为 JSON；失败时回退为空对象（与历史 `unwrap_or_else(|_| json!({}))` 一致）。
pub(crate) fn serialize_content_or_empty<T: Serialize>(value: &T) -> Value {
    serde_json::to_value(value).unwrap_or_else(|_| json!({}))
}

#[cfg(test)]
mod offline_unit114_webhook {
    use super::serialize_content_or_empty;
    use serde::ser::{Error as _, Serialize, Serializer};

    struct FailSerialize;
    impl Serialize for FailSerialize {
        fn serialize<S: Serializer>(&self, _serializer: S) -> Result<S::Ok, S::Error> {
            Err(S::Error::custom("unit114 webhook forced serialize failure"))
        }
    }

    #[test]
    fn serialize_content_or_empty_falls_back_on_serialize_err() {
        let v = serialize_content_or_empty(&FailSerialize);
        assert_eq!(v, serde_json::json!({}));
    }

    #[test]
    fn serialize_content_or_empty_ok_for_plain_map() {
        let v = serialize_content_or_empty(&serde_json::json!({"a": 1}));
        assert_eq!(v["a"], 1);
    }
}
