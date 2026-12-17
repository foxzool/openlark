//! 获取知识空间成员列表
//!
//! 获取知识空间的成员列表。
//!
//! docPath: <https://open.feishu.cn/document/docs/wiki-v2/space-member/list>

use openlark_core::{
    SDKResult,
    api::{ApiRequest, ApiResponseTrait, ResponseFormat},
    config::Config,
    http::Transport,
    req_option::RequestOption,
    validate_required,
};
use serde::{Deserialize, Serialize};

use crate::ccm::wiki::v2::models::WikiSpaceMember;
use crate::common::api_endpoints::WikiApiV2;

/// 获取知识空间成员列表请求
pub struct ListWikiSpaceMembersRequest {
    space_id: String,
    config: Config,
}

/// 获取知识空间成员列表请求参数
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ListWikiSpaceMembersParams {
    /// 每页大小 (默认: 20, 最大: 100)
    pub page_size: Option<i32>,
    /// 分页标记
    pub page_token: Option<String>,
}

/// 获取知识空间成员列表响应
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ListWikiSpaceMembersResponse {
    /// 成员列表
    #[serde(default)]
    pub members: Vec<WikiSpaceMember>,
    /// 分页信息
    pub page_token: Option<String>,
    /// 是否有更多数据
    pub has_more: Option<bool>,
}

impl ApiResponseTrait for ListWikiSpaceMembersResponse {
    fn data_format() -> ResponseFormat {
        ResponseFormat::Data
    }
}

impl ListWikiSpaceMembersRequest {
    /// 创建获取知识空间成员列表请求
    pub fn new(config: Config) -> Self {
        Self {
            space_id: String::new(),
            config,
        }
    }

    /// 设置知识空间ID
    pub fn space_id(mut self, space_id: impl Into<String>) -> Self {
        self.space_id = space_id.into();
        self
    }

    /// 执行请求
    pub async fn execute(
        self,
        params: Option<ListWikiSpaceMembersParams>,
    ) -> SDKResult<ListWikiSpaceMembersResponse> {
        self.execute_with_options(params, RequestOption::default())
            .await
    }

    /// 执行请求（带选项）
    pub async fn execute_with_options(
        self,
        params: Option<ListWikiSpaceMembersParams>,
        option: RequestOption,
    ) -> SDKResult<ListWikiSpaceMembersResponse> {
        // 验证必填字段
        validate_required!(self.space_id, "知识空间ID不能为空");

        // 使用新的enum+builder系统生成API端点
        let api_endpoint = WikiApiV2::SpaceMemberList(self.space_id.clone());

        // 创建API请求 - 使用类型安全的URL生成
        let mut api_request: ApiRequest<ListWikiSpaceMembersResponse> = api_endpoint.to_request();

        // 设置查询参数
        if let Some(params) = params {
            if let Some(page_size) = params.page_size {
                api_request = api_request.query("page_size", &page_size.to_string());
            }
            if let Some(page_token) = params.page_token {
                api_request = api_request.query("page_token", &page_token);
            }
        }

        // 发送请求
        Transport::request_typed(
            api_request,
            &self.config,
            Some(option),
            "获取知识空间成员列表",
        )
        .await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use wiremock::MockServer;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, ResponseTemplate};

    /// 端到端：GET .../spaces/{space_id}/members → ListWikiSpaceMembersResponse。
    #[tokio::test]
    async fn test_list_wiki_space_members_returns_data_on_success() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/open-apis/wiki/v2/spaces/sp001/members"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "code": 0, "msg": "success", "data": { "members": [] }
            })))
            .mount(&server)
            .await;
        let config = Config::builder()
            .app_id("ci_app_id")
            .app_secret("ci_app_secret")
            .base_url(server.uri())
            .enable_token_cache(false)
            .build();
        let resp = ListWikiSpaceMembersRequest::new(config)
            .space_id("sp001")
            .execute(None)
            .await
            .expect("获取知识空间成员列表应成功");
        assert!(resp.members.is_empty());
        let received = server.received_requests().await.unwrap_or_default();
        assert_eq!(received.len(), 1);
        assert_eq!(
            received[0].url.path(),
            "/open-apis/wiki/v2/spaces/sp001/members"
        );
    }
}

#[cfg(test)]
mod offline_fifty_third_reachable {
    use super::*;
    use serde_json::json;
    use wiremock::matchers::method;
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[tokio::test]
    async fn unit53_list_members_page_params() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "code": 0, "msg": "success", "data": { "members": [] }
            })))
            .mount(&server)
            .await;
        let config = Config::builder()
            .app_id("ci_app_id")
            .app_secret("ci_app_secret")
            .base_url(server.uri())
            .enable_token_cache(false)
            .build();
        let _ = ListWikiSpaceMembersRequest::new(config)
            .space_id("sp53")
            .execute(Some(ListWikiSpaceMembersParams {
                page_size: Some(20),
                page_token: Some("tok53".to_string()),
            }))
            .await;
    }
}

#[cfg(test)]
mod unit82_wiki_members_without_page_filters {
    use super::*;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[tokio::test]
    async fn unit82_wiki_members_without_page_filters() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/open-apis/wiki/v2/spaces/sp082/members"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0,
                "msg": "success",
                "data": {
                    "members": [{ "member_id": "ou_082", "member_role": "admin" }],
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
        let resp = ListWikiSpaceMembersRequest::new(config)
            .space_id("sp082")
            .execute(Some(ListWikiSpaceMembersParams {
                page_size: None,
                page_token: None,
            }))
            .await
            .expect("wiki members without page filters");
        assert_eq!(resp.members[0].member_id.as_deref(), Some("ou_082"));
        assert_eq!(resp.members[0].member_role.as_deref(), Some("admin"));
        assert_eq!(resp.has_more, Some(false));
        let received = server.received_requests().await.unwrap_or_default();
        let query = received[0].url.query().unwrap_or("");
        assert!(!query.contains("page_size="), "{query}");
        assert!(!query.contains("page_token="), "{query}");
    }
}
