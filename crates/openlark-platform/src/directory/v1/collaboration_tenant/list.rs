//! 管理员获取所有关联组织列表
//!
//! 文档: <https://open.feishu.cn/document/trust_party-v1/-collaboraiton-organization/list-2>
//! docPath: <https://open.feishu.cn/document/trust_party-v1/-collaboraiton-organization/list-2>

use openlark_core::{
    SDKResult,
    api::{ApiRequest, ApiResponseTrait, ResponseFormat},
    config::Config,
    http::Transport,
    req_option::RequestOption,
};
use serde::{Deserialize, Serialize};

/// 管理员获取所有关联组织列表 Builder
#[derive(Debug, Clone)]
pub struct CollaborationTenantListRequestBuilder {
    config: Config,
}

impl CollaborationTenantListRequestBuilder {
    /// 创建新的 Builder
    pub fn new(config: Config) -> Self {
        Self { config }
    }

    /// 执行请求
    pub async fn execute(self) -> SDKResult<CollaborationTenantListResponse> {
        self.execute_with_options(RequestOption::default()).await
    }

    /// 使用选项执行请求
    pub async fn execute_with_options(
        self,
        option: RequestOption,
    ) -> SDKResult<CollaborationTenantListResponse> {
        let url = "/open-apis/directory/v1/collaboration_tenants".to_string();

        let req: ApiRequest<CollaborationTenantListResponse> = ApiRequest::get(&url);
        Transport::request_typed(req, &self.config, Some(option), "Operation").await
    }
}

/// 关联组织信息
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct CollaborationTenantInfo {
    /// 租户 ID
    #[serde(rename = "tenant_id")]
    tenant_id: String,
    /// 租户名称
    #[serde(rename = "tenant_name")]
    tenant_name: String,
    /// 租户类型
    #[serde(rename = "tenant_type")]
    tenant_type: String,
    /// 创建时间
    #[serde(rename = "created_at")]
    created_at: i64,
}

/// 管理员获取所有关联组织列表响应
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct CollaborationTenantListResponse {
    /// 关联组织列表
    #[serde(rename = "items")]
    pub items: Vec<CollaborationTenantInfo>,
}

impl ApiResponseTrait for CollaborationTenantListResponse {
    fn data_format() -> ResponseFormat {
        ResponseFormat::Data
    }
}

/// 旧名兼容别名（将在 v1.0 移除）
#[deprecated(
    note = "renamed to CollaborationTenantListRequestBuilder, will be removed in v1.0 (#271)"
)]
pub type CollaborationTenantListBuilder = CollaborationTenantListRequestBuilder;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_builder_basic() {
        let config = openlark_core::config::Config::builder()
            .app_id("test_app")
            .app_secret("test_secret")
            .build();
        let request = CollaborationTenantListRequestBuilder::new(config.clone());
        let _ = request;
    }
}

#[cfg(test)]
mod offline_fortieth_unit {
    use super::*;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[tokio::test]
    async fn offline_collaboration_tenant_list() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/open-apis/directory/v1/collaboration_tenants"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0, "msg": "success", "data": { "items": [] }
            })))
            .mount(&server)
            .await;
        let config = Config::builder()
            .app_id("ci")
            .app_secret("ci")
            .base_url(server.uri())
            .enable_token_cache(false)
            .build();
        CollaborationTenantListRequestBuilder::new(config.clone())
            .execute()
            .await
            .expect("list");
        CollaborationTenantListRequestBuilder::new(config)
            .execute_with_options(RequestOption::default())
            .await
            .expect("options");
        assert_eq!(
            CollaborationTenantListResponse::data_format(),
            ResponseFormat::Data
        );
    }
}
