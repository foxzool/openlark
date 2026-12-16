//! 将人才加入指定文件夹
//!
//! docPath: <https://open.feishu.cn/document/server-docs/hire-v1/talent/add_to_folder>

use openlark_core::{
    SDKResult,
    api::{ApiRequest, ApiResponseTrait, ResponseFormat},
    config::Config,
    http::Transport,
};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;

/// 将人才加入指定文件夹请求
#[derive(Debug, Clone)]
pub struct AddToFolderRequest {
    /// 配置信息
    config: Config,
    request_body: Option<Value>,
}

impl AddToFolderRequest {
    /// 创建请求
    pub fn new(config: Config) -> Self {
        Self {
            config,
            request_body: None,
        }
    }

    /// 设置 `request_body`。
    pub fn request_body(mut self, request_body: Value) -> Self {
        self.request_body = Some(request_body);
        self
    }

    /// 执行请求
    pub async fn execute(self) -> SDKResult<AddToFolderResponse> {
        self.execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
    }

    /// 使用指定请求选项执行请求。
    pub async fn execute_with_options(
        self,
        option: openlark_core::req_option::RequestOption,
    ) -> SDKResult<AddToFolderResponse> {
        let mut request =
            ApiRequest::<AddToFolderResponse>::post("/open-apis/hire/v1/talents/add_to_folder");
        if let Some(request_body) = self.request_body {
            request = request.body(request_body);
        }

        Transport::request_typed(
            request,
            &self.config,
            Some(option),
            "将人才加入指定文件夹响应数据为空",
        )
        .await
    }
}

/// 将人才加入指定文件夹响应
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct AddToFolderResponse {
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 候选人 ID。
    pub talent_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// `folder_id` 字段。
    pub folder_id: Option<String>,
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

impl ApiResponseTrait for AddToFolderResponse {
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
    fn test_add_to_folder_request_builder_new() {
        let request = AddToFolderRequest::new(TestConfigBuilder::new().build());
        let _ = request;
    }
}

#[cfg(test)]
mod offline_twenty_fifth_unit {
    use super::*;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[tokio::test]
    async fn offline_talent_add_to_folder() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/open-apis/hire/v1/talents/add_to_folder"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0, "msg": "success",
                "data": { "talent_id": "t1", "folder_id": "f1", "success": true }
            })))
            .mount(&server)
            .await;
        let config = Config::builder()
            .app_id("ci_app_id")
            .app_secret("ci_app_secret")
            .base_url(server.uri())
            .enable_token_cache(false)
            .build();
        AddToFolderRequest::new(config.clone())
            .request_body(serde_json::json!({ "talent_id": "t1", "folder_id": "f1" }))
            .execute()
            .await
            .expect("add");
        AddToFolderRequest::new(config)
            .execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
            .expect("add options");
        assert_eq!(AddToFolderResponse::data_format(), ResponseFormat::Data);
    }
}
