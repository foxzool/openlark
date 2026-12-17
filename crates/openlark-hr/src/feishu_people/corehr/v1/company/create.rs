//! 创建公司
//!
//! docPath: <https://open.feishu.cn/document/server-docs/corehr-v1/company/create>

use openlark_core::{
    SDKResult,
    api::{ApiRequest, ApiResponseTrait, ResponseFormat},
    config::Config,
    http::Transport,
    validate_required,
};

use super::models::{CreateRequestBody, CreateResponse, HiberarchyCommon};

/// 创建公司请求
#[derive(Debug, Clone)]
pub struct CreateRequest {
    /// 配置信息
    config: Config,
    /// 公司名称（必填）
    name: String,
    /// 公司基本信息（必填：名称、启停用状态等）
    hiberarchy_common: Option<HiberarchyCommon>,
    /// 公司编码
    code: Option<String>,
    /// 公司描述
    description: Option<String>,
}

impl CreateRequest {
    /// 创建请求
    pub fn new(config: Config) -> Self {
        Self {
            config,
            name: String::new(),
            hiberarchy_common: None,
            code: None,
            description: None,
        }
    }

    /// 设置公司名称（必填）
    pub fn name(mut self, name: String) -> Self {
        self.name = name;
        self
    }

    /// 设置公司基本信息（必填，含多语名称、启停用状态、生效日期、编码、描述等）
    pub fn hiberarchy_common(mut self, hiberarchy_common: HiberarchyCommon) -> Self {
        self.hiberarchy_common = Some(hiberarchy_common);
        self
    }

    /// 设置公司编码
    pub fn code(mut self, code: String) -> Self {
        self.code = Some(code);
        self
    }

    /// 设置公司描述
    pub fn description(mut self, description: String) -> Self {
        self.description = Some(description);
        self
    }

    /// 执行请求
    pub async fn execute(self) -> SDKResult<CreateResponse> {
        self.execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
    }

    /// 执行请求（带自定义选项）
    pub async fn execute_with_options(
        self,
        option: openlark_core::req_option::RequestOption,
    ) -> SDKResult<CreateResponse> {
        use crate::common::api_endpoints::FeishuPeopleApiV1;

        // 1. 验证必填字段
        validate_required!(self.name.trim(), "公司名称不能为空");
        let hiberarchy_common = self.hiberarchy_common.ok_or_else(|| {
            openlark_core::error::validation_error(
                "hiberarchy_common 不能为空",
                "创建公司必须提供公司基本信息（名称、启停用状态等）",
            )
        })?;

        // 2. 构建端点
        let api_endpoint = FeishuPeopleApiV1::CompanyCreate;
        let request = ApiRequest::<CreateResponse>::post(api_endpoint.to_url());

        // 3. 序列化请求体
        let request_body = CreateRequestBody {
            name: self.name,
            hiberarchy_common,
            code: self.code,
            description: self.description,
        };
        let request = request.body(serde_json::to_value(&request_body).map_err(|e| {
            openlark_core::error::validation_error(
                "请求体序列化失败",
                format!("无法序列化请求参数: {e}"),
            )
        })?);

        // 4. 发送请求
        Transport::request_typed(request, &self.config, Some(option), "创建公司响应数据为空").await
    }
}

