//! 批量消息相关模型（不算 API）

use openlark_core::api::{ApiResponseTrait, ResponseFormat};
use serde::{Deserialize, Serialize};

/// 批量消息推送与阅读情况
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct BatchMessageReadUser {
    /// 已读人数。
    pub read_count: String,
    /// 推送总人数。
    pub total_count: String,
}

/// 查询批量消息推送和阅读人数响应 data
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct BatchMessageReadUserResponse {
    /// 推送与阅读统计。
    pub read_user: BatchMessageReadUser,
}

impl ApiResponseTrait for BatchMessageReadUserResponse {
    fn data_format() -> ResponseFormat {
        ResponseFormat::Data
    }
}

#[cfg(test)]
mod offline_next_unit {
    use super::*;
    use openlark_core::api::{ApiResponseTrait, ResponseFormat};

    #[test]
    fn offline_model_round_trip() {
        let resp: BatchMessageReadUserResponse = serde_json::from_value(serde_json::json!({
            "read_user": {"read_count": "1", "total_count": "2"}
        }))
        .unwrap();
        assert_eq!(resp.read_user.total_count, "2");
        assert_eq!(
            BatchMessageReadUserResponse::data_format(),
            ResponseFormat::Data
        );
    }
}
