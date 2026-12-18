/// Drive Permission API 数据模型
///
/// 提供权限管理相关的数据结构，支持权限设置、权限验证和所有者转移。
use openlark_core::api::{ApiResponseTrait, ResponseFormat};
use serde::{Deserialize, Serialize};

/// 判断协作者是否有某权限请求
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct CheckMemberPermissionRequest {
    /// 文件token
    pub file_token: String,
    /// 权限类型
    pub permission: String,
    /// 用户ID类型
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_id_type: Option<String>,
    /// 用户ID
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_id: Option<String>,
}

impl CheckMemberPermissionRequest {
    /// 验证请求参数
    pub fn validate(&self) -> openlark_core::SDKResult<()> {
        use openlark_core::validate_required;
        validate_required!(self.file_token, "文件token不能为空");
        validate_required!(self.permission, "权限类型不能为空");
        Ok(())
    }
}

/// 判断协作者是否有某权限响应
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct CheckMemberPermissionResponse {
    /// 是否有权限
    #[serde(skip_serializing_if = "Option::is_none")]
    pub permitted: Option<bool>,
}

impl ApiResponseTrait for CheckMemberPermissionResponse {
    fn data_format() -> ResponseFormat {
        ResponseFormat::Data
    }
}

/// 转移拥有者请求
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct TransferOwnerRequest {
    /// 文件token
    pub file_token: String,
    /// 新拥有者用户ID
    pub user_id: String,
    /// 用户ID类型
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_id_type: Option<String>,
}

impl TransferOwnerRequest {
    /// 验证请求参数
    pub fn validate(&self) -> openlark_core::SDKResult<()> {
        use openlark_core::validate_required;
        validate_required!(self.file_token, "文件token不能为空");
        validate_required!(self.user_id, "用户ID不能为空");
        Ok(())
    }
}

/// 转移拥有者响应
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct TransferOwnerResponse {
    /// 是否成功
    #[serde(skip_serializing_if = "Option::is_none")]
    pub success: Option<bool>,
}

impl ApiResponseTrait for TransferOwnerResponse {
    fn data_format() -> ResponseFormat {
        ResponseFormat::Data
    }
}

/// 获取云文档权限设置V2请求
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct GetPublicPermissionRequest {
    /// 文件token
    pub file_token: String,
}

impl GetPublicPermissionRequest {
    /// 验证请求参数
    pub fn validate(&self) -> openlark_core::SDKResult<()> {
        use openlark_core::validate_required;
        validate_required!(self.file_token, "文件token不能为空");
        Ok(())
    }
}

/// 获取云文档权限设置V2响应
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct GetPublicPermissionResponse {
    /// 公共权限信息
    #[serde(skip_serializing_if = "Option::is_none")]
    pub public_permission: Option<PublicPermission>,
}

impl ApiResponseTrait for GetPublicPermissionResponse {
    fn data_format() -> ResponseFormat {
        ResponseFormat::Data
    }
}

/// 公共权限设置
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct PublicPermission {
    /// 是否允许公开访问
    #[serde(skip_serializing_if = "Option::is_none")]
    pub external_access_enabled: Option<bool>,
    /// 公开链接
    #[serde(skip_serializing_if = "Option::is_none")]
    pub share_url: Option<String>,
    /// 权限类型
    #[serde(skip_serializing_if = "Option::is_none")]
    pub permission: Option<String>,
    /// 是否需要密码
    #[serde(skip_serializing_if = "Option::is_none")]
    pub password_protected: Option<bool>,
    /// 过期时间
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expire_time: Option<String>,
    /// 允许评论
    #[serde(skip_serializing_if = "Option::is_none")]
    pub allow_comment: Option<bool>,
    /// 允许复制
    #[serde(skip_serializing_if = "Option::is_none")]
    pub allow_copy: Option<bool>,
    /// 允许打印
    #[serde(skip_serializing_if = "Option::is_none")]
    pub allow_print: Option<bool>,
}

/// 用户权限信息
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct UserPermission {
    /// 用户ID
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_id: Option<String>,
    /// 用户名
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// 权限类型
    #[serde(skip_serializing_if = "Option::is_none")]
    pub permission: Option<String>,
    /// 是否为拥有者
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_owner: Option<bool>,
}

#[cfg(test)]
mod offline_next_unit {
    use super::*;
    use openlark_core::api::{ApiResponseTrait, ResponseFormat};

    #[test]
    fn offline_model_round_trip() {
        let check = CheckMemberPermissionRequest {
            file_token: "tok".into(),
            permission: "view".into(),
            user_id_type: Some("open_id".into()),
            user_id: Some("ou".into()),
        };
        assert!(check.validate().is_ok());
        assert!(
            CheckMemberPermissionRequest {
                file_token: "".into(),
                permission: "view".into(),
                user_id_type: None,
                user_id: None
            }
            .validate()
            .is_err()
        );
        assert!(
            CheckMemberPermissionRequest {
                file_token: "tok".into(),
                permission: "".into(),
                user_id_type: None,
                user_id: None
            }
            .validate()
            .is_err()
        );
        let resp: CheckMemberPermissionResponse =
            serde_json::from_str(r#"{"permitted":true}"#).unwrap();
        assert_eq!(resp.permitted, Some(true));
        assert_eq!(
            CheckMemberPermissionResponse::data_format(),
            ResponseFormat::Data
        );
        let transfer = TransferOwnerRequest {
            file_token: "tok".into(),
            user_id: "ou".into(),
            user_id_type: None,
        };
        assert!(transfer.validate().is_ok());
        assert!(
            TransferOwnerRequest {
                file_token: "".into(),
                user_id: "ou".into(),
                user_id_type: None
            }
            .validate()
            .is_err()
        );
        assert!(
            TransferOwnerRequest {
                file_token: "tok".into(),
                user_id: "".into(),
                user_id_type: None
            }
            .validate()
            .is_err()
        );
        let transferred: TransferOwnerResponse =
            serde_json::from_str(r#"{"success":true}"#).unwrap();
        assert_eq!(transferred.success, Some(true));
        assert_eq!(TransferOwnerResponse::data_format(), ResponseFormat::Data);
        let get = GetPublicPermissionRequest {
            file_token: "tok".into(),
        };
        assert!(get.validate().is_ok());
        assert!(
            GetPublicPermissionRequest {
                file_token: " ".into()
            }
            .validate()
            .is_err()
        );
        let public: GetPublicPermissionResponse = serde_json::from_value(serde_json::json!({
            "public_permission": {
                "external_access_enabled": true,
                "share_url": "https://example.com",
                "permission": "view",
                "password_protected": false,
                "expire_time": "1",
                "allow_comment": true,
                "allow_copy": true,
                "allow_print": false
            }
        }))
        .unwrap();
        assert_eq!(
            public.public_permission.unwrap().permission.as_deref(),
            Some("view")
        );
        assert_eq!(
            GetPublicPermissionResponse::data_format(),
            ResponseFormat::Data
        );
        let user: UserPermission = serde_json::from_value(serde_json::json!({
            "user_id":"ou","name":"张三","permission":"edit","is_owner":false
        }))
        .unwrap();
        assert_eq!(user.name.as_deref(), Some("张三"));
    }
}
