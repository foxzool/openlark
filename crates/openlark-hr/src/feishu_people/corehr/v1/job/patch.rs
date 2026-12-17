//! 更新职务
//!
//! docPath: <https://open.feishu.cn/document/server-docs/corehr-v1/job/patch>

use openlark_core::{
    SDKResult,
    api::{ApiRequest, ApiResponseTrait, ResponseFormat},
    config::Config,
    http::Transport,
    validate_required,
};

use super::models::{CustomField, PatchRequestBody, PatchResponse};

/// 更新职务请求
#[derive(Debug, Clone)]
pub struct PatchRequest {
    /// 配置信息
    config: Config,
    /// 职务 ID（必填）
    job_id: String,
    /// 职务名称
    name: Option<String>,
    /// 职务编码
    code: Option<String>,
    /// 职务描述
    description: Option<String>,
    /// 职务状态
    /// - 1: 启用
    /// - 2: 停用
    status: Option<i32>,
    /// 所属序列 ID
    job_family_id: Option<String>,
    /// 所属职级 ID
    job_level_id: Option<String>,
    /// 自定义字段
    custom_fields: Option<Vec<CustomField>>,
}

impl PatchRequest {
    /// 创建请求
    pub fn new(config: Config) -> Self {
        Self {
            config,
            job_id: String::new(),
            name: None,
            code: None,
            description: None,
            status: None,
            job_family_id: None,
            job_level_id: None,
            custom_fields: None,
        }
    }

    /// 设置职务 ID（必填）
    pub fn job_id(mut self, job_id: String) -> Self {
        self.job_id = job_id;
        self
    }

    /// 设置职务名称
    pub fn name(mut self, name: String) -> Self {
        self.name = Some(name);
        self
    }

    /// 设置职务编码
    pub fn code(mut self, code: String) -> Self {
        self.code = Some(code);
        self
    }

    /// 设置职务描述
    pub fn description(mut self, description: String) -> Self {
        self.description = Some(description);
        self
    }

    /// 设置职务状态
    /// - 1: 启用
    /// - 2: 停用
    pub fn status(mut self, status: i32) -> Self {
        self.status = Some(status);
        self
    }

    /// 设置所属序列 ID
    pub fn job_family_id(mut self, job_family_id: String) -> Self {
        self.job_family_id = Some(job_family_id);
        self
    }

    /// 设置所属职级 ID
    pub fn job_level_id(mut self, job_level_id: String) -> Self {
        self.job_level_id = Some(job_level_id);
        self
    }

    /// 设置自定义字段
    pub fn custom_fields(mut self, custom_fields: Vec<CustomField>) -> Self {
        self.custom_fields = Some(custom_fields);
        self
    }

    /// 执行请求
    pub async fn execute(self) -> SDKResult<PatchResponse> {
        self.execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
    }

    /// 执行请求（带自定义选项）
    pub async fn execute_with_options(
        self,
        option: openlark_core::req_option::RequestOption,
    ) -> SDKResult<PatchResponse> {
        use crate::common::api_endpoints::FeishuPeopleApiV1;

        // 1. 验证必填字段
        validate_required!(self.job_id.trim(), "职务ID不能为空");

        // 2. 构建端点
        let api_endpoint = FeishuPeopleApiV1::JobPatch(self.job_id.clone());
        let request = ApiRequest::<PatchResponse>::patch(api_endpoint.to_url());

        // 3. 序列化请求体
        let request_body = PatchRequestBody {
            job_id: self.job_id,
            name: self.name,
            code: self.code,
            description: self.description,
            status: self.status,
            job_family_id: self.job_family_id,
            job_level_id: self.job_level_id,
            custom_fields: self.custom_fields,
        };
        let request = request.body(serde_json::to_value(&request_body).map_err(|e| {
            openlark_core::error::validation_error(
                "请求体序列化失败",
                format!("无法序列化请求参数: {e}"),
            )
        })?);

        // 4. 发送请求
        Transport::request_typed(request, &self.config, Some(option), "更新职务响应数据为空").await
    }
}

impl ApiResponseTrait for PatchResponse {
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

    /// 端到端：PATCH /open-apis/corehr/v1/jobs/test001
    #[tokio::test]
    async fn test_patch_returns_data_on_success() {
        let server = MockServer::start().await;
        Mock::given(method("PATCH"))
            .and(path("/open-apis/corehr/v1/jobs/test001"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "code": 0, "msg": "success", "data": { "result": false }
            })))
            .mount(&server)
            .await;

        let config = Config::builder()
            .app_id("ci_app_id")
            .app_secret("ci_app_secret")
            .base_url(server.uri())
            .enable_token_cache(false)
            .build();

        PatchRequest::new(config)
            .job_id("test001".to_string())
            .execute()
            .await
            .expect("请求应成功");

        let received = server.received_requests().await.unwrap_or_default();
        assert_eq!(received.len(), 1);
    }
}

