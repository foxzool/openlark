//! 群公告相关模型（不算 API）

use openlark_core::api::{ApiResponseTrait, ResponseFormat};
use serde::{Deserialize, Serialize};

/// 获取群公告信息响应 data
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct GetChatAnnouncementResponse {
    /// 公告内容。
    pub content: String,
    /// 公告版本号。
    pub revision: String,
    /// 创建时间。
    pub create_time: String,
    /// 更新时间。
    pub update_time: String,
    /// 创建者 ID 类型。
    pub owner_id_type: String,
    /// 创建者 ID。
    pub owner_id: String,
    /// 更新者 ID 类型。
    pub modifier_id_type: String,
    /// 更新者 ID。
    pub modifier_id: String,
}

impl ApiResponseTrait for GetChatAnnouncementResponse {
    fn data_format() -> ResponseFormat {
        ResponseFormat::Data
    }
}

/// 更新群公告信息请求体
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct PatchChatAnnouncementBody {
    /// 当前公告版本号。
    pub revision: String,
    /// 公告内容编辑指令列表。
    pub requests: Vec<String>,
}

#[cfg(test)]
mod offline_next_unit {
    use super::*;
    use openlark_core::api::{ApiResponseTrait, ResponseFormat};

    #[test]
    fn offline_model_round_trip() {
        let ann: GetChatAnnouncementResponse = serde_json::from_value(serde_json::json!({
            "content": "公告", "revision": "1", "create_time": "1", "update_time": "2",
            "owner_id_type": "open_id", "owner_id": "ou",
            "modifier_id_type": "open_id", "modifier_id": "ou"
        }))
        .unwrap();
        assert_eq!(ann.content, "公告");
        assert_eq!(
            GetChatAnnouncementResponse::data_format(),
            ResponseFormat::Data
        );
        let body: PatchChatAnnouncementBody =
            serde_json::from_str(r#"{"revision":"1","requests":["{}"]}"#).unwrap();
        assert_eq!(body.requests.len(), 1);
    }
}
