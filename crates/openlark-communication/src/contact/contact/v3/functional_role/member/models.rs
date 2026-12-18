//! 角色成员相关模型（不算 API）

use std::collections::HashMap;

use openlark_core::api::{ApiResponseTrait, ResponseFormat};
use serde::{Deserialize, Serialize};

/// 角色成员信息（字段随文档演进，未显式建模字段使用 `extra` 透传）
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct FunctionalRoleMember {
    /// 用户 ID。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_id: Option<String>,
    /// 管理范围类型。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scope_type: Option<String>,
    /// 部门 ID 列表。
    #[serde(default)]
    pub department_ids: Vec<String>,
    /// 未显式建模的扩展字段。
    #[serde(default, flatten)]
    pub extra: HashMap<String, serde_json::Value>,
}

/// 查询角色下某个成员的管理范围响应 data
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct GetMemberResponse {
    /// 成员详情。
    pub member: FunctionalRoleMember,
}

impl ApiResponseTrait for GetMemberResponse {
    fn data_format() -> ResponseFormat {
        ResponseFormat::Data
    }
}

/// 查询角色下的所有成员信息响应 data
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ListMembersResponse {
    /// 成员列表。
    #[serde(default)]
    pub members: Vec<FunctionalRoleMember>,
    /// 分页标记。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page_token: Option<String>,
    /// 是否还有更多数据。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub has_more: Option<bool>,
    /// 未显式建模的扩展字段。
    #[serde(default, flatten)]
    pub extra: HashMap<String, serde_json::Value>,
}

impl ApiResponseTrait for ListMembersResponse {
    fn data_format() -> ResponseFormat {
        ResponseFormat::Data
    }
}

/// 批量操作结果项
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct MemberOperationResult {
    /// 用户 ID。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_id: Option<String>,
    /// 失败原因码。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<i32>,
    /// 未显式建模的扩展字段。
    #[serde(default, flatten)]
    pub extra: HashMap<String, serde_json::Value>,
}

/// 批量添加角色成员响应 data
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct BatchCreateMembersResponse {
    /// 批量创建结果列表。
    #[serde(default)]
    pub results: Vec<MemberOperationResult>,
    /// 未显式建模的扩展字段。
    #[serde(default, flatten)]
    pub extra: HashMap<String, serde_json::Value>,
}

impl ApiResponseTrait for BatchCreateMembersResponse {
    fn data_format() -> ResponseFormat {
        ResponseFormat::Data
    }
}

/// 批量设置角色成员管理范围响应 data
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct PatchMembersScopesResponse {
    /// 批量设置范围结果列表。
    #[serde(default)]
    pub results: Vec<MemberOperationResult>,
    /// 未显式建模的扩展字段。
    #[serde(default, flatten)]
    pub extra: HashMap<String, serde_json::Value>,
}

impl ApiResponseTrait for PatchMembersScopesResponse {
    fn data_format() -> ResponseFormat {
        ResponseFormat::Data
    }
}

/// 删除角色下的成员响应 data
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct BatchDeleteMembersResponse {
    /// 批量删除结果列表。
    #[serde(default)]
    pub result: Vec<MemberOperationResult>,
    /// 未显式建模的扩展字段。
    #[serde(default, flatten)]
    pub extra: HashMap<String, serde_json::Value>,
}

impl ApiResponseTrait for BatchDeleteMembersResponse {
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
        let member: FunctionalRoleMember = serde_json::from_value(serde_json::json!({
            "user_id": "ou", "scope_type": "All", "department_ids": ["od"], "extra_key": 1
        }))
        .unwrap();
        assert_eq!(member.user_id.as_deref(), Some("ou"));
        let got: GetMemberResponse =
            serde_json::from_value(serde_json::json!({"member": member})).unwrap();
        assert_eq!(got.member.scope_type.as_deref(), Some("All"));
        assert_eq!(GetMemberResponse::data_format(), ResponseFormat::Data);
        let list: ListMembersResponse = serde_json::from_value(serde_json::json!({
            "members": [got.member], "page_token": "p", "has_more": false
        }))
        .unwrap();
        assert_eq!(list.members.len(), 1);
        assert_eq!(ListMembersResponse::data_format(), ResponseFormat::Data);
        let result = MemberOperationResult {
            user_id: Some("ou".into()),
            reason: Some(1),
            extra: Default::default(),
        };
        let created: BatchCreateMembersResponse =
            serde_json::from_value(serde_json::json!({"results":[result]})).unwrap();
        assert_eq!(created.results.len(), 1);
        assert_eq!(
            BatchCreateMembersResponse::data_format(),
            ResponseFormat::Data
        );
        let patched: PatchMembersScopesResponse =
            serde_json::from_value(serde_json::json!({"results":[]})).unwrap();
        assert!(patched.results.is_empty());
        assert_eq!(
            PatchMembersScopesResponse::data_format(),
            ResponseFormat::Data
        );
        let deleted: BatchDeleteMembersResponse =
            serde_json::from_value(serde_json::json!({"result":[]})).unwrap();
        assert!(deleted.result.is_empty());
        assert_eq!(
            BatchDeleteMembersResponse::data_format(),
            ResponseFormat::Data
        );
    }
}
