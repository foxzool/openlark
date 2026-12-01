//! 用户邮箱信任/拦截发件人共享模型。

use serde::{Deserialize, Serialize};

/// 待加入信任/拦截名单的发件人。
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct UserSenderItem {
    /// 发件人地址；`sender_type=1` 时为完整邮箱地址，`sender_type=2` 时为邮箱域名。
    pub sender: String,
    /// 发件人类型：1=邮箱地址，2=域名。
    pub sender_type: i32,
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
