//! Bitable 列出协作者（自定义角色）
//!
//! docPath: <https://open.feishu.cn/document/server-docs/docs/bitable-v1/app-role-member/list>

use openlark_core::{
    api::{ApiRequest, ApiResponseTrait, ResponseFormat},
    config::Config,
    error::SDKResult,
    http::Transport,
    req_option::RequestOption,
    validate_required,
};
use serde::{Deserialize, Serialize};

use super::models::RoleMemberInfo;

/// 列出协作者请求。
#[derive(Debug, Clone)]
pub struct ListRoleMembersRequest {
    config: Config,
    app_token: String,
    role_id: String,
    page_size: Option<i32>,
    page_token: Option<String>,
}

impl ListRoleMembersRequest {
    /// 创建新的协作者列表请求。
    pub fn new(config: Config) -> Self {
        Self {
            config,
            app_token: String::new(),
            role_id: String::new(),
            page_size: None,
            page_token: None,
        }
    }

    /// 设置多维表格 token。
    pub fn app_token(mut self, app_token: String) -> Self {
        self.app_token = app_token;
        self
    }

    /// 设置角色 ID。
    pub fn role_id(mut self, role_id: String) -> Self {
        self.role_id = role_id;
        self
    }

    /// 设置分页大小。
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.page_size = Some(page_size);
        self
    }

    /// 设置分页标记。
    pub fn page_token(mut self, page_token: String) -> Self {
        self.page_token = Some(page_token);
        self
    }

    /// 执行请求。
    pub async fn execute(self) -> SDKResult<ListRoleMembersResponse> {
        self.execute_with_options(RequestOption::default()).await
    }

    /// 使用指定请求选项执行请求。
    pub async fn execute_with_options(
        self,
        option: RequestOption,
    ) -> SDKResult<ListRoleMembersResponse> {
        // === 必填字段验证 ===
        validate_required!(self.app_token.trim(), "app_token");
        validate_required!(self.role_id.trim(), "role_id");

        // === 边界值验证 ===
        if let Some(page_size) = self.page_size
            && (page_size < 1 || page_size > 100)
        {
            return Err(openlark_core::error::validation_error(
                "page_size",
                "page_size 必须在 1~100 之间",
            ));
        }

        use crate::common::api_endpoints::BitableApiV1;
        let api_endpoint =
            BitableApiV1::RoleMemberList(self.app_token.clone(), self.role_id.clone());

        let mut api_request: ApiRequest<ListRoleMembersResponse> = api_endpoint.to_request();

        if let Some(page_size) = self.page_size {
            api_request = api_request.query("page_size", &page_size.to_string());
        }
        if let Some(page_token) = &self.page_token {
            api_request = api_request.query("page_token", page_token);
        }

        Transport::request_typed(
            api_request,
            &self.config,
            Some(option),
            "Bitable 列出协作者（自定义角色）",
        )
        .await
    }
}

/// 列出协作者响应（data）。
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ListRoleMembersResponse {
    /// 协作者列表
    pub items: Vec<RoleMemberInfo>,
    /// 是否还有更多项
    pub has_more: bool,
    /// 分页标记（has_more=true 时返回）
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page_token: Option<String>,
    /// 总数
    pub total: i32,
}

impl ApiResponseTrait for ListRoleMembersResponse {
    fn data_format() -> ResponseFormat {
        ResponseFormat::Data
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use openlark_core::testing::prelude::test_runtime;

    #[test]
    fn test_empty_app_token() {
        let config = Config::default();
        let request = ListRoleMembersRequest::new(config)
            .app_token("".to_string())
            .role_id("role_id".to_string());
        let rt = test_runtime();
        let result = rt.block_on(request.execute());
        assert!(result.is_err());
        let err = result.unwrap_err();
        assert!(err.to_string().contains("app_token"));
    }

    #[test]
    fn test_empty_role_id() {
        let config = Config::default();
        let request = ListRoleMembersRequest::new(config)
            .app_token("app_token".to_string())
            .role_id("".to_string());
        let rt = test_runtime();
        let result = rt.block_on(request.execute());
        assert!(result.is_err());
        let err = result.unwrap_err();
        assert!(err.to_string().contains("role_id"));
    }

    #[test]
    fn test_page_size_out_of_range() {
        let config = Config::default();
        let request = ListRoleMembersRequest::new(config)
            .app_token("app_token".to_string())
            .role_id("role_id".to_string())
            .page_size(101);
        let rt = test_runtime();
        let result = rt.block_on(request.execute());
        assert!(result.is_err());
        let err = result.unwrap_err();
        assert!(err.to_string().contains("page_size"));
    }

    #[test]
    fn test_response_trait() {
        assert_eq!(ListRoleMembersResponse::data_format(), ResponseFormat::Data);
    }
}

#[cfg(test)]
mod offline_thirty_sixth_unit {
    use super::*;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[tokio::test]
    async fn offline_role_member_list() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path(
                "/open-apis/bitable/v1/apps/app001/roles/role001/members",
            ))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0,
                "msg": "success",
                "data": { "items": [], "has_more": false, "total": 0 }
            })))
            .mount(&server)
            .await;
        let config = Config::builder()
            .app_id("ci")
            .app_secret("ci")
            .base_url(server.uri())
            .enable_token_cache(false)
            .build();
        ListRoleMembersRequest::new(config.clone())
            .app_token("app001".to_string())
            .role_id("role001".to_string())
            .page_size(10)
            .page_token("tok".to_string())
            .execute()
            .await
            .expect("list");
        ListRoleMembersRequest::new(config)
            .app_token("app001".to_string())
            .role_id("role001".to_string())
            .page_size(10)
            .page_token("tok".to_string())
            .execute_with_options(RequestOption::default())
            .await
            .expect("options");
    }
}

#[cfg(test)]
mod unit82_role_members_without_optional_query {
    use super::*;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[tokio::test]
    async fn unit82_role_members_without_optional_query() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path(
                "/open-apis/bitable/v1/apps/app082/roles/role082/members",
            ))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0,
                "msg": "success",
                "data": { "items": [], "has_more": false, "total": 0 }
            })))
            .mount(&server)
            .await;
        let config = Config::builder()
            .app_id("ci_app_id")
            .app_secret("ci_app_secret")
            .base_url(server.uri())
            .enable_token_cache(false)
            .build();
        let resp = ListRoleMembersRequest::new(config)
            .app_token("app082".to_string())
            .role_id("role082".to_string())
            .execute()
            .await
            .expect("role members without optional query");
        assert!(resp.items.is_empty());
        assert!(!resp.has_more);
        assert_eq!(resp.total, 0);
        let received = server.received_requests().await.unwrap_or_default();
        let query = received[0].url.query().unwrap_or("");
        assert!(!query.contains("page_size="), "{query}");
        assert!(!query.contains("page_token="), "{query}");
    }
}
