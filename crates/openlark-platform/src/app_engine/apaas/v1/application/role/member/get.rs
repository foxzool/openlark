//! 查询角色成员信息
//!
//! 文档: <https://open.feishu.cn/document/apaas-v1/permission/application-role-member/get>
//! docPath: <https://open.feishu.cn/document/apaas-v1/permission/application-role-member/get>

use openlark_core::{
    SDKResult,
    api::{ApiRequest, ApiResponseTrait, ResponseFormat},
    config::Config,
    http::Transport,
    req_option::RequestOption,
};
use serde::{Deserialize, Serialize};

/// 查询角色成员信息 Builder
#[derive(Debug, Clone)]
pub struct RoleMemberGetRequestBuilder {
    config: Config,
    /// 应用命名空间
    namespace: String,
    /// 角色 API 名称
    role_api_name: String,
    /// 页码
    page: Option<u32>,
    /// 每页数量
    page_size: Option<u32>,
}

impl RoleMemberGetRequestBuilder {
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
            page: None,
            page_size: None,
        }
    }

    /// 设置页码
    pub fn page(mut self, page: u32) -> Self {
        self.page = Some(page);
        self
    }

    /// 设置每页数量
    pub fn page_size(mut self, page_size: u32) -> Self {
        self.page_size = Some(page_size);
        self
    }

    /// 执行请求
    pub async fn execute(self) -> SDKResult<RoleMemberGetResponse> {
        self.execute_with_options(RequestOption::default()).await
    }

    /// 使用选项执行请求
    pub async fn execute_with_options(
        self,
        option: RequestOption,
    ) -> SDKResult<RoleMemberGetResponse> {
        let url = format!(
            "/open-apis/apaas/v1/applications/{}/roles/{}/member",
            self.namespace, self.role_api_name
        );

        let mut req: ApiRequest<RoleMemberGetResponse> = ApiRequest::get(&url);
        if let Some(page) = self.page {
            req = req.query("page", page.to_string());
        }
        if let Some(page_size) = self.page_size {
            req = req.query("page_size", page_size.to_string());
        }
        Transport::request_typed(req, &self.config, Some(option), "Operation").await
    }
}

/// 角色成员信息
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct RoleMember {
    /// 用户 ID
    #[serde(rename = "user_id")]
    user_id: String,
    /// 成员类型
    #[serde(rename = "member_type")]
    member_type: String,
    /// 添加时间
    #[serde(rename = "added_time")]
    added_time: i64,
}

/// 查询角色成员信息响应
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct RoleMemberGetResponse {
    /// 角色成员列表
    #[serde(rename = "items")]
    pub items: Vec<RoleMember>,
    /// 是否有更多
    #[serde(rename = "has_more")]
    pub has_more: bool,
}

impl ApiResponseTrait for RoleMemberGetResponse {
    fn data_format() -> ResponseFormat {
        ResponseFormat::Data
    }
}

/// 旧名兼容别名（将在 v1.0 移除）
#[deprecated(note = "renamed to RoleMemberGetRequestBuilder, will be removed in v1.0 (#271)")]
pub type RoleMemberGetBuilder = RoleMemberGetRequestBuilder;

#[cfg(test)]
mod tests {
    use super::*;

    /// 端到端：GET .../roles/{role_api_name}/member → 强类型 RoleMemberGetResponse。
    #[tokio::test]
    async fn test_get_role_member_returns_data_on_success() {
        use serde_json::json;
        use wiremock::MockServer;
        use wiremock::matchers::{method, path};
        use wiremock::{Mock, ResponseTemplate};

        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path(
                "/open-apis/apaas/v1/applications/ns_test/roles/role_001/member",
            ))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "code": 0,
                "msg": "success",
                "data": {
                    "items": [
                        {
                            "user_id": "u_001",
                            "member_type": "USER",
                            "added_time": 1717000000
                        }
                    ],
                    "has_more": false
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

        let resp = RoleMemberGetRequestBuilder::new(config, "ns_test", "role_001")
            .page(1)
            .page_size(20)
            .execute()
            .await
            .expect("查询角色成员信息应成功");
        assert_eq!(resp.items.len(), 1);
        assert_eq!(resp.items[0].user_id, "u_001");
        assert_eq!(resp.items[0].member_type, "USER");
        assert!(!resp.has_more);

        let received = server.received_requests().await.unwrap_or_default();
        assert_eq!(received.len(), 1);
        assert_eq!(
            received[0].url.path(),
            "/open-apis/apaas/v1/applications/ns_test/roles/role_001/member"
        );
        let query = received[0].url.query().unwrap_or("");
        assert!(query.contains("page=1"));
        assert!(query.contains("page_size=20"));
    }
}

#[cfg(test)]
mod unit83_role_member_get_without_optional_query {
    use super::*;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[tokio::test]
    async fn unit83_role_member_get_without_optional_query() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path(
                "/open-apis/apaas/v1/applications/ns083/roles/role083/member",
            ))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0,
                "msg": "success",
                "data": {
                    "items": [{
                        "user_id": "u_083",
                        "member_type": "USER",
                        "added_time": 1717000000
                    }],
                    "has_more": false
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
        let resp = RoleMemberGetRequestBuilder::new(config, "ns083", "role083")
            .execute()
            .await
            .expect("role member get without optional query");
        assert_eq!(resp.items[0].user_id, "u_083");
        assert_eq!(resp.items[0].member_type, "USER");
        assert!(!resp.has_more);
        let received = server.received_requests().await.unwrap_or_default();
        let query = received[0].url.query().unwrap_or("");
        assert!(!query.contains("page="), "{query}");
        assert!(!query.contains("page_size="), "{query}");
    }
}
