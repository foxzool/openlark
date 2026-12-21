//! 查询角色下某个成员的管理范围
//!
//! docPath: <https://open.feishu.cn/document/server-docs/contact-v3/functional_role-member/get>

use openlark_core::{
    SDKResult, api::ApiRequest, config::Config, http::Transport, validate_required,
};

use crate::{
    contact::contact::v3::{
        functional_role::member::models::GetMemberResponse, user::models::UserIdType,
    },
    endpoints::CONTACT_V3_FUNCTIONAL_ROLES,
};

/// 查询角色下某个成员的管理范围请求
///
/// 用于查询指定角色下某个成员的管理范围信息。
///
/// # 字段说明
///
/// - `config`: 配置信息
/// - `role_id`: 角色 ID，必填
/// - `member_id`: 成员 ID，必填
/// - `user_id_type`: 用户 ID 类型（可选）
///
/// # 示例
///
/// ```rust,ignore
/// let request = GetRoleMemberRequest::new(config)
///     .role_id("role_xxx")
///     .member_id("user_xxx")
///     .user_id_type(UserIdType::OpenId);
/// ```
pub struct GetRoleMemberRequest {
    /// 配置信息。
    config: Config,
    /// 角色 ID。
    role_id: String,
    /// 成员 ID。
    member_id: String,
    /// 用户 ID 类型。
    user_id_type: Option<UserIdType>,
}

impl GetRoleMemberRequest {
    /// 创建新的请求构建器。
    pub fn new(config: Config) -> Self {
        Self {
            config,
            role_id: String::new(),
            member_id: String::new(),
            user_id_type: None,
        }
    }

    /// 角色 ID（路径参数）
    pub fn role_id(mut self, role_id: impl Into<String>) -> Self {
        self.role_id = role_id.into();
        self
    }

    /// 成员 ID（路径参数）
    pub fn member_id(mut self, member_id: impl Into<String>) -> Self {
        self.member_id = member_id.into();
        self
    }

    /// 用户 ID 类型（查询参数，可选）
    pub fn user_id_type(mut self, user_id_type: UserIdType) -> Self {
        self.user_id_type = Some(user_id_type);
        self
    }

    /// 执行请求
    ///
    /// docPath: <https://open.feishu.cn/document/server-docs/contact-v3/functional_role-member/get>
    pub async fn execute(self) -> SDKResult<GetMemberResponse> {
        self.execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
    }

    /// 使用指定请求选项执行请求。
    pub async fn execute_with_options(
        self,
        option: openlark_core::req_option::RequestOption,
    ) -> SDKResult<GetMemberResponse> {
        // === 必填字段验证 ===
        validate_required!(self.role_id, "role_id 不能为空");
        validate_required!(self.member_id, "member_id 不能为空");

        // url: GET:/open-apis/contact/v3/functional_roles/:role_id/members/:member_id
        let mut req: ApiRequest<GetMemberResponse> = ApiRequest::get(format!(
            "{}/{}/members/{}",
            CONTACT_V3_FUNCTIONAL_ROLES, self.role_id, self.member_id
        ));

        if let Some(user_id_type) = self.user_id_type {
            req = req.query("user_id_type", user_id_type.as_str());
        }
        Transport::request_typed(
            req,
            &self.config,
            Some(option),
            "查询角色下某个成员的管理范围",
        )
        .await
    }
}

#[cfg(test)]
#[allow(unused_imports)]
mod tests {
    use super::*;

    #[test]
    fn test_get_role_member_request_builder() {
        let config = Config::default();
        let request = GetRoleMemberRequest::new(config)
            .role_id("role_xxx")
            .member_id("user_xxx");
        assert_eq!(request.role_id, "role_xxx");
        assert_eq!(request.member_id, "user_xxx");
    }

    #[test]
    fn test_get_role_member_request_with_user_id_type() {
        let config = Config::default();
        let request = GetRoleMemberRequest::new(config)
            .role_id("role_xxx")
            .member_id("user_xxx")
            .user_id_type(UserIdType::OpenId);
        assert_eq!(request.user_id_type, Some(UserIdType::OpenId));
    }

    #[test]
    fn test_get_role_member_request_default_values() {
        let config = Config::default();
        let request = GetRoleMemberRequest::new(config);
        assert_eq!(request.role_id, "");
        assert_eq!(request.member_id, "");
        assert_eq!(request.user_id_type, None);
    }

    #[test]
    fn test_get_role_member_request_with_all_options() {
        let config = Config::default();
        let request = GetRoleMemberRequest::new(config)
            .role_id("role_123")
            .member_id("user_456")
            .user_id_type(UserIdType::UnionId);
        assert_eq!(request.role_id, "role_123");
        assert_eq!(request.member_id, "user_456");
        assert_eq!(request.user_id_type, Some(UserIdType::UnionId));
    }

    #[test]
    fn test_get_role_member_request_with_union_id_type() {
        let config = Config::default();
        let request = GetRoleMemberRequest::new(config)
            .role_id("role_xxx")
            .member_id("user_xxx")
            .user_id_type(UserIdType::UnionId);
        assert_eq!(request.user_id_type, Some(UserIdType::UnionId));
    }
}

#[cfg(test)]
mod offline_twenty_eighth_unit {
    use super::*;
    use wiremock::matchers::{method, path_regex};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[tokio::test]
    async fn offline_functional_role_member_get() {
        let config = Config::builder().app_id("ci").app_secret("ci").build();
        assert!(
            GetRoleMemberRequest::new(config.clone())
                .execute()
                .await
                .is_err()
        );
        assert!(
            GetRoleMemberRequest::new(config)
                .role_id("r1")
                .execute()
                .await
                .is_err()
        );
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path_regex(
                r"^/open-apis/contact/v3/functional_roles/r1/members/u1",
            ))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0, "msg": "success",
                "data": { "member": { "user_id": "u1", "department_ids": [] } }
            })))
            .mount(&server)
            .await;
        let config = Config::builder()
            .app_id("ci")
            .app_secret("ci")
            .base_url(server.uri())
            .enable_token_cache(false)
            .build();
        GetRoleMemberRequest::new(config.clone())
            .role_id("r1")
            .member_id("u1")
            .user_id_type(UserIdType::OpenId)
            .execute()
            .await
            .expect("get");
        GetRoleMemberRequest::new(config)
            .role_id("r1")
            .member_id("u1")
            .execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
            .expect("options");
    }
}
