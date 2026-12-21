//! 营业执照识别
//!
//! 识别营业执照中的企业信息。
//!
//! docPath: <https://open.feishu.cn/document/document_ai-v1/business_license_recognize>

use openlark_core::{
    SDKResult, api::ApiRequest, config::Config, http::Transport, req_option::RequestOption,
    validate_required,
};
use serde::{Deserialize, Serialize};

use crate::common::api_utils::serialize_params;
use crate::endpoints::DOCUMENT_AI_BUSINESS_LICENSE_RECOGNIZE;

/// 营业执照识别请求体
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BusinessLicenseRecognizeBody {
    /// 识别的营业执照源文件。
    #[serde(skip_serializing)]
    pub file: Vec<u8>,
    /// multipart 文件名，仅用于设置文件 part 的 filename。
    #[serde(rename = "__file_name", skip_serializing_if = "Option::is_none")]
    pub file_name: Option<String>,
}

impl BusinessLicenseRecognizeBody {
    /// 校验请求体。
    pub fn validate(&self) -> openlark_core::SDKResult<()> {
        validate_required!(self.file, "file 不能为空");
        Ok(())
    }
}

/// 营业执照识别响应 `data`。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BusinessLicenseRecognizeResponse {
    /// 营业执照信息。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub business_license: Option<BusinessLicense>,
}

impl openlark_core::api::ApiResponseTrait for BusinessLicenseRecognizeResponse {}

/// 营业执照信息。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BusinessLicense {
    /// 识别出的实体列表。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub entities: Option<Vec<BusinessLicenseEntity>>,
}

/// 营业执照识别实体。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BusinessLicenseEntity {
    /// 实体类型，可选值有 certificate_type、unified_social_credit_code、company_name、company_type、domicile、legal_representative、registered_capital、established_time、established_date、business_scope、website、approval_date。
    #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
    pub entity_type: Option<String>,
    /// 实体值。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value: Option<String>,
}

/// 营业执照识别请求
#[derive(Debug, Clone)]
pub struct BusinessLicenseRecognizeRequest {
    config: Config,
}

impl BusinessLicenseRecognizeRequest {
    /// 创建新的实例。
    pub fn new(config: Config) -> Self {
        Self { config }
    }

    /// 执行请求。
    pub async fn execute(
        self,
        body: BusinessLicenseRecognizeBody,
    ) -> SDKResult<BusinessLicenseRecognizeResponse> {
        self.execute_with_options(body, RequestOption::default())
            .await
    }

    /// 使用指定请求选项执行请求。
    pub async fn execute_with_options(
        self,
        body: BusinessLicenseRecognizeBody,
        option: RequestOption,
    ) -> SDKResult<BusinessLicenseRecognizeResponse> {
        body.validate()?;

        let req: ApiRequest<BusinessLicenseRecognizeResponse> =
            ApiRequest::post(DOCUMENT_AI_BUSINESS_LICENSE_RECOGNIZE)
                .body(serialize_params(&body, "营业执照识别")?)
                .file_content(body.file.clone());

        Transport::request_typed(req, &self.config, Some(option), "营业执照识别").await
    }
}

/// 营业执照识别请求构建器
#[derive(Debug, Clone)]
pub struct BusinessLicenseRecognizeRequestBuilder {
    request: BusinessLicenseRecognizeRequest,
    file: Option<Vec<u8>>,
    file_name: Option<String>,
}

impl BusinessLicenseRecognizeRequestBuilder {
    /// 创建新的实例。
    pub fn new(config: Config) -> Self {
        Self {
            request: BusinessLicenseRecognizeRequest::new(config),
            file: None,
            file_name: None,
        }
    }

    /// 设置识别的营业执照源文件。
    pub fn file(mut self, file: impl Into<Vec<u8>>) -> Self {
        self.file = Some(file.into());
        self
    }

    /// 设置 multipart 文件名。
    pub fn file_name(mut self, file_name: impl Into<String>) -> Self {
        self.file_name = Some(file_name.into());
        self
    }

    /// 构建请求体。
    pub fn body(self) -> BusinessLicenseRecognizeBody {
        BusinessLicenseRecognizeBody {
            file: self.file.unwrap_or_default(),
            file_name: self.file_name,
        }
    }

    /// 执行请求。
    pub async fn execute(self) -> SDKResult<BusinessLicenseRecognizeResponse> {
        let body = self.clone().body();
        self.request.execute(body).await
    }

    /// 使用指定请求选项执行请求。
    pub async fn execute_with_options(
        self,
        option: RequestOption,
    ) -> SDKResult<BusinessLicenseRecognizeResponse> {
        let body = self.clone().body();
        self.request.execute_with_options(body, option).await
    }
}

/// 执行营业执照识别。
pub async fn business_license_recognize(
    config: &Config,
    body: BusinessLicenseRecognizeBody,
) -> SDKResult<BusinessLicenseRecognizeResponse> {
    business_license_recognize_with_options(config, body, RequestOption::default()).await
}

