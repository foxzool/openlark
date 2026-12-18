//! 创建职级
//!
//! docPath: <https://open.feishu.cn/document/server-docs/contact-v3/job_level/create>

use openlark_core::{
    SDKResult, api::ApiRequest, config::Config, http::Transport, validate_required,
};
use serde::{Deserialize, Serialize};

use crate::{
    common::api_utils::serialize_params,
    contact::contact::v3::job_level::models::{I18nContent, JobLevelResponse},
    endpoints::CONTACT_V3_JOB_LEVELS,
};

/// 创建职级请求体
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateJobLevelBody {
    /// 职级名称。
    pub name: String,
    /// 职级描述。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// 排序值。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub order: Option<i32>,
    /// 状态。
    pub status: bool,
    /// 国际化名称。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub i18n_name: Option<Vec<I18nContent>>,
    /// 国际化描述。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub i18n_description: Option<Vec<I18nContent>>,
}

/// 创建职级请求
pub struct CreateJobLevelRequest {
    /// 配置信息。
    config: Config,
}

impl CreateJobLevelRequest {
    /// 创建新的请求构建器。
    pub fn new(config: Config) -> Self {
        Self { config }
    }

    /// 执行请求
    ///
    /// docPath: <https://open.feishu.cn/document/server-docs/contact-v3/job_level/create>
    pub async fn execute(self, body: CreateJobLevelBody) -> SDKResult<JobLevelResponse> {
        self.execute_with_options(body, openlark_core::req_option::RequestOption::default())
            .await
    }

    /// 使用指定请求选项执行请求。
    pub async fn execute_with_options(
        self,
        body: CreateJobLevelBody,
        option: openlark_core::req_option::RequestOption,
    ) -> SDKResult<JobLevelResponse> {
        validate_required!(body.name, "name 不能为空");

        // url: POST:/open-apis/contact/v3/job_levels
        let req: ApiRequest<JobLevelResponse> =
            ApiRequest::post(CONTACT_V3_JOB_LEVELS).body(serialize_params(&body, "创建职级")?);

        Transport::request_typed(req, &self.config, Some(option), "创建职级").await
    }
}

#[cfg(test)]
#[allow(unused_imports)]
mod tests {
    use super::*;

    #[test]
    fn test_create_job_level_request_builder() {
        let config = Config::builder()
            .app_id("test_app")
            .app_secret("test_secret")
            .build();
        let request = CreateJobLevelRequest::new(config);

        // 验证 request 被成功创建且配置正确
        assert_eq!(request.config.app_id(), "test_app");
    }

    #[test]
    fn test_create_job_level_request_new() {
        let config = Config::builder()
            .app_id("test_app")
            .app_secret("test_secret")
            .build();
        let request = CreateJobLevelRequest::new(config);

        // 验证配置正确
        assert_eq!(request.config.app_id(), "test_app");
        assert_eq!(request.config.app_secret(), "test_secret");
    }

    #[test]
    fn test_create_job_level_body() {
        let body = CreateJobLevelBody {
            name: "P8".to_string(),
            description: Some("Senior Engineer".to_string()),
            order: Some(8),
            status: true,
            i18n_name: None,
            i18n_description: None,
        };

        assert_eq!(body.name, "P8");
        assert_eq!(body.description, Some("Senior Engineer".to_string()));
        assert_eq!(body.order, Some(8));
        assert!(body.status);
    }

    #[test]
    fn test_create_job_level_body_minimal() {
        let body = CreateJobLevelBody {
            name: "P1".to_string(),
            description: None,
            order: None,
            status: false,
            i18n_name: None,
            i18n_description: None,
        };

        assert_eq!(body.name, "P1");
        assert!(body.description.is_none());
        assert!(body.order.is_none());
        assert!(!body.status);
    }
}

#[cfg(test)]
mod offline_forty_first_unit {
    use super::*;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    fn offline_plain_config() -> Config {
        Config::builder().app_id("ci").app_secret("ci").build()
    }

    fn offline_mock_config(base: String) -> Config {
        Config::builder()
            .app_id("ci")
            .app_secret("ci")
            .base_url(base)
            .enable_token_cache(false)
            .build()
    }

    fn body() -> CreateJobLevelBody {
        CreateJobLevelBody {
            name: "P8".into(),
            description: None,
            order: None,
            status: true,
            i18n_name: None,
            i18n_description: None,
        }
    }

    #[tokio::test]
    async fn offline_job_level_create() {
        assert!(
            CreateJobLevelRequest::new(offline_plain_config())
                .execute(CreateJobLevelBody {
                    name: " ".into(),
                    description: None,
                    order: None,
                    status: true,
                    i18n_name: None,
                    i18n_description: None
                })
                .await
                .is_err()
        );

        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/open-apis/contact/v3/job_levels"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0, "msg": "success", "data": { "job_level": {} }
            })))
            .mount(&server)
            .await;

        CreateJobLevelRequest::new(offline_mock_config(server.uri()))
            .execute(body())
            .await
            .expect("create");
        CreateJobLevelRequest::new(offline_mock_config(server.uri()))
            .execute_with_options(body(), openlark_core::req_option::RequestOption::default())
            .await
            .expect("options");
    }
}
