//! 创建国家证件类型
//!
//! docPath: <https://open.feishu.cn/document/server-docs/corehr-v1/national_id_type/create>

use openlark_core::{
    SDKResult,
    api::{ApiRequest, ApiResponseTrait, ResponseFormat},
    config::Config,
    http::Transport,
    validate_required,
};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::models::NationalIdType;

/// 创建国家证件类型请求
#[derive(Debug, Clone)]
pub struct CreateRequest {
    /// 配置信息
    config: Config,
    /// 请求体
    request_body: Value,
}

impl CreateRequest {
    /// 创建请求
    pub fn new(config: Config) -> Self {
        Self {
            config,
            request_body: Value::Object(serde_json::Map::new()),
        }
    }

    /// 设置请求体
    pub fn request_body(mut self, request_body: Value) -> Self {
        self.request_body = request_body;
        self
    }

    /// 执行请求
    pub async fn execute(self) -> SDKResult<CreateResponse> {
        self.execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
    }

    /// 使用指定请求选项执行请求。
    pub async fn execute_with_options(
        self,
        option: openlark_core::req_option::RequestOption,
    ) -> SDKResult<CreateResponse> {
        use crate::common::api_endpoints::CorehrApiV1;

        let api_endpoint = CorehrApiV1::NationalIdTypeCreate;
        let endpoint_url = api_endpoint.to_url();
        validate_required!(endpoint_url.as_str(), "API 端点不能为空");

        let request = ApiRequest::<CreateResponse>::post(endpoint_url).body(self.request_body);
        Transport::request_typed(
            request,
            &self.config,
            Some(option),
            "创建国家证件类型响应数据为空",
        )
        .await
    }
}

/// 创建国家证件类型响应
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct CreateResponse {
    /// 证件类型信息
    #[serde(skip_serializing_if = "Option::is_none")]
    pub national_id_type: Option<NationalIdType>,
}

impl ApiResponseTrait for CreateResponse {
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

    /// 端到端：POST /open-apis/corehr/v1/national_id_types
    #[tokio::test]
    async fn test_create_returns_data_on_success() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/open-apis/corehr/v1/national_id_types"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "code": 0,
                "msg": "success",
                "data": { "national_id_type": {
                    "id": "6888198886960137735",
                    "country_region_id": "6862995747139225096",
                    "name": [{ "lang": "zh-CN", "value": "张三" }],
                    "active": true,
                    "validation_rule": "^\\d{9}$",
                    "validation_rule_description": [{ "lang": "zh-CN", "value": "张三" }],
                    "code": "AUS-TFN",
                    "identification_type": {
                        "enum_name": "type_1",
                        "display": [{ "lang": "zh-CN", "value": "张三" }]
                    },
                    "custom_fields": [{ "field_name": "name", "value": "\"Sandy\"" }]
                } }
            })))
            .mount(&server)
            .await;

        let config = Config::builder()
            .app_id("ci_app_id")
            .app_secret("ci_app_secret")
            .base_url(server.uri())
            .enable_token_cache(false)
            .build();

        let data = CreateRequest::new(config)
            .execute()
            .await
            .expect("请求应成功");

        let national_id_type = data.national_id_type.expect("national_id_type 应存在");
        assert_eq!(national_id_type.id, Some("6888198886960137735".to_string()));
        assert_eq!(
            national_id_type.country_region_id,
            Some("6862995747139225096".to_string())
        );
        assert_eq!(national_id_type.code, Some("AUS-TFN".to_string()));
        assert_eq!(national_id_type.active, Some(true));
        assert_eq!(
            national_id_type
                .identification_type
                .as_ref()
                .and_then(|e| e.enum_name.clone()),
            Some("type_1".to_string())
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
        let req = CreateRequest::new(config).request_body(serde_json::json!({"page_token": "tok"}));
        assert_eq!(req.request_body["page_token"], "tok");
    }
}
