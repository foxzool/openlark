//! 更新用户组
//!
//! docPath: <https://open.feishu.cn/document/server-docs/contact-v3/group/patch>

use openlark_core::{
    SDKResult, api::ApiRequest, config::Config, http::Transport, validate_required,
};
use serde::{Deserialize, Serialize};

use crate::{
    common::{api_utils::serialize_params, models::EmptyData},
    contact::contact::v3::user::models::{DepartmentIdType, UserIdType},
    endpoints::CONTACT_V3_GROUP,
};

/// 更新用户组请求体
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct PatchGroupBody {
    /// 用户组名称。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// 用户组描述。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
}

impl PatchGroupBody {
    /// 创建空的用户组更新请求体。
    pub fn new() -> Self {
        Self::default()
    }

    /// 设置用户组名称。
    /// 设置用户组名称。
    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = Some(name.into());
        self
    }

    /// 设置用户组描述。
    /// 设置用户组描述。
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }
}

/// 更新用户组请求
///
/// 用于更新用户组的部分信息。
///
/// # 字段说明
///
/// - `config`: 配置信息
/// - `group_id`: 用户组 ID，必填
/// - `user_id_type`: 用户 ID 类型（可选）
/// - `department_id_type`: 部门 ID 类型（可选）
///
/// # 请求体字段
///
/// - `name`: 用户组名称（可选）
/// - `description`: 用户组描述（可选）
///
/// # 示例
///
/// ```rust,ignore
/// let body = PatchGroupBody::new()
///     .name("新用户组名称");
/// let request = PatchGroupRequest::new(config)
///     .group_id("group_xxx")
///     .user_id_type(UserIdType::OpenId);
/// ```
pub struct PatchGroupRequest {
    config: Config,
    group_id: String,
    user_id_type: Option<UserIdType>,
    department_id_type: Option<DepartmentIdType>,
}

impl PatchGroupRequest {
    /// 创建新的请求构建器。
    pub fn new(config: Config) -> Self {
        Self {
            config,
            group_id: String::new(),
            user_id_type: None,
            department_id_type: None,
        }
    }

    /// 用户组 ID（路径参数）
    pub fn group_id(mut self, group_id: impl Into<String>) -> Self {
        self.group_id = group_id.into();
        self
    }

    /// 用户 ID 类型（查询参数，可选）
    pub fn user_id_type(mut self, user_id_type: UserIdType) -> Self {
        self.user_id_type = Some(user_id_type);
        self
    }

    /// 部门 ID 类型（查询参数，可选）
    pub fn department_id_type(mut self, department_id_type: DepartmentIdType) -> Self {
        self.department_id_type = Some(department_id_type);
        self
    }

    /// 执行请求
    ///
    /// docPath: <https://open.feishu.cn/document/server-docs/contact-v3/group/patch>
    pub async fn execute(self, body: PatchGroupBody) -> SDKResult<EmptyData> {
        self.execute_with_options(body, openlark_core::req_option::RequestOption::default())
            .await
    }

    /// 使用指定请求选项执行请求。
    /// 使用指定请求选项执行请求。
    pub async fn execute_with_options(
        self,
        body: PatchGroupBody,
        option: openlark_core::req_option::RequestOption,
    ) -> SDKResult<EmptyData> {
        // === 必填字段验证 ===
        validate_required!(self.group_id, "group_id 不能为空");

        // url: PATCH:/open-apis/contact/v3/group/:group_id
        let mut req: ApiRequest<EmptyData> =
            ApiRequest::patch(format!("{}/{}", CONTACT_V3_GROUP, self.group_id))
                .body(serialize_params(&body, "更新用户组")?);

        if let Some(user_id_type) = self.user_id_type {
            req = req.query("user_id_type", user_id_type.as_str());
        }
        if let Some(department_id_type) = self.department_id_type {
            req = req.query("department_id_type", department_id_type.as_str());
        }

        Transport::request_typed(req, &self.config, Some(option), "更新用户组").await
    }
}

#[cfg(test)]
#[allow(unused_imports)]
mod tests {
    use super::*;

    #[test]
    fn test_patch_group_request_builder() {
        let config = Config::default();
        let request = PatchGroupRequest::new(config).group_id("group_xxx");
        assert_eq!(request.group_id, "group_xxx");
    }

    #[test]
    fn test_patch_group_request_with_user_id_type() {
        let config = Config::default();
        let request = PatchGroupRequest::new(config)
            .group_id("group_xxx")
            .user_id_type(UserIdType::OpenId);
        assert_eq!(request.user_id_type, Some(UserIdType::OpenId));
    }

    #[test]
    fn test_patch_group_body_builder() {
        let body = PatchGroupBody::new().name("新名称");
        assert_eq!(body.name, Some("新名称".to_string()));
    }

    #[test]
    fn test_patch_group_request_default_values() {
        let config = Config::default();
        let request = PatchGroupRequest::new(config);
        assert_eq!(request.group_id, "");
        assert_eq!(request.user_id_type, None);
        assert_eq!(request.department_id_type, None);
    }

    #[test]
    fn test_patch_group_request_with_all_options() {
        let config = Config::default();
        let request = PatchGroupRequest::new(config)
            .group_id("group_123")
            .user_id_type(UserIdType::UnionId)
            .department_id_type(DepartmentIdType::DepartmentId);
        assert_eq!(request.group_id, "group_123");
        assert_eq!(request.user_id_type, Some(UserIdType::UnionId));
        assert_eq!(
            request.department_id_type,
            Some(DepartmentIdType::DepartmentId)
        );
    }
}

#[cfg(test)]
mod offline_twenty_ninth_unit {
    use super::*;
    use wiremock::matchers::{method, path_regex};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[tokio::test]
    async fn offline_group_patch() {
        let config = Config::builder().app_id("ci").app_secret("ci").build();
        assert!(
            PatchGroupRequest::new(config)
                .execute(PatchGroupBody::new())
                .await
                .is_err()
        );
        let server = MockServer::start().await;
        Mock::given(method("PATCH"))
            .and(path_regex(r"^/open-apis/contact/v3/group/g1"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0, "msg": "success", "data": {}
            })))
            .mount(&server)
            .await;
        let config = Config::builder()
            .app_id("ci")
            .app_secret("ci")
            .base_url(server.uri())
            .enable_token_cache(false)
            .build();
        let body = PatchGroupBody::new().name("新名称").description("描述");
        PatchGroupRequest::new(config.clone())
            .group_id("g1")
            .user_id_type(UserIdType::OpenId)
            .department_id_type(DepartmentIdType::OpenDepartmentId)
            .execute(body.clone())
            .await
            .expect("patch");
        PatchGroupRequest::new(config)
            .group_id("g1")
            .execute_with_options(body, openlark_core::req_option::RequestOption::default())
            .await
            .expect("options");
    }
}
