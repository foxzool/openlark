//! 搜索清单
//!
//! docPath: <https://open.feishu.cn/document/server-docs/docs/task-v2/tasklist/search>

use crate::common::{api_endpoints::TaskApiV2, api_utils::*};
use openlark_core::{
    SDKResult, api::ApiRequest, config::Config, http::Transport, req_option::RequestOption,
};
use std::sync::Arc;

/// 搜索清单请求
pub struct SearchTasklistRequest {
    config: Arc<Config>,
    page_size: Option<i32>,
    page_token: Option<String>,
    user_id_type: Option<String>,
}

impl SearchTasklistRequest {
    /// 创建新的请求构建器。
    pub fn new(config: Arc<Config>) -> Self {
        Self {
            config,
            page_size: None,
            page_token: None,
            user_id_type: None,
        }
    }

    /// 设置分页大小（可选）。
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.page_size = Some(page_size);
        self
    }

    /// 设置分页标记（可选）。
    pub fn page_token(mut self, page_token: impl Into<String>) -> Self {
        self.page_token = Some(page_token.into());
        self
    }

    /// 设置用户 ID 类型（可选）。
    pub fn user_id_type(mut self, user_id_type: impl Into<String>) -> Self {
        self.user_id_type = Some(user_id_type.into());
        self
    }

    /// 执行请求。
    pub async fn execute(self, body: serde_json::Value) -> SDKResult<serde_json::Value> {
        self.execute_with_options(body, RequestOption::default())
            .await
    }

    /// 使用指定请求选项执行请求。
    pub async fn execute_with_options(
        self,
        body: serde_json::Value,
        option: RequestOption,
    ) -> SDKResult<serde_json::Value> {
        if body.is_null() {
            return Err(openlark_core::error::validation_error(
                "body",
                "请求体不能为空",
            ));
        }

        let mut req: ApiRequest<serde_json::Value> =
            ApiRequest::post(TaskApiV2::TasklistSearch.to_url())
                .body(serialize_params(&body, "搜索清单")?);

        if let Some(page_size) = self.page_size {
            req = req.query("page_size", page_size.to_string());
        }
        if let Some(page_token) = self.page_token {
            req = req.query("page_token", page_token);
        }
        if let Some(user_id_type) = self.user_id_type {
            req = req.query("user_id_type", user_id_type);
        }

        Transport::request_typed(req, &self.config, Some(option), "搜索清单").await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builder_initializes() {
        let config = Arc::new(Config::default());
        let request = SearchTasklistRequest::new(config);
        assert!(request.page_size.is_none());
        assert!(request.page_token.is_none());
        assert!(request.user_id_type.is_none());
    }

    #[test]
    fn builder_sets_params() {
        let config = Arc::new(Config::default());
        let request = SearchTasklistRequest::new(config)
            .page_size(50)
            .page_token("token_abc")
            .user_id_type("open_id");
        assert_eq!(request.page_size, Some(50));
        assert_eq!(request.page_token, Some("token_abc".to_string()));
        assert_eq!(request.user_id_type, Some("open_id".to_string()));
    }

    #[test]
    fn test_url_construction() {
        use crate::common::api_endpoints::TaskApiV2;
        let url = TaskApiV2::TasklistSearch.to_url();
        assert_eq!(url, "/open-apis/task/v2/tasklists/search");
    }
}

#[cfg(test)]
mod offline_twenty_fifth_unit {
    use super::*;
    use wiremock::matchers::{method, path_regex};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[tokio::test]
    async fn offline_tasklist_search() {
        let config = Arc::new(Config::builder().app_id("ci").app_secret("ci").build());
        assert!(
            SearchTasklistRequest::new(config)
                .execute(serde_json::Value::Null)
                .await
                .is_err()
        );
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path_regex(r"^/open-apis/task/v2/tasklists/search"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0, "msg": "success", "data": { "items": [] }
            })))
            .mount(&server)
            .await;
        let config = Arc::new(
            Config::builder()
                .app_id("ci_app_id")
                .app_secret("ci_app_secret")
                .base_url(server.uri())
                .enable_token_cache(false)
                .build(),
        );
        SearchTasklistRequest::new(config.clone())
            .page_size(10)
            .page_token("tok")
            .user_id_type("open_id")
            .execute(serde_json::json!({ "query": "q" }))
            .await
            .expect("search");
        SearchTasklistRequest::new(config)
            .execute_with_options(serde_json::json!({}), RequestOption::default())
            .await
            .expect("search options");
    }
}
