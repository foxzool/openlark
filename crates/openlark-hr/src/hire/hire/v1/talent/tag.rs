//! 操作人才标签
//!
//! docPath: <https://open.feishu.cn/document/server-docs/hire-v1/talent/tag>

use openlark_core::{
    SDKResult,
    api::{ApiRequest, ApiResponseTrait, ResponseFormat},
    config::Config,
    http::Transport,
    validate_required,
};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;

/// 操作人才标签请求
#[derive(Debug, Clone)]
pub struct TagRequest {
    /// 配置信息
    config: Config,
    talent_id: String,
    request_body: Option<Value>,
}

impl TagRequest {
    /// 创建请求
    pub fn new(config: Config) -> Self {
        Self {
            config,
            talent_id: String::new(),
            request_body: None,
        }
    }

    /// 设置 `talent_id`。
    pub fn talent_id(mut self, talent_id: impl Into<String>) -> Self {
        self.talent_id = talent_id.into();
        self
    }

    /// 设置 `request_body`。
    pub fn request_body(mut self, request_body: Value) -> Self {
        self.request_body = Some(request_body);
        self
    }

    /// 执行请求
    pub async fn execute(self) -> SDKResult<TagResponse> {
        self.execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
    }

    /// 使用指定请求选项执行请求。
    pub async fn execute_with_options(
        self,
        option: openlark_core::req_option::RequestOption,
    ) -> SDKResult<TagResponse> {
        validate_required!(self.talent_id.trim(), "talent_id 不能为空");

        let mut request = ApiRequest::<TagResponse>::post(format!(
            "/open-apis/hire/v1/talents/{}/tag",
            self.talent_id
        ));
        if let Some(request_body) = self.request_body {
            request = request.body(request_body);
        }

        Transport::request_typed(
            request,
            &self.config,
            Some(option),
            "操作人才标签响应数据为空",
        )
        .await
    }
}

/// 操作人才标签响应
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct TagResponse {
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 候选人 ID。
    pub talent_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// `tag_ids` 字段。
    pub tag_ids: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// `result` 字段。
    pub result: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// `success` 字段。
    pub success: Option<bool>,
    #[serde(default, flatten)]
    /// 扩展字段。
    pub extra: HashMap<String, Value>,
}

impl ApiResponseTrait for TagResponse {
    fn data_format() -> ResponseFormat {
        ResponseFormat::Data
    }
}

#[cfg(test)]
#[allow(unused_imports)]
mod tests {
    use super::*;
    use openlark_core::testing::prelude::TestConfigBuilder;

    #[test]
    fn test_tag_request_builder_new() {
        let request = TagRequest::new(TestConfigBuilder::new().build());
        let _ = request;
    }
}

#[cfg(test)]
mod offline_nineteenth_unit {
    use super::*;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[tokio::test]
    async fn offline_talent_tag_execute_and_validation() {
        let config = Config::builder()
            .app_id("ci_app_id")
            .app_secret("ci_app_secret")
            .build();
        assert!(TagRequest::new(config).execute().await.is_err());

        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/open-apis/hire/v1/talents/tal_1/tag"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0, "msg": "success",
                "data": { "talent_id": "tal_1", "success": true }
            })))
            .mount(&server)
            .await;
        let config = Config::builder()
            .app_id("ci_app_id")
            .app_secret("ci_app_secret")
            .base_url(server.uri())
            .enable_token_cache(false)
            .build();
        TagRequest::new(config.clone())
            .talent_id("tal_1")
            .request_body(serde_json::json!({ "tag_ids": ["tag_1"] }))
            .execute()
            .await
            .expect("tag");
        TagRequest::new(config)
            .talent_id("tal_1")
            .execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
            .expect("tag options");
        assert_eq!(TagResponse::data_format(), ResponseFormat::Data);
    }
}
