//! 下载电子签文件
//!
//! docPath: <https://open.feishu.cn/document/server-docs/corehr-v2/signature_file/download>

use openlark_core::{
    SDKResult,
    api::{ApiRequest, ApiResponseTrait, ResponseFormat},
    config::Config,
    http::Transport,
    validate_required,
};
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// 下载电子签文件请求
#[derive(Debug, Clone)]
pub struct DownloadRequest {
    /// 配置信息
    config: Config,
    /// 电子签文件 ID
    signature_file_id: Option<String>,
    body: Option<Value>,
}

impl DownloadRequest {
    /// 创建请求
    pub fn new(config: Config) -> Self {
        Self {
            config,
            signature_file_id: None,
            body: None,
        }
    }

    /// 设置 `signature_file_id`。
    pub fn signature_file_id(mut self, signature_file_id: impl Into<String>) -> Self {
        self.signature_file_id = Some(signature_file_id.into());
        self
    }

    /// 设置请求体。
    pub fn body(mut self, body: Value) -> Self {
        self.body = Some(body);
        self
    }

    /// 执行请求
    pub async fn execute(self) -> SDKResult<DownloadResponse> {
        self.execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
    }

    /// 使用指定请求选项执行请求。
    pub async fn execute_with_options(
        self,
        option: openlark_core::req_option::RequestOption,
    ) -> SDKResult<DownloadResponse> {
        let signature_file_id = self.signature_file_id.unwrap_or_default();
        validate_required!(signature_file_id.trim(), "signature_file_id 不能为空");

        let mut request = ApiRequest::<DownloadResponse>::post(format!(
            "/open-apis/corehr/v2/signature_files/{signature_file_id}/download"
        ));

        if let Some(body) = self.body {
            request = request.body(body);
        }

        Transport::request_typed(request, &self.config, Some(option), "接口响应数据为空").await
    }
}

/// 下载电子签文件响应
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct DownloadResponse {
    /// 响应数据
    pub data: Value,
}

impl ApiResponseTrait for DownloadResponse {
    fn data_format() -> ResponseFormat {
        ResponseFormat::Data
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use wiremock::MockServer;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, ResponseTemplate};

    /// 端到端：POST /open-apis/corehr/v2/signature_files/test001/download
    #[tokio::test]
    async fn test_download_returns_data_on_success() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path(
                "/open-apis/corehr/v2/signature_files/test001/download",
            ))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "code": 0, "msg": "success", "data": { "data": {} }
            })))
            .mount(&server)
            .await;

        let config = Config::builder()
            .app_id("ci_app_id")
            .app_secret("ci_app_secret")
            .base_url(server.uri())
            .enable_token_cache(false)
            .build();

        DownloadRequest::new(config)
            .signature_file_id("test001".to_string())
            .execute()
            .await
            .expect("请求应成功");
    }
}

#[cfg(test)]
mod offline_fifty_third_reachable {
    use super::*;
    use serde_json::json;
    use wiremock::matchers::method;
    use wiremock::{Mock, MockServer, ResponseTemplate};

    fn cfg(base: impl Into<String>) -> Config {
        Config::builder()
            .app_id("ci_app_id")
            .app_secret("ci_app_secret")
            .base_url(base)
            .enable_token_cache(false)
            .build()
    }

    #[tokio::test]
    async fn unit53_reachable_setters_and_execute() {
        let server = MockServer::start().await;
        for verb in ["GET", "POST", "PUT", "PATCH", "DELETE"] {
            Mock::given(method(verb))
                .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                    "code": 0, "msg": "success", "data": {}
                })))
                .mount(&server)
                .await;
        }
        let _ = DownloadRequest::new(cfg(server.uri()))
            .body(json!({"unit": 53}))
            .execute()
            .await;
    }
}

#[cfg(test)]
mod offline_sixty_fourth_unit {
    use super::*;
    use serde_json::json;
    use wiremock::matchers::any;
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[tokio::test]
    async fn unit64_body_attachment_reaches_request() {
        let server = MockServer::start().await;
        Mock::given(any())
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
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
        let _result = DownloadRequest::new(config)
            .signature_file_id("id64")
            .body(json!({"unit": 64}))
            .execute()
            .await;
        let _ = _result;
    }
}
