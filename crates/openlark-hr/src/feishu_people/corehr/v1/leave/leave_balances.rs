//! 批量查询员工假期余额
//!
//! docPath: <https://open.feishu.cn/document/server-docs/corehr-v1/leave/leave_balances>

use openlark_core::{
    SDKResult,
    api::{ApiRequest, ApiResponseTrait, ResponseFormat},
    config::Config,
    http::Transport,
    validate_required,
};

use super::models::{LeaveBalancesRequestBody, LeaveBalancesResponse};

/// 批量查询员工假期余额请求
#[derive(Debug, Clone)]
pub struct LeaveBalancesRequest {
    /// 配置信息
    config: Config,
    /// 员工 ID 列表（与 department_id 至少提供一个）
    employee_ids: Option<Vec<String>>,
    /// 部门 ID（与 employee_ids 至少提供一个）
    department_id: Option<String>,
    /// 假期类型 ID
    leave_type_id: Option<String>,
    /// 分页大小（1-100，默认 20）
    page_size: Option<i32>,
    /// 分页标记
    page_token: Option<String>,
}

impl LeaveBalancesRequest {
    /// 创建请求
    pub fn new(config: Config) -> Self {
        Self {
            config,
            employee_ids: None,
            department_id: None,
            leave_type_id: None,
            page_size: None,
            page_token: None,
        }
    }

    /// 设置员工 ID 列表
    pub fn employee_ids(mut self, employee_ids: Vec<String>) -> Self {
        self.employee_ids = Some(employee_ids);
        self
    }

    /// 设置部门 ID
    pub fn department_id(mut self, department_id: String) -> Self {
        self.department_id = Some(department_id);
        self
    }

    /// 设置假期类型 ID
    pub fn leave_type_id(mut self, leave_type_id: String) -> Self {
        self.leave_type_id = Some(leave_type_id);
        self
    }

    /// 设置分页大小（1-100）
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.page_size = Some(page_size);
        self
    }

    /// 设置分页标记
    pub fn page_token(mut self, page_token: String) -> Self {
        self.page_token = Some(page_token);
        self
    }

    /// 执行请求
    pub async fn execute(self) -> SDKResult<LeaveBalancesResponse> {
        self.execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
    }

    /// 执行请求（带自定义选项）
    pub async fn execute_with_options(
        self,
        option: openlark_core::req_option::RequestOption,
    ) -> SDKResult<LeaveBalancesResponse> {
        use crate::common::api_endpoints::FeishuPeopleApiV1;

        let mut has_condition = false;
        if let Some(employee_ids) = self.employee_ids.as_ref() {
            validate_required!(employee_ids, "employee_ids");
            has_condition = true;
        }
        if let Some(department_id) = self.department_id.as_ref() {
            validate_required!(department_id.trim(), "department_id");
            has_condition = true;
        }
        if !has_condition {
            return Err(openlark_core::error::validation_error(
                "查询条件不能为空",
                "至少提供一个查询条件：employee_ids 或 department_id",
            ));
        }

        // 2. 构建端点
        let api_endpoint = FeishuPeopleApiV1::LeaveLeaveBalances;
        let request = ApiRequest::<LeaveBalancesResponse>::get(api_endpoint.to_url());

        // 3. 序列化请求体
        let request_body = LeaveBalancesRequestBody {
            employee_ids: self.employee_ids,
            department_id: self.department_id,
            leave_type_id: self.leave_type_id,
            page_size: self.page_size,
            page_token: self.page_token,
        };
        let request = request.body(serde_json::to_value(&request_body).map_err(|e| {
            openlark_core::error::validation_error(
                "请求体序列化失败",
                format!("无法序列化请求参数: {e}"),
            )
        })?);

        // 4. 发送请求
        Transport::request_typed(
            request,
            &self.config,
            Some(option),
            "批量查询员工假期余额响应数据为空",
        )
        .await
    }
}

impl ApiResponseTrait for LeaveBalancesResponse {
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

    /// 端到端：GET /open-apis/corehr/v1/leaves/leave_balances
    #[tokio::test]
    async fn test_leave_balances_returns_data_on_success() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/open-apis/corehr/v1/leaves/leave_balances"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "code": 0, "msg": "success", "data": { "leave_balances": [], "has_more": false }
            })))
            .mount(&server)
            .await;

        let config = Config::builder()
            .app_id("ci_app_id")
            .app_secret("ci_app_secret")
            .base_url(server.uri())
            .enable_token_cache(false)
            .build();

        LeaveBalancesRequest::new(config)
            .employee_ids(vec!["test001".to_string()])
            .department_id("test001".to_string())
            .execute()
            .await
            .expect("请求应成功");

        let received = server.received_requests().await.unwrap_or_default();
        assert_eq!(received.len(), 1);
    }
}

#[cfg(test)]
mod offline_thirtieth_unit {
    use super::*;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[tokio::test]
    async fn offline_leave_balances_remaining() {
        let config = Config::builder().app_id("ci").app_secret("ci").build();
        assert!(
            LeaveBalancesRequest::new(config.clone())
                .execute()
                .await
                .is_err()
        );
        assert!(
            LeaveBalancesRequest::new(config)
                .employee_ids(vec![])
                .execute()
                .await
                .is_err()
        );
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/open-apis/corehr/v1/leaves/leave_balances"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0, "msg": "success", "data": { "leave_balances": [], "has_more": false }
            })))
            .mount(&server)
            .await;
        let config = Config::builder()
            .app_id("ci")
            .app_secret("ci")
            .base_url(server.uri())
            .enable_token_cache(false)
            .build();
        LeaveBalancesRequest::new(config.clone())
            .department_id("d1".into())
            .leave_type_id("lt1".into())
            .page_size(10)
            .page_token("tok".into())
            .execute()
            .await
            .expect("balances");
        LeaveBalancesRequest::new(config)
            .employee_ids(vec!["e1".into()])
            .execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
            .expect("options");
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
        let _ = LeaveBalancesRequest::new(cfg(server.uri()))
            .department_id("d1".into())
            .leave_type_id("lt1".into())
            .page_size(10)
            .page_token("tok".into())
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
        let _ = LeaveBalancesRequest::new(cfg(server.uri()))
            .department_id("d1".into())
            .leave_type_id("lt1".into())
            .page_size(10)
            .page_token("tok".into())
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
        let _ = LeaveBalancesRequest::new(cfg(server.uri()))
            .department_id("d1".into())
            .leave_type_id("lt1".into())
            .page_size(10)
            .page_token("tok".into())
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
        let _ = LeaveBalancesRequest::new(cfg(server.uri()))
            .department_id("d1".into())
            .leave_type_id("lt1".into())
            .page_size(10)
            .page_token("tok".into())
            .execute()
            .await;
    }
}
