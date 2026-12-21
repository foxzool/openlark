//! 获取地址列表
//!
//! docPath: <https://open.feishu.cn/document/server-docs/hire-v1/location/list>

use openlark_core::{
    SDKResult,
    api::{ApiRequest, ApiResponseTrait, ResponseFormat},
    config::Config,
    error,
    http::Transport,
};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;

use crate::common::shared_models::{CodeNameObject, I18nText};

/// `ListRequest` 请求。
#[derive(Debug, Clone)]
pub struct ListRequest {
    config: Config,
    page_token: Option<String>,
    page_size: Option<i32>,
    usage: String,
}

impl ListRequest {
    /// 创建新的请求实例。
    pub fn new(config: Config) -> Self {
        Self {
            config,
            page_token: None,
            page_size: None,
            usage: String::new(),
        }
    }

    /// 设置分页标记。
    pub fn page_token(mut self, page_token: impl Into<String>) -> Self {
        self.page_token = Some(page_token.into());
        self
    }

    /// 设置分页大小。
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.page_size = Some(page_size);
        self
    }

    /// 设置 `usage`。
    pub fn usage(mut self, usage: impl Into<String>) -> Self {
        self.usage = usage.into();
        self
    }

    /// 执行请求。
    pub async fn execute(self) -> SDKResult<ListResponse> {
        self.execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
    }

    /// 使用指定请求选项执行请求。
    pub async fn execute_with_options(
        self,
        option: openlark_core::req_option::RequestOption,
    ) -> SDKResult<ListResponse> {
        if let Some(page_size) = self.page_size
            && !(1..=100).contains(&page_size)
        {
            return Err(error::validation_error(
                "page_size",
                "page_size 必须在 1-100 之间",
            ));
        }

        if self.usage.trim().is_empty() {
            return Err(error::validation_error("usage", "usage 不能为空"));
        }

        let mut request = ApiRequest::<ListResponse>::get("/open-apis/hire/v1/locations");
        if let Some(page_token) = self.page_token {
            request = request.query("page_token", page_token);
        }
        if let Some(page_size) = self.page_size {
            request = request.query("page_size", page_size.to_string());
        }
        request = request.query("usage", self.usage);
        Transport::request_typed(
            request,
            &self.config,
            Some(option),
            "获取地址列表响应数据为空",
        )
        .await
    }
}

/// `LocationItem`。
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct LocationItem {
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 标识。
    pub id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 名称。
    pub name: Option<I18nText>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// `district` 字段。
    pub district: Option<CodeNameObject>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// `city` 字段。
    pub city: Option<CodeNameObject>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// `state` 字段。
    pub state: Option<CodeNameObject>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// `country` 字段。
    pub country: Option<CodeNameObject>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// `active_status` 字段。
    pub active_status: Option<i32>,
    #[serde(default, flatten)]
    /// 扩展字段。
    pub extra: HashMap<String, Value>,
}

/// `ListResponse` 响应。
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct ListResponse {
    #[serde(default)]
    /// 结果项列表。
    pub items: Vec<LocationItem>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 下一页分页标记。
    pub page_token: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 是否还有更多结果。
    pub has_more: Option<bool>,
    #[serde(default, flatten)]
    /// 扩展字段。
    pub extra: HashMap<String, Value>,
}

impl ApiResponseTrait for ListResponse {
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

    /// 端到端：GET /open-apis/hire/v1/locations
    #[tokio::test]
    async fn test_list_returns_data_on_success() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/open-apis/hire/v1/locations"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "code": 0, "msg": "success", "data": {  }
            })))
            .mount(&server)
            .await;

        let config = Config::builder()
            .app_id("ci_app_id")
            .app_secret("ci_app_secret")
            .base_url(server.uri())
            .enable_token_cache(false)
            .build();

        let resp = ListRequest::new(config)
            .usage("test001".to_string())
            .execute()
            .await
            .expect("请求应成功");

        assert!(resp.items.is_empty());
        assert_eq!(resp.has_more, None);
    }

    #[tokio::test]
    async fn unit70_location_list_rejects_blank_usage() {
        let config = Config::builder().app_id("ci").app_secret("ci").build();
        let err = ListRequest::new(config.clone())
            .execute()
            .await
            .expect_err("blank usage");
        assert!(err.to_string().contains("usage 不能为空"), "{err}");

        let err = ListRequest::new(config)
            .usage("  ")
            .execute()
            .await
            .expect_err("whitespace usage");
        assert!(err.to_string().contains("usage 不能为空"), "{err}");
    }
}

#[cfg(test)]
mod offline_forty_fourth_unit {
    use super::*;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    fn offline_mock_config(base: String) -> Config {
        Config::builder()
            .app_id("ci")
            .app_secret("ci")
            .base_url(base)
            .enable_token_cache(false)
            .build()
    }

    fn offline_plain_config() -> Config {
        Config::builder().app_id("ci").app_secret("ci").build()
    }

    #[tokio::test]
    async fn offline_hire_location_list_remaining() {
        assert!(
            ListRequest::new(offline_plain_config())
                .usage("hire")
                .page_size(0)
                .execute()
                .await
                .is_err()
        );

        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/open-apis/hire/v1/locations"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0, "msg": "success", "data": {}
            })))
            .mount(&server)
            .await;

        ListRequest::new(offline_mock_config(server.uri()))
            .usage("hire")
            .page_token("tok44")
            .page_size(10)
            .execute()
            .await
            .expect("list");
        ListRequest::new(offline_mock_config(server.uri()))
            .usage("hire")
            .page_token("tok45")
            .page_size(20)
            .execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
            .expect("options");
    }
}
