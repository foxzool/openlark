//! 新建合同
//!
//! docPath: <https://open.feishu.cn/document/server-docs/corehr-v1/contract/create>

use openlark_core::{
    SDKResult,
    api::{ApiRequest, ApiResponseTrait, ResponseFormat},
    config::Config,
    http::Transport,
    validate_required,
};

use super::models::{CreateRequestBody, CreateResponse, CustomField};

/// 新建合同请求
#[derive(Debug, Clone)]
pub struct CreateRequest {
    /// 配置信息
    config: Config,
    /// 员工 ID（必填）
    employee_id: String,
    /// 雇佣 ID（必填）
    employment_id: String,
    /// 合同签约公司 ID（必填）
    first_party_company_id: String,
    /// 合同开始日期（格式：YYYY-MM-DD HH:mm:ss，必填）
    effective_time: String,
    /// 合同编号
    contract_number: Option<String>,
    /// 合同开始日期
    start_date: Option<String>,
    /// 合同结束日期
    end_date: Option<String>,
    /// 合同类型
    contract_type: Option<i32>,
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

impl CreateRequest {
    /// 创建请求
    pub fn new(config: Config) -> Self {
        Self {
            config,
            employee_id: String::new(),
            employment_id: String::new(),
            first_party_company_id: String::new(),
            effective_time: String::new(),
            contract_number: None,
            start_date: None,
            end_date: None,
            contract_type: None,
            signing_date: None,
            probation_start_date: None,
            probation_end_date: None,
            probation_duration: None,
            file_ids: None,
            custom_fields: None,
        }
    }

    /// 设置员工 ID（必填）
    pub fn employee_id(mut self, employee_id: String) -> Self {
        self.employee_id = employee_id;
        self
    }

    /// 设置雇佣 ID（必填，可通过搜索员工信息接口获得）
    pub fn employment_id(mut self, employment_id: String) -> Self {
        self.employment_id = employment_id;
        self
    }

    /// 设置合同签约公司 ID（必填，可通过查询单个公司接口获得）
    pub fn first_party_company_id(mut self, first_party_company_id: String) -> Self {
        self.first_party_company_id = first_party_company_id;
        self
    }

    /// 设置合同开始日期（必填，格式：YYYY-MM-DD HH:mm:ss）
    pub fn effective_time(mut self, effective_time: String) -> Self {
        self.effective_time = effective_time;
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
        validate_required!(self.employee_id.trim(), "员工 ID 不能为空");
        validate_required!(self.employment_id.trim(), "雇佣 ID 不能为空");
        validate_required!(
            self.first_party_company_id.trim(),
            "合同签约公司 ID 不能为空"
        );
        validate_required!(self.effective_time.trim(), "合同开始日期不能为空");

        // 2. 构建端点
        let api_endpoint = FeishuPeopleApiV1::ContractCreate;
        let request = ApiRequest::<CreateResponse>::post(api_endpoint.to_url());

        // 3. 序列化请求体
        let request_body = CreateRequestBody {
            employee_id: self.employee_id,
            employment_id: self.employment_id,
            first_party_company_id: self.first_party_company_id,
            effective_time: self.effective_time,
            contract_number: self.contract_number,
            start_date: self.start_date,
            end_date: self.end_date,
            contract_type: self.contract_type,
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
        Transport::request_typed(request, &self.config, Some(option), "新建合同响应数据为空").await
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
    use serde_json::json;
    use wiremock::MockServer;
    use wiremock::matchers::{body_partial_json, method, path};
    use wiremock::{Mock, ResponseTemplate};

    /// 端到端：POST /open-apis/corehr/v1/contracts
    #[tokio::test]
    async fn test_create_returns_data_on_success() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/open-apis/corehr/v1/contracts"))
            .and(body_partial_json(json!({
                "employment_id": "6893013238632416776",
                "first_party_company_id": "6892686614112241165",
                "effective_time": "2050-01-01 00:00:00"
            })))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "code": 0, "msg": "success", "data": { "contract_id": "" }
            })))
            .mount(&server)
            .await;

        let config = Config::builder()
            .app_id("ci_app_id")
            .app_secret("ci_app_secret")
            .base_url(server.uri())
            .enable_token_cache(false)
            .build();

        CreateRequest::new(config)
            .employee_id("test001".to_string())
            .employment_id("6893013238632416776".to_string())
            .first_party_company_id("6892686614112241165".to_string())
            .effective_time("2050-01-01 00:00:00".to_string())
            .execute()
            .await
            .expect("请求应成功");

        let received = server.received_requests().await.unwrap_or_default();
        assert_eq!(received.len(), 1);
    }
}

