//! 上传 HTML 代码并发布
//!
//! docPath:

use openlark_core::{
    SDKResult, api::ApiRequest, config::Config, http::Transport, req_option::RequestOption,
    validate_required,
};
use std::sync::Arc;

/// 上传 HTML 代码并发布请求。
#[derive(Debug, Clone)]
pub struct UploadHtmlCodeAndReleaseRequest {
    config: Arc<Config>,
    app_id: String,
}

impl UploadHtmlCodeAndReleaseRequest {
    /// 创建新的请求构建器。
    pub fn new(config: Arc<Config>, app_id: impl Into<String>) -> Self {
        Self {
            config,
            app_id: app_id.into(),
        }
    }

    /// 使用默认请求选项执行请求。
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
        validate_required!(self.app_id.trim(), "app_id 不能为空");
        let path = format!(
            "/open-apis/spark/v1/apps/{}/upload_and_release_html_code",
            self.app_id
        );
        let req = ApiRequest::<serde_json::Value>::post(path).body(body);
        Transport::request_typed(req, &self.config, Some(option), "上传 HTML 代码并发布").await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn spark_app_issue_194_rejects_empty_app_id() {
        let request = UploadHtmlCodeAndReleaseRequest::new(Arc::new(Config::default()), " ");
        let err = request
            .execute(serde_json::json!({}))
            .await
            .expect_err("空 app_id 必须失败");

        assert!(err.to_string().contains("app_id"));
    }
}

#[cfg(test)]
mod offline_sixty_fourth_unit {
    use super::*;
    use wiremock::matchers::any;
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[tokio::test]
    async fn unit64_upload_html_reaches_request() {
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
        let resp = UploadHtmlCodeAndReleaseRequest::new(Arc::new(config), "app_64")
            .execute(serde_json::json!({"html": "<p>ok</p>"}))
            .await
            .expect("upload");
        assert!(resp.is_object());
    }
}