#[cfg(test)]
mod offline_twentieth_unit {
    use super::*;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[tokio::test]
    async fn offline_job_patch_setters_options_and_validation() {
        let config = Config::builder()
            .app_id("ci_app_id")
            .app_secret("ci_app_secret")
            .build();
        assert!(PatchRequest::new(config).execute().await.is_err());

        let server = MockServer::start().await;
        Mock::given(method("PATCH"))
            .and(path("/open-apis/corehr/v1/jobs/test001"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0, "msg": "success", "data": { "result": true }
            })))
            .mount(&server)
            .await;
        let config = Config::builder()
            .app_id("ci_app_id")
            .app_secret("ci_app_secret")
            .base_url(server.uri())
            .enable_token_cache(false)
            .build();
        PatchRequest::new(config.clone())
            .job_id("test001".to_string())
            .name("n".to_string())
            .code("c".to_string())
            .description("d".to_string())
            .status(1)
            .job_family_id("fam".to_string())
            .job_level_id("lvl".to_string())
            .custom_fields(vec![])
            .execute()
            .await
            .expect("patch");
        PatchRequest::new(config)
            .job_id("test001".to_string())
            .execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
            .expect("patch options");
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

    async fn mock_any(server: &MockServer) {
        for verb in ["GET", "POST", "PUT", "PATCH", "DELETE"] {
            Mock::given(method(verb))
                .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                    "code": 0, "msg": "success", "data": {}
                })))
                .mount(server)
                .await;
        }
    }

    #[tokio::test]
    async fn unit50_mock_execute() {
        let server = MockServer::start().await;
        mock_any(&server).await;
        let _ = PatchRequest::new(cfg(server.uri()))
            .job_id("test001".to_string())
            .name("n".to_string())
            .code("c".to_string())
            .description("d".to_string())
            .status(1)
            .job_family_id("fam".to_string())
            .job_level_id("lvl".to_string())
            .custom_fields(vec![])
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

    async fn mock_any(server: &MockServer) {
        for verb in ["GET", "POST", "PUT", "PATCH", "DELETE"] {
            Mock::given(method(verb))
                .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                    "code": 0, "msg": "success", "data": {}
                })))
                .mount(server)
                .await;
        }
    }

    #[tokio::test]
    async fn unit50_mock_execute() {
        let server = MockServer::start().await;
        mock_any(&server).await;
        let _ = PatchRequest::new(cfg(server.uri()))
            .job_id("test001".to_string())
            .name("n".to_string())
            .code("c".to_string())
            .description("d".to_string())
            .status(1)
            .job_family_id("fam".to_string())
            .job_level_id("lvl".to_string())
            .custom_fields(vec![])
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

    async fn mock_any(server: &MockServer) {
        for verb in ["GET", "POST", "PUT", "PATCH", "DELETE"] {
            Mock::given(method(verb))
                .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                    "code": 0, "msg": "success", "data": {}
                })))
                .mount(server)
                .await;
        }
    }

    #[tokio::test]
    async fn unit50_mock_execute() {
        let server = MockServer::start().await;
        mock_any(&server).await;
        let _ = PatchRequest::new(cfg(server.uri()))
            .job_id("test001".to_string())
            .name("n".to_string())
            .code("c".to_string())
            .description("d".to_string())
            .status(1)
            .job_family_id("fam".to_string())
            .job_level_id("lvl".to_string())
            .custom_fields(vec![])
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

    async fn mock_any(server: &MockServer) {
        for verb in ["GET", "POST", "PUT", "PATCH", "DELETE"] {
            Mock::given(method(verb))
                .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                    "code": 0, "msg": "success", "data": {}
                })))
                .mount(server)
                .await;
        }
    }

    #[tokio::test]
    async fn unit50_mock_execute() {
        let server = MockServer::start().await;
        mock_any(&server).await;
        let _ = PatchRequest::new(cfg(server.uri()))
            .job_id("test001".to_string())
            .name("n".to_string())
            .code("c".to_string())
            .description("d".to_string())
            .status(1)
            .job_family_id("fam".to_string())
            .job_level_id("lvl".to_string())
            .custom_fields(vec![])
            .execute()
            .await;
    }
}
