//! 搜索地理库信息
//!
//! docPath: <https://open.feishu.cn/document/uAjLw4CM/ukTMukTMukTM/reference/approval-v4/district/search>

use openlark_core::{
    SDKResult,
    api::{ApiRequest, ApiResponseTrait, ResponseFormat},
    config::Config,
    http::Transport,
};
use serde::{Deserialize, Serialize};
use std::sync::Arc;

/// 搜索区划的请求体。
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq)]
pub struct SearchDistrictsBody {
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 区划 ID 列表。
    pub district_ids: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 关键词。
    pub keyword: Option<String>,
}

/// 搜索区划的响应。
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SearchDistrictsResponse {
    #[serde(default)]
    /// 列表项。
    pub items: Vec<super::list::DistrictItem>,
}

impl ApiResponseTrait for SearchDistrictsResponse {
    fn data_format() -> ResponseFormat {
        ResponseFormat::Data
    }
}

/// 搜索区划的请求。
#[derive(Debug, Clone)]
pub struct SearchDistrictsRequest {
    config: Arc<Config>,
    locale: Option<String>,
    body: SearchDistrictsBody,
}

impl SearchDistrictsRequest {
    /// 创建请求实例。
    pub fn new(config: Arc<Config>) -> Self {
        Self {
            config,
            locale: None,
            body: SearchDistrictsBody::default(),
        }
    }
    /// 设置语言。
    pub fn locale(mut self, locale: impl Into<String>) -> Self {
        self.locale = Some(locale.into());
        self
    }
    /// 设置区划 ID 列表。
    pub fn district_ids(mut self, district_ids: Vec<String>) -> Self {
        self.body.district_ids = Some(district_ids);
        self
    }
    /// 设置关键词。
    pub fn keyword(mut self, keyword: impl Into<String>) -> Self {
        self.body.keyword = Some(keyword.into());
        self
    }
    /// 执行搜索区划请求。
    pub async fn execute(self) -> SDKResult<SearchDistrictsResponse> {
        self.execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
    }
    /// 带自定义请求选项执行。
    pub async fn execute_with_options(
        self,
        option: openlark_core::req_option::RequestOption,
    ) -> SDKResult<SearchDistrictsResponse> {
        let mut request =
            ApiRequest::<SearchDistrictsResponse>::post("/open-apis/approval/v4/districts/search");
        if let Some(locale) = self.locale {
            request = request.query("locale", locale);
        }
        request = request.body(serde_json::to_value(&self.body)?);
        Transport::request_typed(request, &self.config, Some(option), "搜索地理库信息").await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[tokio::test]
    async fn search_districts_covers_builder_and_mock_execute() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/open-apis/approval/v4/districts/search"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "code": 0,
                "msg": "success",
                "data": { "items": [{ "id": "d1", "name": "北京", "level": "province" }] }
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
        let resp = SearchDistrictsRequest::new(config)
            .locale("zh-CN")
            .district_ids(vec!["d1".into()])
            .keyword("北京")
            .execute()
            .await
            .expect("search districts");
        assert_eq!(resp.items[0].id, "d1");
        assert_eq!(SearchDistrictsResponse::data_format(), ResponseFormat::Data);
    }
}

#[cfg(test)]
mod unit85_district_search_without_locale {
    use super::*;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[tokio::test]
    async fn unit85_district_search_without_locale() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/open-apis/approval/v4/districts/search"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0,
                "msg": "success",
                "data": { "items": [{ "id": "d085", "name": "上海", "level": "province" }] }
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
        let resp = SearchDistrictsRequest::new(config)
            .district_ids(vec!["d085".into()])
            .execute()
            .await
            .expect("district search without locale");
        assert_eq!(resp.items[0].id, "d085");
        assert_eq!(resp.items[0].name, "上海");
        let received = server.received_requests().await.unwrap_or_default();
        let query = received[0].url.query().unwrap_or("");
        assert!(!query.contains("locale="), "{query}");
    }
}
