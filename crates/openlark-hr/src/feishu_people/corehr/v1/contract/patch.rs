//! 更新合同
//!
//! docPath: <https://open.feishu.cn/document/server-docs/corehr-v1/contract/patch>

use openlark_core::{
    SDKResult,
    api::{ApiRequest, ApiResponseTrait, ResponseFormat},
    config::Config,
    http::Transport,
    validate_required,
};

use super::models::{CustomField, PatchRequestBody, PatchResponse};

/// 更新合同请求
#[derive(Debug, Clone)]
pub struct PatchRequest {
    /// 配置信息
    config: Config,
    /// 合同 ID（必填）
    contract_id: String,
    /// 合同编号
    contract_number: Option<String>,
    /// 合同开始日期
    start_date: Option<String>,
    /// 合同结束日期
    end_date: Option<String>,
    /// 合同类型
    contract_type: Option<i32>,
    /// 合同状态
    status: Option<i32>,
    /// 签订日期
    signing_date: Option<String>,
    /// 试用期开始日期
    probation_start_date: Option<String>,
    /// 试用期结束日期
    probation_end_date: Option<String>,
    /// 试用期时长（月）
    probation_duration: Option<i32>,
    /// 合同文件 ID 列表
    file_ids: Option<Vec<String>>,
    /// 自定义字段
    custom_fields: Option<Vec<CustomField>>,
}

impl PatchRequest {
    /// 创建请求
    pub fn new(config: Config) -> Self {
        Self {
            config,
            contract_id: String::new(),
            contract_number: None,
            start_date: None,
            end_date: None,
            contract_type: None,
            status: None,
            signing_date: None,
            probation_start_date: None,
            probation_end_date: None,
            probation_duration: None,
            file_ids: None,
            custom_fields: None,
        }
    }

    /// 设置合同 ID（必填）
    pub fn contract_id(mut self, contract_id: String) -> Self {
        self.contract_id = contract_id;
        self
    }

    /// 设置合同编号
    pub fn contract_number(mut self, contract_number: String) -> Self {
        self.contract_number = Some(contract_number);
        self
    }

    /// 设置合同开始日期
    pub fn start_date(mut self, start_date: String) -> Self {
        self.start_date = Some(start_date);
        self
    }

    /// 设置合同结束日期
    pub fn end_date(mut self, end_date: String) -> Self {
        self.end_date = Some(end_date);
        self
    }

    /// 设置合同类型
    pub fn contract_type(mut self, contract_type: i32) -> Self {
        self.contract_type = Some(contract_type);
        self
    }

    /// 设置合同状态
    pub fn status(mut self, status: i32) -> Self {
        self.status = Some(status);
        self
    }

    /// 设置签订日期
    pub fn signing_date(mut self, signing_date: String) -> Self {
        self.signing_date = Some(signing_date);
        self
    }

    /// 设置试用期开始日期
    pub fn probation_start_date(mut self, probation_start_date: String) -> Self {
        self.probation_start_date = Some(probation_start_date);
        self
    }

    /// 设置试用期结束日期
    pub fn probation_end_date(mut self, probation_end_date: String) -> Self {
        self.probation_end_date = Some(probation_end_date);
        self
    }

    /// 设置试用期时长（月）
    pub fn probation_duration(mut self, probation_duration: i32) -> Self {
        self.probation_duration = Some(probation_duration);
        self
    }

    /// 设置合同文件 ID 列表
    pub fn file_ids(mut self, file_ids: Vec<String>) -> Self {
        self.file_ids = Some(file_ids);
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
        validate_required!(self.contract_id.trim(), "合同 ID 不能为空");

        // 2. 构建端点
        let api_endpoint = FeishuPeopleApiV1::ContractPatch(self.contract_id.clone());
        let request = ApiRequest::<PatchResponse>::patch(api_endpoint.to_url());

        // 3. 序列化请求体
        let request_body = PatchRequestBody {
            contract_id: self.contract_id,
            contract_number: self.contract_number,
            start_date: self.start_date,
            end_date: self.end_date,
            contract_type: self.contract_type,
            status: self.status,
            signing_date: self.signing_date,
            probation_start_date: self.probation_start_date,
            probation_end_date: self.probation_end_date,
            probation_duration: self.probation_duration,
            file_ids: self.file_ids,
            custom_fields: self.custom_fields,
        };
        let request = request.body(serde_json::to_value(&request_body).map_err(|e| {
            openlark_core::error::validation_error(
                "请求体序列化失败",
                format!("无法序列化请求参数: {e}"),
            )
        })?);

        // 4. 发送请求
        Transport::request_typed(request, &self.config, Some(option), "更新合同响应数据为空").await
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

    /// 端到端：PATCH /open-apis/corehr/v1/contracts/test001
    #[tokio::test]
    async fn test_patch_returns_data_on_success() {
        let server = MockServer::start().await;
        Mock::given(method("PATCH"))
            .and(path("/open-apis/corehr/v1/contracts/test001"))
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
            .contract_id("test001".to_string())
            .execute()
            .await
            .expect("请求应成功");

        let received = server.received_requests().await.unwrap_or_default();
        assert_eq!(received.len(), 1);
    }
}

#[cfg(test)]
mod offline_eleventh_unit {
    use super::*;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[tokio::test]
    async fn offline_contract_patch_setters_and_options() {
        let server = MockServer::start().await;
        Mock::given(method("PATCH"))
            .and(path("/open-apis/corehr/v1/contracts/test001"))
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
        let patched = PatchRequest::new(config)
            .contract_id("test001".into())
            .contract_number("C-1".into())
            .start_date("2024-01-01".into())
            .end_date("2025-01-01".into())
            .contract_type(1)
            .status(1)
            .signing_date("2024-01-01".into())
            .probation_start_date("2024-01-01".into())
            .probation_end_date("2024-04-01".into())
            .probation_duration(3)
            .file_ids(vec!["file".into()])
            .custom_fields(vec![CustomField {
                field_api_name: "custom".into(),
                field_value: serde_json::json!("v"),
            }])
            .execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
            .expect("patch options");
        assert!(patched.result);
        assert!(
            PatchRequest::new(Config::builder().app_id("a").app_secret("b").build())
                .contract_id(" ".into())
                .execute()
                .await
                .is_err()
        );
        assert_eq!(PatchResponse::data_format(), ResponseFormat::Data);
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
            .contract_id("test001".to_string())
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
            .contract_id("test001".to_string())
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
            .contract_id("test001".to_string())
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
            .contract_id("test001".to_string())
            .execute()
            .await;
    }
}
