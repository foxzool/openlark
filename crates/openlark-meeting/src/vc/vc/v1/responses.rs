//! 会议相关响应结构
//!
//! 定义视频会议 API 的响应数据类型。

use openlark_core::api::{ApiResponseTrait, ResponseFormat};
use serde::{Deserialize, Serialize};

/// 创建会议室响应。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateRoomResponse {
    /// 新创建的会议室 ID。
    pub room_id: String,
}

impl ApiResponseTrait for CreateRoomResponse {
    fn data_format() -> ResponseFormat {
        ResponseFormat::Data
    }
}

/// 查询会议室详情请求参数。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetRoomRequest {
    /// 用户 ID 类型。
    pub user_id_type: Option<String>,
    /// 用户 ID。
    pub user_id: Option<String>,
}

/// 查询会议室详情响应。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetRoomResponse {
    /// 会议室 ID。
    pub room_id: String,
    /// 会议室名称。
    pub room_name: String,
    /// 容量。
    pub capacity: u32,
    /// 设备列表。
    pub devices: Option<Vec<DeviceInfo>>,
    /// 楼层。
    pub floor: Option<String>,
    /// 描述。
    pub description: Option<String>,
}

impl ApiResponseTrait for GetRoomResponse {
    fn data_format() -> ResponseFormat {
        ResponseFormat::Data
    }
}

/// 会议室设备信息。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeviceInfo {
    /// 设备 ID。
    pub device_id: String,
    /// 设备名称。
    pub device_name: String,
    /// 设备类型。
    pub device_type: String,
}

/// 查询会议室列表响应。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ListRoomResponse {
    /// 会议室列表。
    pub rooms: Vec<RoomInfo>,
    /// 是否还有更多数据。
    pub has_more: Option<bool>,
    /// 分页令牌。
    pub page_token: Option<String>,
}

impl ApiResponseTrait for ListRoomResponse {
    fn data_format() -> ResponseFormat {
        ResponseFormat::Data
    }
}

/// 会议室摘要信息。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RoomInfo {
    /// 会议室 ID。
    pub room_id: String,
    /// 会议室名称。
    pub room_name: String,
    /// 容量。
    pub capacity: u32,
    /// 状态。
    pub status: String,
}

/// 批量查询会议室响应。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MgetRoomResponse {
    /// 批量查询返回的会议室列表。
    pub rooms: Vec<RoomInfo>,
}

impl ApiResponseTrait for MgetRoomResponse {
    fn data_format() -> ResponseFormat {
        ResponseFormat::Data
    }
}

/// 更新会议室响应。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PatchRoomResponse {
    /// 更新后的会议室 ID。
    pub room_id: String,
}

impl ApiResponseTrait for PatchRoomResponse {
    fn data_format() -> ResponseFormat {
        ResponseFormat::Data
    }
}

/// 搜索会议室响应。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchRoomResponse {
    /// 搜索结果列表。
    pub rooms: Vec<RoomInfo>,
    /// 是否还有更多数据。
    pub has_more: Option<bool>,
    /// 分页令牌。
    pub page_token: Option<String>,
}

impl ApiResponseTrait for SearchRoomResponse {
    fn data_format() -> ResponseFormat {
        ResponseFormat::Data
    }
}

/// 删除会议室响应。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeleteRoomResponse {}

impl ApiResponseTrait for DeleteRoomResponse {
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
        let created: CreateRoomResponse = serde_json::from_str(r#"{"room_id":"r"}"#).unwrap();
        assert_eq!(created.room_id, "r");
        assert_eq!(CreateRoomResponse::data_format(), ResponseFormat::Data);
        let req: GetRoomRequest =
            serde_json::from_str(r#"{"user_id_type":"open_id","user_id":"ou"}"#).unwrap();
        assert_eq!(req.user_id.as_deref(), Some("ou"));
        let room: GetRoomResponse = serde_json::from_value(serde_json::json!({
            "room_id":"r","room_name":"会议室","capacity":8,
            "devices":[{"device_id":"d","device_name":"屏","device_type":"display"}],
            "floor":"3","description":"说明"
        }))
        .unwrap();
        assert_eq!(room.devices.unwrap()[0].device_name, "屏");
        assert_eq!(GetRoomResponse::data_format(), ResponseFormat::Data);
        let list: ListRoomResponse = serde_json::from_value(serde_json::json!({
            "rooms":[{"room_id":"r","room_name":"会议室","capacity":8,"status":"free"}],
            "has_more": false, "page_token": null
        }))
        .unwrap();
        assert_eq!(list.rooms[0].status, "free");
        assert_eq!(ListRoomResponse::data_format(), ResponseFormat::Data);
        let mget: MgetRoomResponse =
            serde_json::from_value(serde_json::json!({"rooms":[]})).unwrap();
        assert!(mget.rooms.is_empty());
        assert_eq!(MgetRoomResponse::data_format(), ResponseFormat::Data);
        let patch: PatchRoomResponse = serde_json::from_str(r#"{"room_id":"r"}"#).unwrap();
        assert_eq!(patch.room_id, "r");
        assert_eq!(PatchRoomResponse::data_format(), ResponseFormat::Data);
        let search: SearchRoomResponse = serde_json::from_value(serde_json::json!({
            "rooms":[], "has_more": false, "page_token": null
        }))
        .unwrap();
        assert_eq!(search.has_more, Some(false));
        assert_eq!(SearchRoomResponse::data_format(), ResponseFormat::Data);
        let _: DeleteRoomResponse = serde_json::from_str("{}").unwrap();
        assert_eq!(DeleteRoomResponse::data_format(), ResponseFormat::Data);
    }
}
