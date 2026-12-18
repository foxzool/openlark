//! 搜索 Wiki
//!
//! 搜索 Wiki，用户通过关键词查询 Wiki，只能查找自己可见的 Wiki。
//!
//! docPath: <https://open.feishu.cn/document/server-docs/docs/wiki-v2/search_wiki>

use openlark_core::{
    SDKResult,
    api::{ApiRequest, ApiResponseTrait, ResponseFormat},
    config::Config,
    http::Transport,
    validate_required,
};
use serde::{Deserialize, Serialize};

use crate::ccm::wiki::v2::models::WikiSearchResult;
use crate::common::api_endpoints::WikiApiV1;
use crate::common::api_utils::*;

/// 搜索 Wiki 请求（流式 Builder 模式）
///
/// 用于按关键词搜索当前可见的 wiki 节点。
pub struct SearchWikiRequest {
    config: Config,
    /// 搜索关键词
    query: String,
    /// 空间ID（可选）
    space_id: Option<String>,
    /// 节点ID（可选）
    node_id: Option<String>,
    /// 每页大小
    page_size: Option<i32>,
    /// 页面标记
    page_token: Option<String>,
}

/// 搜索 Wiki 请求体（内部使用）
///
/// 官方文档请求体仅 query/space_id/node_id；分页参数走查询参数，不在此序列化。
#[derive(Debug, Clone, Serialize, Deserialize)]
struct SearchWikiRequestBody {
    query: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    space_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    node_id: Option<String>,
}

/// 搜索 Wiki 响应
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchWikiResponse {
    /// 搜索结果列表
    #[serde(default)]
    pub items: Vec<WikiSearchResult>,
    /// 是否有更多数据
    pub has_more: Option<bool>,
    /// 页面标记
    pub page_token: Option<String>,
}

impl ApiResponseTrait for SearchWikiResponse {
    fn data_format() -> ResponseFormat {
        ResponseFormat::Data
    }
}

impl SearchWikiRequest {
    /// 创建搜索 Wiki 请求
    pub fn new(config: Config) -> Self {
        Self {
            config,
            query: String::new(),
            space_id: None,
            node_id: None,
            page_size: None,
            page_token: None,
        }
    }

    /// 设置搜索关键词
    pub fn query(mut self, query: impl Into<String>) -> Self {
        self.query = query.into();
        self
    }

    /// 设置空间 ID
    pub fn space_id(mut self, space_id: impl Into<String>) -> Self {
        self.space_id = Some(space_id.into());
        self
    }

    /// 设置节点 ID
    pub fn node_id(mut self, node_id: impl Into<String>) -> Self {
        self.node_id = Some(node_id.into());
        self
    }

    /// 设置每页大小（查询参数，0 < page_size <= 50，默认 20）
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.page_size = Some(page_size);
        self
    }

    /// 设置页面标记（查询参数）
    pub fn page_token(mut self, page_token: impl Into<String>) -> Self {
        self.page_token = Some(page_token.into());
        self
    }

    /// 执行请求
    pub async fn execute(self) -> SDKResult<SearchWikiResponse> {
        self.execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
    }

    /// 使用指定请求选项执行请求。
    pub async fn execute_with_options(
        self,
        option: openlark_core::req_option::RequestOption,
    ) -> SDKResult<SearchWikiResponse> {
        validate_required!(self.query, "搜索关键词不能为空");

        // 官方文档查询参数约束：0 < page_size <= 50（默认 20）
        if let Some(page_size) = self.page_size
            && (page_size < 1 || page_size > 50)
        {
            return Err(openlark_core::error::validation_error(
                "page_size",
                "page_size 必须在 1~50 之间",
            ));
        }

        let api_endpoint = WikiApiV1::NodeSearch;

        let request_body = SearchWikiRequestBody {
            query: self.query,
            space_id: self.space_id,
            node_id: self.node_id,
        };

        // 分页参数按官方文档放查询参数，不进请求体
        let api_request: ApiRequest<SearchWikiResponse> = api_endpoint
            .to_request()
            .query_opt("page_size", self.page_size.map(|v| v.to_string()))
            .query_opt("page_token", self.page_token.as_deref())
            .body(serialize_params(&request_body, "搜索Wiki")?);

        Transport::request_typed(api_request, &self.config, Some(option), "搜索").await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use wiremock::MockServer;
    use wiremock::matchers::{header, method, path, query_param};
    use wiremock::{Mock, ResponseTemplate};

    /// 端到端：POST /open-apis/wiki/v2/nodes/search → SearchWikiResponse（items）。
    /// 分页参数走查询参数，请求体仅 query/space_id/node_id。
    #[tokio::test]
    async fn test_search_wiki_returns_data_on_success() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/open-apis/wiki/v2/nodes/search"))
            .and(query_param("page_size", "20"))
            .and(header("Authorization", "Bearer test-tenant-token"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "code": 0, "msg": "success", "data": { "items": [], "has_more": false }
            })))
            .mount(&server)
            .await;
        let config = Config::builder()
            .app_id("ci_app_id")
            .app_secret("ci_app_secret")
            .base_url(server.uri())
            .enable_token_cache(false)
            .build();
        let resp = SearchWikiRequest::new(config)
            .query("测试")
            .page_size(20)
            .execute_with_options(
                openlark_core::req_option::RequestOption::builder()
                    .tenant_access_token("test-tenant-token")
                    .build(),
            )
            .await
            .expect("搜索Wiki应成功");
        assert!(resp.items.is_empty());
        let received = server.received_requests().await.unwrap_or_default();
        assert_eq!(received.len(), 1);
        assert_eq!(received[0].url.path(), "/open-apis/wiki/v2/nodes/search");
        // 分页参数在 query string，不在请求体
        assert!(
            received[0]
                .url
                .query()
                .unwrap_or_default()
                .contains("page_size=20")
        );
        let body: serde_json::Value =
            serde_json::from_slice(&received[0].body).expect("请求体应为合法 JSON");
        assert_eq!(body["query"], "测试");
        assert_eq!(body.get("page_size"), None);
        assert_eq!(body.get("page_token"), None);
    }
}

#[cfg(test)]
mod offline_thirty_fourth_unit {
    use super::*;
    use wiremock::matchers::{method, path_regex};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[tokio::test]
    async fn offline_wiki_node_search() {
        let config = Config::builder().app_id("ci").app_secret("ci").build();
        assert!(
            SearchWikiRequest::new(config.clone())
                .execute()
                .await
                .is_err()
        );
        assert!(
            SearchWikiRequest::new(config.clone())
                .query("q")
                .page_size(0)
                .execute()
                .await
                .is_err()
        );
        assert!(
            SearchWikiRequest::new(config)
                .query("q")
                .page_size(51)
                .execute()
                .await
                .is_err()
        );
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path_regex(r"^/open-apis/wiki/v2/nodes/search"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0, "msg": "success", "data": { "items": [], "has_more": false }
            })))
            .mount(&server)
            .await;
        let config = Config::builder()
            .app_id("ci")
            .app_secret("ci")
            .base_url(server.uri())
            .enable_token_cache(false)
            .build();
        SearchWikiRequest::new(config)
            .query("测试")
            .space_id("spc")
            .node_id("node")
            .page_size(10)
            .page_token("tok")
            .execute()
            .await
            .expect("search");
    }
}