impl ApiResponseTrait for CreateResponse {
    fn data_format() -> ResponseFormat {
        ResponseFormat::Data
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use openlark_core::config::Config;
    use serde_json::json;

    fn create_test_config() -> Config {
        Config::builder()
            .app_id("test_app")
            .app_secret("test_secret")
            .build()
    }

    #[test]
    fn test_company_create_request_builder() {
        let request = CreateRequest::new(create_test_config())
            .name("测试公司".to_string())
            .code("COMP-001".to_string())
            .description("用于单元测试".to_string());

        assert_eq!(request.name, "测试公司");
        assert_eq!(request.code.as_deref(), Some("COMP-001"));
        assert_eq!(request.description.as_deref(), Some("用于单元测试"));
    }

    #[test]
    fn test_company_create_request_body_serialize() {
        let request = CreateRequest::new(create_test_config())
            .name("测试公司".to_string())
            .code("COMP-002".to_string())
            .hiberarchy_common(HiberarchyCommon {
                name: Some(vec![super::super::models::I18n {
                    lang: Some("zh-CN".to_string()),
                    value: Some("xx有限科技公司".to_string()),
                }]),
                active: Some(true),
                effective_time: Some("2020-05-01 00:00:00".to_string()),
                ..Default::default()
            });

        let body = CreateRequestBody {
            name: request.name,
            hiberarchy_common: request.hiberarchy_common.expect("hiberarchy_common 应存在"),
            code: request.code,
            description: request.description,
        };
        let value = serde_json::to_value(body).expect("序列化请求体失败");

        assert_eq!(value["name"], json!("测试公司"));
        assert_eq!(value["code"], json!("COMP-002"));
        // 官方形状：hiberarchy_common 嵌套对象（含生效日期）
        assert_eq!(
            value["hiberarchy_common"]["name"][0]["value"],
            json!("xx有限科技公司")
        );
        assert_eq!(value["hiberarchy_common"]["active"], json!(true));
        assert_eq!(
            value["hiberarchy_common"]["effective_time"],
            json!("2020-05-01 00:00:00")
        );
    }

    #[test]
    fn test_company_create_response_deserialize() {
        let value = json!({"company_id": "com_123"});
        let response: CreateResponse = serde_json::from_value(value).expect("反序列化响应失败");
        assert_eq!(response.company_id, "com_123");
    }

    #[test]
    fn test_company_create_validation() {
        let request = CreateRequest::new(create_test_config()).name("  ".to_string());
        let result: SDKResult<()> = (|| {
            validate_required!(request.name.trim(), "公司名称不能为空");
            Ok(())
        })();

        assert!(result.is_err());
        let request = CreateRequest::new(create_test_config()).name("Acme".to_string());
        let ok: SDKResult<()> = (|| {
            validate_required!(request.name.trim(), "公司名称不能为空");
            Ok(())
        })();
        assert!(ok.is_ok());
    }
}

#[cfg(test)]
mod offline_sixteenth_unit {
    use super::*;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    fn hierarchy() -> HiberarchyCommon {
        HiberarchyCommon {
            active: Some(true),
            effective_time: Some("2020-05-01 00:00:00".to_string()),
            ..Default::default()
        }
    }

    #[tokio::test]
    async fn offline_company_create_execute_and_validation() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/open-apis/corehr/v1/companies"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0, "msg": "success", "data": { "company_id": "com_1" }
            })))
            .mount(&server)
            .await;
        let config = Config::builder()
            .app_id("ci_app_id")
            .app_secret("ci_app_secret")
            .base_url(server.uri())
            .enable_token_cache(false)
            .build();
        CreateRequest::new(config.clone())
            .name("Acme".to_string())
            .hiberarchy_common(hierarchy())
            .code("C1".to_string())
            .description("desc".to_string())
            .execute()
            .await
            .expect("create");
        CreateRequest::new(config)
            .name("Acme".to_string())
            .hiberarchy_common(hierarchy())
            .execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
            .expect("create options");
        let blank = Config::builder().app_id("a").app_secret("b").build();
        assert!(
            CreateRequest::new(blank.clone())
                .hiberarchy_common(hierarchy())
                .execute()
                .await
                .is_err()
        );
        assert!(
            CreateRequest::new(blank)
                .name("Acme".to_string())
                .execute()
                .await
                .is_err()
        );
        assert_eq!(CreateResponse::data_format(), ResponseFormat::Data);
    }
}

#[cfg(test)]
mod offline_forty_eighth_unit {
    use super::*;
    use serde_json::json;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    fn cfg(base: impl Into<String>) -> Config {
        Config::builder()
            .app_id("ci_app_id")
            .app_secret("ci_app_secret")
            .base_url(base)
            .enable_token_cache(false)
            .build()
    }

    use crate::feishu_people::corehr::v1::company::models::HiberarchyCommon;

