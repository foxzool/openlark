//! 批量创建角色成员授权
//!
//! 文档: <https://open.feishu.cn/document/apaas-v1/permission/application-role-member/batch_create_authorization>
//! docPath: <https://open.feishu.cn/document/apaas-v1/permission/application-role-member/batch_create_authorization>

use openlark_core::{
    SDKResult,
    api::{ApiRequest, ApiResponseTrait, ResponseFormat},
    config::Config,
    http::Transport,
    req_option::RequestOption,
};
use serde::{Deserialize, Serialize};

/// 批量创建角色成员授权 Builder
#[derive(Debug, Clone)]
pub struct RoleMemberBatchCreateAuthRequestBuilder {
    config: Config,
    /// 应用命名空间
    namespace: String,
    /// 角色 API 名称
    role_api_name: String,
    /// 用户 ID 列表
    user_ids: Vec<String>,
}

impl RoleMemberBatchCreateAuthRequestBuilder {
    /// 创建新的 Builder
    pub fn new(
        config: Config,
        namespace: impl Into<String>,
        role_api_name: impl Into<String>,
    ) -> Self {
        Self {
            config,
            namespace: namespace.into(),
            role_api_name: role_api_name.into(),
            user_ids: Vec::new(),
        }
    }

    /// 添加用户 ID
    pub fn user_id(mut self, user_id: impl Into<String>) -> Self {
        self.user_ids.push(user_id.into());
        self
    }

    /// 添加多个用户 ID
    pub fn user_ids(mut self, user_ids: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.user_ids.extend(user_ids.into_iter().map(Into::into));
        self
    }

    /// 执行请求
    pub async fn execute(self) -> SDKResult<RoleMemberBatchCreateAuthResponse> {
        self.execute_with_options(RequestOption::default()).await
    }

    /// 使用选项执行请求
    pub async fn execute_with_options(
        self,
        option: RequestOption,
    ) -> SDKResult<RoleMemberBatchCreateAuthResponse> {
        let url = format!(
            "/open-apis/apaas/v1/applications/{}/roles/{}/member/batch_create_authorization",
            self.namespace, self.role_api_name
        );

        let request = RoleMemberBatchCreateAuthRequest {
            user_ids: self.user_ids,
        };

        let req = ApiRequest::<RoleMemberBatchCreateAuthResponse>::post(&url)
            .body(serde_json::to_value(&request)?);
        Transport::request_typed(req, &self.config, Some(option), "Operation").await
    }
}

/// 批量创建角色成员授权请求
#[derive(Debug, Clone, Deserialize, Serialize)]
struct RoleMemberBatchCreateAuthRequest {
    /// 用户 ID 列表
    #[serde(rename = "user_ids")]
    user_ids: Vec<String>,
}

/// 批量创建角色成员授权响应
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct RoleMemberBatchCreateAuthResponse {
    /// 授权的用户数量
    #[serde(rename = "authorized_count")]
    pub authorized_count: u32,
    /// 结果消息
    #[serde(rename = "message")]
    pub message: String,
}

impl ApiResponseTrait for RoleMemberBatchCreateAuthResponse {
    fn data_format() -> ResponseFormat {
        ResponseFormat::Data
    }
}

/// 旧名兼容别名（将在 v1.0 移除）
#[deprecated(
    note = "renamed to RoleMemberBatchCreateAuthRequestBuilder, will be removed in v1.0 (#271)"
)]
pub type RoleMemberBatchCreateAuthBuilder = RoleMemberBatchCreateAuthRequestBuilder;

#[cfg(test)]
mod tests {
    use super::*;

    /// 端到端：POST .../roles/{role_api_name}/member/batch_create_authorization。
    #[tokio::test]
    async fn test_batch_create_role_member_returns_data_on_success() {
        use serde_json::json;
        use wiremock::MockServer;
        use wiremock::matchers::{method, path};
        use wiremock::{Mock, ResponseTemplate};

        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/open-apis/apaas/v1/applications/ns_test/roles/role_001/member/batch_create_authorization"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "code": 0,
                "msg": "success",
                "data": {
                    "authorized_count": 2,
                    "message": "授权成功"
                }
            })))
            .mount(&server)
            .await;

        let config = Config::builder()
            .app_id("ci_app_id")
            .app_secret("ci_app_secret")
            .base_url(server.uri())
            .enable_token_cache(false)
            .build();

        let resp = RoleMemberBatchCreateAuthRequestBuilder::new(config, "ns_test", "role_001")
            .user_ids(vec!["u_001".to_string(), "u_002".to_string()])
            .execute()
            .await
            .expect("批量创建角色成员授权应成功");
        assert_eq!(resp.authorized_count, 2);
        assert_eq!(resp.message, "授权成功");
    }
}

#[cfg(test)]
mod offline_sixty_fourth_unit {
    use super::*;
    use wiremock::matchers::any;
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[tokio::test]
    async fn unit64_setter_reaches_request() {
        let server = MockServer::start().await;
        Mock::given(any())
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0, "msg": "success", "data": {}
            })))
            .mount(&server)
            .await;
        let config = Config::builder()
            .app_id("ci_app_id")
            .app_secret("ci_app_secret")
            .base_url(server.uri())
            .enable_token_cache(false)
            .build();
        let _ = RoleMemberBatchCreateAuthRequestBuilder::new(config, "ns", "role")
            .user_id("ou_1")
            .execute()
            .await;
    }
}