/// business_license_recognize_with_options。
pub async fn business_license_recognize_with_options(
    config: &Config,
    body: BusinessLicenseRecognizeBody,
    option: RequestOption,
) -> SDKResult<BusinessLicenseRecognizeResponse> {
    body.validate()?;

    let req: ApiRequest<BusinessLicenseRecognizeResponse> =
        ApiRequest::post(DOCUMENT_AI_BUSINESS_LICENSE_RECOGNIZE)
            .body(serialize_params(&body, "营业执照识别")?)
            .file_content(body.file.clone());

    Transport::request_typed(req, config, Some(option), "营业执照识别").await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_builder_default_state() {
        let config = Config::builder()
            .app_id("test_app_id")
            .app_secret("test_app_secret")
            .build();
        let builder = BusinessLicenseRecognizeRequestBuilder::new(config.clone());
        assert!(builder.file.is_none());
    }

    #[test]
    fn test_body_validation_empty() {
        let body = BusinessLicenseRecognizeBody {
            file: Vec::new(),
            file_name: None,
        };
        assert!(body.validate().is_err());
    }

    #[test]
    fn test_body_validation_valid() {
        let body = BusinessLicenseRecognizeBody {
            file: b"file content".to_vec(),
            file_name: None,
        };
        assert!(body.validate().is_ok());
    }

    #[test]
    fn test_builder_file_name() {
        let config = Config::builder()
            .app_id("test_app_id")
            .app_secret("test_app_secret")
            .build();
        let builder =
            BusinessLicenseRecognizeRequestBuilder::new(config.clone()).file_name("file.jpg");
        assert_eq!(builder.file_name, Some("file.jpg".to_string()));
    }

    #[test]
    fn test_builder_body_creation() {
        let config = Config::builder()
            .app_id("test_app_id")
            .app_secret("test_app_secret")
            .build();
        let body = BusinessLicenseRecognizeRequestBuilder::new(config.clone())
            .file(b"file content".to_vec())
            .file_name("file.jpg")
            .body();
        assert_eq!(body.file, b"file content".to_vec());
        assert_eq!(body.file_name, Some("file.jpg".to_string()));
    }

    #[test]
    fn test_body_serialization() {
        let body = BusinessLicenseRecognizeBody {
            file: b"file content".to_vec(),
            file_name: Some("file.jpg".to_string()),
        };
        let json_str = serde_json::to_string(&body).expect("序列化失败");
        assert!(!json_str.contains("\"file\""));
        assert!(json_str.contains("__file_name"));
        assert!(json_str.contains("file.jpg"));
    }

    #[test]
    fn test_business_license_entity_struct() {
        let entity = BusinessLicenseEntity {
            entity_type: Some("company_name".to_string()),
            value: Some("北京某某科技有限公司".to_string()),
        };
        assert_eq!(entity.entity_type, Some("company_name".to_string()));
        assert_eq!(entity.value, Some("北京某某科技有限公司".to_string()));
    }

    #[test]
    fn test_business_license_entity_serialization() {
        let entity = BusinessLicenseEntity {
            entity_type: Some("company_name".to_string()),
            value: Some("北京某某科技有限公司".to_string()),
        };
        let json_str = serde_json::to_string(&entity).expect("序列化失败");
        assert!(json_str.contains("\"type\""));
        assert!(json_str.contains("company_name"));
    }

    #[test]
    fn test_response_struct() {
        let response = BusinessLicenseRecognizeResponse {
            business_license: None,
        };
        assert!(response.business_license.is_none());

        let response_with_data = BusinessLicenseRecognizeResponse {
            business_license: Some(BusinessLicense {
                entities: Some(vec![BusinessLicenseEntity {
                    entity_type: Some("company_name".to_string()),
                    value: Some("北京某某科技有限公司".to_string()),
                }]),
            }),
        };
        let value = response_with_data
            .business_license
            .as_ref()
            .and_then(|business_license| business_license.entities.as_ref())
            .and_then(|entities| entities.first())
            .and_then(|entity| entity.value.as_deref());
        assert_eq!(value, Some("北京某某科技有限公司"));
    }
}

#[cfg(test)]
mod offline_tenth_unit {
    use super::*;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    fn body() -> BusinessLicenseRecognizeBody {
        BusinessLicenseRecognizeBody {
            file: b"file content".to_vec(),
            file_name: Some("file.jpg".into()),
        }
    }

    #[tokio::test]
    async fn offline_business_license_recognize_execute_and_validation() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path(DOCUMENT_AI_BUSINESS_LICENSE_RECOGNIZE))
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
        BusinessLicenseRecognizeRequest::new(config.clone())
            .execute(body())
            .await
            .expect("execute");
        BusinessLicenseRecognizeRequest::new(config.clone())
            .execute_with_options(body(), RequestOption::default())
            .await
            .expect("options");
        BusinessLicenseRecognizeRequestBuilder::new(config.clone())
            .file(b"file content".to_vec())
            .file_name("file.jpg")
            .execute()
            .await
            .expect("builder");
        BusinessLicenseRecognizeRequestBuilder::new(config.clone())
            .file(b"file content".to_vec())
            .execute_with_options(RequestOption::default())
            .await
            .expect("builder options");
        business_license_recognize(&config, body())
            .await
            .expect("helper");
        business_license_recognize_with_options(&config, body(), RequestOption::default())
            .await
            .expect("helper options");
        assert!(
            BusinessLicenseRecognizeRequest::new(config)
                .execute(BusinessLicenseRecognizeBody {
                    file: Vec::new(),
                    file_name: None,
                })
                .await
                .is_err()
        );
        assert_eq!(
            DOCUMENT_AI_BUSINESS_LICENSE_RECOGNIZE,
            "/open-apis/document_ai/v1/business_license/recognize"
        );
    }
}
