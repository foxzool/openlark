//! 用户邮箱自动回复共享模型。

use serde::{Deserialize, Serialize};

/// 自动回复正文中通过 cid 引用的内联图片。
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct UserMailboxAutoReplyImage {
    /// 图片文件名。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub image_name: Option<String>,
    /// 图片文件的 file_key。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub file_key: Option<String>,
    /// 图片在 HTML 中的 cid。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cid: Option<String>,
    /// 图片大小，单位为字节。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub file_size: Option<String>,
}
