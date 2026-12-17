//! 搜索用户
//!
//! docPath: <https://open.feishu.cn/document/server-docs/contact-v3/user/search-users>

use openlark_core::{SDKResult, api::ApiRequest, config::Config, http::Transport};

use crate::endpoints::SEARCH_V1_USER;

/// 搜索用户请求
pub struct SearchUserRequest {
    config: Config,
    query: Option<String>,
    page_size: Option<i32>,
    page_token: Option<String>,
}

impl SearchUserRequest {
    /// 创建新的请求构建器。
    pub fn new(config: Config) -> Self {
        Self {
            config,
            query: None,
            page_size: None,
            page_token: None,
        }
    }

    /// 搜索关键字（查询参数，可选）
    pub fn query(mut self, query: impl Into<String>) -> Self {
        self.query = Some(query.into());
        self
    }

    /// 分页大小（查询参数，可选）
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.page_size = Some(page_size);
        self
    }

    /// 分页标记（查询参数，可选）
    pub fn page_token(mut self, page_token: impl Into<String>) -> Self {
        self.page_token = Some(page_token.into());
        self
    }

    /// 执行请求
    ///
    /// docPath: <https://open.feishu.cn/document/server-docs/contact-v3/user/search-users>
    pub async fn execute(self) -> SDKResult<serde_json::Value> {
        self.execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
    }

    /// 使用指定请求选项执行请求。
    /// 使用指定请求选项执行请求。
    pub async fn execute_with_options(
        self,
        option: openlark_core::req_option::RequestOption,
    ) -> SDKResult<serde_json::Value> {
        let mut req: ApiRequest<serde_json::Value> = ApiRequest::get(SEARCH_V1_USER);

        if let Some(query) = self.query {
            req = req.query("query", &query);
        }
        if let Some(page_size) = self.page_size {
            req = req.query("page_size", page_size.to_string());
        }
        if let Some(page_token) = self.page_token {
            req = req.query("page_token", &page_token);
        }
        Transport::request_typed(req, &self.config, Some(option), "搜索用户").await
    }
}

#[cfg(test)]
#[allow(unused_imports)]
mod tests {
    use super::*;

    #[test]
    fn test_search_user_request_builder() {
        let config = Config::default();
        let request = SearchUserRequest::new(config)
            .query("zhangsan")
            .page_size(50)
            .page_token("token_123");

        assert_eq!(request.query, Some("zhangsan".to_string()));
        assert_eq!(request.page_size, Some(50));
        assert_eq!(request.page_token, Some("token_123".to_string()));
    }

    #[test]
    fn test_search_user_request_default_values() {
        let config = Config::default();
        let request = SearchUserRequest::new(config);
        assert_eq!(request.query, None);
        assert_eq!(request.page_size, None);
        assert_eq!(request.page_token, None);
    }
}

#[cfg(test)]
mod unit83_search_user_without_optional_query {
    use super::*;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[tokio::test]
    async fn unit83_search_user_without_optional_query() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/open-apis/search/v1/user"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0,
                "msg": "success",
                "data": {
                    "users": [{ "open_id": "ou_083", "name": "无筛选用户" }],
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
        let resp = SearchUserRequest::new(config)
            .execute()
            .await
            .expect("search user without optional query");
        assert_eq!(resp["users"][0]["open_id"], "ou_083");
        assert_eq!(resp["users"][0]["name"], "无筛选用户");
        assert_eq!(resp["has_more"], false);
        let received = server.received_requests().await.unwrap_or_default();
        let query = received[0].url.query().unwrap_or("");
        assert!(!query.contains("query="), "{query}");
        assert!(!query.contains("page_size="), "{query}");
        assert!(!query.contains("page_token="), "{query}");
    }
}
