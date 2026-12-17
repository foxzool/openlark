//! 增加字段枚举值选项
//!
//! docPath: <https://open.feishu.cn/document/server-docs/corehr-v1/common_data.meta_data/add_enum_option>

use openlark_core::{
    SDKResult,
    api::{ApiRequest, ApiResponseTrait, ResponseFormat},
    config::Config,
    http::Transport,
    validate_required,
};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::common::shared_models::I18nText;

/// 增加字段枚举值选项请求
#[derive(Debug, Clone)]
pub struct AddEnumOptionRequest {
    /// 配置信息
    config: Config,
    /// 请求体
    request_body: Value,
}

impl AddEnumOptionRequest {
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
    pub async fn execute(self) -> SDKResult<AddEnumOptionResponse> {
        self.execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
    }

    /// 使用指定请求选项执行请求。
    pub async fn execute_with_options(
        self,
        option: openlark_core::req_option::RequestOption,
    ) -> SDKResult<AddEnumOptionResponse> {
        use crate::common::api_endpoints::CorehrApiV1;

        let api_endpoint = CorehrApiV1::CommonDataMetaDataAddEnumOption;
        let endpoint_url = api_endpoint.to_url();
        validate_required!(endpoint_url.as_str(), "API 端点不能为空");

        let request =
            ApiRequest::<AddEnumOptionResponse>::post(endpoint_url).body(self.request_body);
        Transport::request_typed(
            request,
            &self.config,
            Some(option),
            "增加字段枚举值选项响应数据为空",
        )
        .await
    }
}

/// 增加字段枚举值选项响应
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct AddEnumOptionResponse {
    /// 枚举字段 API name
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub enum_field_api_name: Option<String>,
    /// 枚举全部选项列表
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub enum_field_options: Option<Vec<EnumFieldOption>>,
}

/// 枚举值选项（官方 enum_field_option 结构）
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct EnumFieldOption {
    /// 枚举值选项 API Name，即选项的唯一标识
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub option_api_name: Option<String>,
    /// 是否启用
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub active: Option<bool>,
    /// 选项名称
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<I18nText>,
}

impl ApiResponseTrait for AddEnumOptionResponse {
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

    /// 端到端：POST /open-apis/corehr/v1/common_data/meta_data/add_enum_option
    #[tokio::test]
    async fn test_add_enum_option_returns_data_on_success() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path(
                "/open-apis/corehr/v1/common_data/meta_data/add_enum_option",
            ))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "code": 0,
                "msg": "success",
                "data": {
                    "enum_field_api_name": "final_assessment_grade",
                    "enum_field_options": [
                        {
                            "option_api_name": "grade_e",
                            "active": true,
                            "name": {
                                "zh_cn": "cn",
                                "en_us": "en"
                            }
                        }
                    ]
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

        let resp = AddEnumOptionRequest::new(config)
            .execute()
            .await
            .expect("请求应成功");

        assert_eq!(
            resp.enum_field_api_name.as_deref(),
            Some("final_assessment_grade")
        );
        let options = resp.enum_field_options.expect("enum_field_options 应解码");
        assert_eq!(options.len(), 1);
        assert_eq!(options[0].option_api_name.as_deref(), Some("grade_e"));
        assert_eq!(options[0].active, Some(true));
        assert_eq!(
            options[0].name.as_ref().and_then(|n| n.zh_cn.as_deref()),
            Some("cn")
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
        let req = AddEnumOptionRequest::new(config)
            .request_body(serde_json::json!({"page_token": "tok"}));
        assert_eq!(req.request_body["page_token"], "tok");
    }
}
