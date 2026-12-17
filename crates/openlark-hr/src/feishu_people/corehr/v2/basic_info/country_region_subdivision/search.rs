//! 查询省份/主要行政区信息
//!
//! docPath: <https://open.feishu.cn/document/server-docs/corehr-v2/basic_info.country_region_subdivision/search>

use crate::feishu_people::corehr::v2::basic_info::{EnumValue, I18nText};
use openlark_core::{
    SDKResult,
    api::{ApiRequest, ApiResponseTrait, ResponseFormat},
    config::Config,
    http::Transport,
    validate_required,
};
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// 查询省份/主要行政区信息请求
#[derive(Debug, Clone)]
pub struct SearchRequest {
    /// 配置信息
    config: Config,
    request_body: Value,
}

impl SearchRequest {
    /// 创建请求
    pub fn new(config: Config) -> Self {
        Self {
            config,
            request_body: Value::Object(serde_json::Map::new()),
        }
    }

    /// 设置 `request_body`。
    pub fn request_body(mut self, request_body: Value) -> Self {
        self.request_body = request_body;
        self
    }

    /// 执行请求
    pub async fn execute(self) -> SDKResult<SearchResponse> {
        self.execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
    }

    /// 使用指定请求选项执行请求。
    pub async fn execute_with_options(
        self,
        option: openlark_core::req_option::RequestOption,
    ) -> SDKResult<SearchResponse> {
        use crate::common::api_endpoints::CorehrApiV2;

        let api_endpoint = CorehrApiV2::BasicInfoCountryRegionSubdivisionSearch;
        let endpoint_url = api_endpoint.to_url();
        validate_required!(endpoint_url.as_str(), "API 端点不能为空");
        let request = ApiRequest::<SearchResponse>::post(endpoint_url).body(self.request_body);
        Transport::request_typed(
            request,
            &self.config,
            Some(option),
            "查询省份/主要行政区信息响应数据为空",
        )
        .await
    }
}

/// 查询省份/主要行政区信息响应
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct SearchResponse {
    /// 响应数据
    /// 数据列表
    #[serde(skip_serializing_if = "Option::is_none")]
    pub items: Option<Vec<CountryRegionSubdivisionItem>>,
    /// 分页令牌
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page_token: Option<String>,
    /// 是否还有更多数据
    #[serde(skip_serializing_if = "Option::is_none")]
    pub has_more: Option<bool>,
}

/// 省份/主要行政区条目信息
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct CountryRegionSubdivisionItem {
    /// 省份/主要行政区 ID
    #[serde(skip_serializing_if = "Option::is_none")]
    pub country_region_subdivision_id: Option<String>,
    /// 省份/主要行政区名称（i18n 多语数组）
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<Vec<I18nText>>,
    /// 所属国家/地区 ID
    #[serde(skip_serializing_if = "Option::is_none")]
    pub country_region_id: Option<String>,
    /// 行政区类型
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subdivision_type: Option<EnumValue>,
    /// 省份/主要行政区编码（ISO 3166-2）
    #[serde(skip_serializing_if = "Option::is_none")]
    pub iso_code: Option<String>,
    /// 状态（1 生效 / 0 失效）
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<i32>,
    /// 兼容保留字段
    #[serde(flatten)]
    pub extra: Value,
}

impl ApiResponseTrait for SearchResponse {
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

    /// 端到端：POST /open-apis/corehr/v2/basic_info/country_region_subdivisions/search
    #[tokio::test]
    async fn test_search_returns_data_on_success() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path(
                "/open-apis/corehr/v2/basic_info/country_region_subdivisions/search",
            ))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "code": 0, "msg": "success",
                "data": {
                    "items": [
                        {
                            "country_region_subdivision_id": "6863326571462133262",
                            "name": [{ "lang": "zh-CN", "value": "中文示例" }],
                            "country_region_id": "6862995791674344967",
                            "subdivision_type": {
                                "enum_name": "governorate",
                                "display": [{ "lang": "zh-CN", "value": "中文示例" }]
                            },
                            "iso_code": "PSE-GZA",
                            "status": 1
                        }
                    ],
                    "page_token": "6891251722631890445",
                    "has_more": true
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

        let resp = SearchRequest::new(config)
            .execute()
            .await
            .expect("请求应成功");

        let item = resp
            .items
            .as_ref()
            .and_then(|items| items.first())
            .expect("应返回省份/主要行政区条目");
        assert_eq!(
            item.country_region_subdivision_id.as_deref(),
            Some("6863326571462133262")
        );
        assert_eq!(
            item.country_region_id.as_deref(),
            Some("6862995791674344967")
        );
        assert_eq!(item.iso_code.as_deref(), Some("PSE-GZA"));
        assert_eq!(
            item.subdivision_type
                .as_ref()
                .and_then(|t| t.enum_name.as_deref()),
            Some("governorate")
        );
        assert_eq!(
            item.name
                .as_ref()
                .and_then(|n| n.first())
                .and_then(|n| n.value.as_deref()),
            Some("中文示例")
        );

        let received = server.received_requests().await.unwrap_or_default();
        assert_eq!(received.len(), 1);
    }

    #[test]
    fn unit60_request_body_setter() {
        let config = Config::builder()
            .app_id("ci_app_id")
            .app_secret("ci_app_secret")
            .build();
        let req = SearchRequest::new(config).request_body(serde_json::json!({"page_token": "tok"}));
        assert_eq!(req.request_body["page_token"], "tok");
    }
}