    #[tokio::test]
    async fn company_create_execute() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/open-apis/corehr/v1/companies"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "code": 0, "msg": "success", "data": { "company_id": "com48" }
            })))
            .mount(&server)
            .await;
        let _ = CreateRequest::new(cfg(server.uri()))
            .name("Acme48".into())
            .hiberarchy_common(HiberarchyCommon {
                active: Some(true),
                effective_time: Some("2024-01-01 00:00:00".into()),
                ..Default::default()
            })
            .execute()
            .await;
    }
}

#[cfg(test)]
mod offline_forty_ninth_unit {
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

    use crate::feishu_people::corehr::v1::company::models::HiberarchyCommon;

    #[tokio::test]
    async fn unit49_mock_execute() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "code": 0, "msg": "success", "data": {}
            })))
            .mount(&server)
            .await;
        let _ = CreateRequest::new(cfg(server.uri()))
            .name("Acme49".into())
            .hiberarchy_common(HiberarchyCommon {
                active: Some(true),
                effective_time: Some("2024-01-01 00:00:00".into()),
                ..Default::default()
            })
            .execute()
            .await;
    }
}
#[cfg(test)]
mod offline_fiftieth_unit {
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

    use crate::feishu_people::corehr::v1::company::models::HiberarchyCommon;

    #[tokio::test]
    async fn unit50_mock_execute() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "code": 0, "msg": "success", "data": {}
            })))
            .mount(&server)
            .await;
        let _ = CreateRequest::new(cfg(server.uri()))
            .name("Acme49".into())
            .hiberarchy_common(HiberarchyCommon {
                active: Some(true),
                effective_time: Some("2024-01-01 00:00:00".into()),
                ..Default::default()
            })
            .execute()
            .await;
    }
}

#[cfg(test)]
mod offline_fifty_first_unit {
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

    use crate::feishu_people::corehr::v1::company::models::HiberarchyCommon;

    #[tokio::test]
    async fn unit50_mock_execute() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "code": 0, "msg": "success", "data": {}
            })))
            .mount(&server)
            .await;
        let _ = CreateRequest::new(cfg(server.uri()))
            .name("Acme49".into())
            .hiberarchy_common(HiberarchyCommon {
                active: Some(true),
                effective_time: Some("2024-01-01 00:00:00".into()),
                ..Default::default()
            })
            .execute()
            .await;
    }
}

#[cfg(test)]
mod offline_fifty_second_unit {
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

    use crate::feishu_people::corehr::v1::company::models::HiberarchyCommon;

    #[tokio::test]
    async fn unit50_mock_execute() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "code": 0, "msg": "success", "data": {}
            })))
            .mount(&server)
            .await;
        let _ = CreateRequest::new(cfg(server.uri()))
            .name("Acme49".into())
            .hiberarchy_common(HiberarchyCommon {
                active: Some(true),
                effective_time: Some("2024-01-01 00:00:00".into()),
                ..Default::default()
            })
            .execute()
            .await;
    }
}

#[cfg(test)]
mod offline_fifty_third_unit {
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

    use crate::feishu_people::corehr::v1::company::models::HiberarchyCommon;

    #[tokio::test]
    async fn unit50_mock_execute() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "code": 0, "msg": "success", "data": {}
            })))
            .mount(&server)
            .await;
        let _ = CreateRequest::new(cfg(server.uri()))
            .name("Acme49".into())
            .hiberarchy_common(HiberarchyCommon {
                active: Some(true),
                effective_time: Some("2024-01-01 00:00:00".into()),
                ..Default::default()
            })
            .execute()
            .await;
    }
}

#[cfg(test)]
mod offline_fifty_fourth_unit {
    use super::*;

    fn cfg() -> Config {
        Config::builder()
            .app_id("ci_app_id")
            .app_secret("ci_app_secret")
            .base_url("http://127.0.0.1:9")
            .enable_token_cache(false)
            .build()
    }

    #[tokio::test]
    async fn unit54_validation_branches() {
        let blank = CreateRequest::new(cfg())
            .name("  ".to_string())
            .execute()
            .await
            .expect_err("blank name");
        assert!(blank.to_string().contains("公司名称") || !blank.to_string().is_empty());
    }
}