#[cfg(test)]
mod offline_twelfth_unit {
    use super::*;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[tokio::test]
    async fn offline_contract_create_setters_and_options() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/open-apis/corehr/v1/contracts"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0, "msg": "success", "data": { "contract_id": "c1" }
            })))
            .mount(&server)
            .await;
        let config = Config::builder()
            .app_id("ci_app_id")
            .app_secret("ci_app_secret")
            .base_url(server.uri())
            .enable_token_cache(false)
            .build();
        let created = CreateRequest::new(config)
            .employee_id("e1".into())
            .employment_id("emp".into())
            .first_party_company_id("co".into())
            .effective_time("2050-01-01 00:00:00".into())
            .contract_number("C-1".into())
            .start_date("2024-01-01".into())
            .end_date("2025-01-01".into())
            .contract_type(1)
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
            .expect("create options");
        assert_eq!(created.contract_id, "c1");
        let blank = Config::builder().app_id("a").app_secret("b").build();
        assert!(
            CreateRequest::new(blank.clone())
                .employee_id(" ".into())
                .employment_id("emp".into())
                .first_party_company_id("co".into())
                .effective_time("t".into())
                .execute()
                .await
                .is_err()
        );
        assert!(
            CreateRequest::new(blank.clone())
                .employee_id("e".into())
                .employment_id(" ".into())
                .first_party_company_id("co".into())
                .effective_time("t".into())
                .execute()
                .await
                .is_err()
        );
        assert!(
            CreateRequest::new(blank.clone())
                .employee_id("e".into())
                .employment_id("emp".into())
                .first_party_company_id(" ".into())
                .effective_time("t".into())
                .execute()
                .await
                .is_err()
        );
        assert!(
            CreateRequest::new(blank)
                .employee_id("e".into())
                .employment_id("emp".into())
                .first_party_company_id("co".into())
                .effective_time(" ".into())
                .execute()
                .await
                .is_err()
        );
        assert_eq!(CreateResponse::data_format(), ResponseFormat::Data);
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
        let _ = CreateRequest::new(cfg(server.uri()))
            .employee_id("test001".to_string())
            .employment_id("6893013238632416776".to_string())
            .first_party_company_id("6892686614112241165".to_string())
            .effective_time("2050-01-01 00:00:00".to_string())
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
        let _ = CreateRequest::new(cfg(server.uri()))
            .employee_id("test001".to_string())
            .employment_id("6893013238632416776".to_string())
            .first_party_company_id("6892686614112241165".to_string())
            .effective_time("2050-01-01 00:00:00".to_string())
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
        let _ = CreateRequest::new(cfg(server.uri()))
            .employee_id("test001".to_string())
            .employment_id("6893013238632416776".to_string())
            .first_party_company_id("6892686614112241165".to_string())
            .effective_time("2050-01-01 00:00:00".to_string())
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
        let _ = CreateRequest::new(cfg(server.uri()))
            .employee_id("test001".to_string())
            .employment_id("6893013238632416776".to_string())
            .first_party_company_id("6892686614112241165".to_string())
            .effective_time("2050-01-01 00:00:00".to_string())
            .execute()
            .await;
    }
}
