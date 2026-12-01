//! 用户邮箱信任/拦截发件人共享模型。

use serde::{Deserialize, Serialize};

/// 待加入信任/拦截名单的发件人。
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct UserSenderItem {
    /// 发件人地址；`sender_type=1` 时为完整邮箱地址，`sender_type=2` 时为邮箱域名。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sender: Option<String>,
    /// 发件人类型：1=邮箱地址，2=域名。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sender_type: Option<i32>,
}

/// 批量操作中失败的发件人。
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct UserSenderFailedItem {
    /// 失败的发件人地址或域名。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sender: Option<String>,
    /// 失败原因码。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason_code: Option<String>,
}

/// 用户级信任/拦截名单条目。
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct UserSenderRecord {
    /// 发件人地址或域名。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sender: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn user_sender_item_allows_sender_type_to_be_omitted_without_null() {
        let item = serde_json::from_value::<UserSenderItem>(json!({"sender": "foo@bar.com"}))
            .expect("官方 schema 允许省略 sender_type");
        assert_eq!(
            serde_json::to_value(item).expect("序列化应成功"),
            json!({"sender": "foo@bar.com"})
        );
    }

    #[test]
    fn user_sender_item_allows_sender_to_be_omitted_without_null() {
        let item = serde_json::from_value::<UserSenderItem>(json!({"sender_type": 2}))
            .expect("官方 schema 允许省略 sender");
        assert_eq!(
            serde_json::to_value(item).expect("序列化应成功"),
            json!({"sender_type": 2})
        );
    }
}
