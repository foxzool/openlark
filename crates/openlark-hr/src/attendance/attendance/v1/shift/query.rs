//! 按名称查询班次
//!
//! docPath: <https://open.feishu.cn/document/server-docs/attendance-v1/shift/query>

use openlark_core::{
    SDKResult,
    api::{ApiRequest, ApiResponseTrait, ResponseFormat},
    config::Config,
    http::Transport,
    validate_required,
};

use super::models::QueryShiftResponse;

/// 按名称查询班次请求
#[derive(Debug, Clone)]
pub struct QueryShiftRequest {
    /// 班次名称（必填）
    shift_name: String,
    /// 分页大小（可选，默认 50，最大 100）
    page_size: Option<i32>,
    /// 分页标记（可选）
    page_token: Option<String>,
    /// 配置信息
    config: Config,
}

impl QueryShiftRequest {
    /// 创建请求
    pub fn new(config: Config) -> Self {
        Self {
            shift_name: String::new(),
            page_size: None,
            page_token: None,
            config,
        }
    }

    /// 设置班次名称（必填）
    pub fn shift_name(mut self, shift_name: String) -> Self {
        self.shift_name = shift_name;
        self
    }

    /// 设置分页大小（可选，默认 50，最大 100）
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.page_size = Some(page_size);
        self
    }

    /// 设置分页标记（可选）
    pub fn page_token(mut self, page_token: String) -> Self {
        self.page_token = Some(page_token);
        self
    }

    /// 执行请求
    pub async fn execute(self) -> SDKResult<QueryShiftResponse> {
        self.execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
    }

    /// 执行请求（带自定义选项）
    pub async fn execute_with_options(
        self,
        option: openlark_core::req_option::RequestOption,
    ) -> SDKResult<QueryShiftResponse> {
        use crate::common::api_endpoints::AttendanceApiV1;

        // 1. 验证必填字段
        validate_required!(self.shift_name.trim(), "班次名称不能为空");

        // 2. 构建端点
        let api_endpoint = AttendanceApiV1::ShiftQuery;
        let mut request = ApiRequest::<QueryShiftResponse>::post(api_endpoint.to_url());

        // 3. 添加查询参数（必填 + 可选）
        request = request.query("shift_name", &self.shift_name);
        if let Some(page_size) = self.page_size {
            request = request.query("page_size", page_size.to_string());
        }
        if let Some(ref page_token) = self.page_token {
            request = request.query("page_token", page_token);
        }

        // 4. 发送请求
        Transport::request_typed(request, &self.config, Some(option), "查询班次响应数据为空").await
    }
}

impl ApiResponseTrait for QueryShiftResponse {
    fn data_format() -> ResponseFormat {
        ResponseFormat::Data
    }
}

#[cfg(test)]
#[allow(unused_imports)]
mod tests {
    use super::*;
    use openlark_core::config::Config;
    use openlark_core::testing::prelude::TestConfigBuilder;

    #[test]
    fn test_query_shift_request_builder_new() {
        let request =
            QueryShiftRequest::new(TestConfigBuilder::new().build()).shift_name("test".to_string());
        let _ = request;
    }

    #[test]
    fn test_query_shift_request_validation_fails_on_default_request() {
        let request = QueryShiftRequest::new(TestConfigBuilder::new().build());
        let rt = tokio::runtime::Runtime::new().expect("创建 tokio runtime 失败");
        let result = rt.block_on(request.execute());
        assert!(result.is_err());
    }
    /// 端到端：Builder→execute→Transport→mock→assert 响应解析 + 实际请求形状。
    #[tokio::test]
    async fn test_attendance_v1_shift_query_returns_data_on_success() {
        use serde_json::json;
        use wiremock::MockServer;
        use wiremock::matchers::{method, path};
        use wiremock::{Mock, ResponseTemplate};

        let server = MockServer::start().await;
        let data_body: serde_json::Value =
            serde_json::from_str(r#"{"shift_list": [], "has_more": false}"#).unwrap();
        Mock::given(method("POST"))
            .and(path("/open-apis/attendance/v1/shifts/query"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "code": 0,
                "msg": "success",
                "data": data_body
            })))
            .mount(&server)
            .await;

        let config = Config::builder()
            .app_id("ci_app_id")
            .app_secret("ci_app_secret")
            .base_url(server.uri())
            .enable_token_cache(false)
            .build();

        let data = QueryShiftRequest::new(config)
            .shift_name("shift_name_val".to_string())
            .execute()
            .await
            .expect("attendance_v1_shift_query 应成功");

        let _ = &data;

        let received = server.received_requests().await.unwrap_or_default();
        assert_eq!(received.len(), 1);
        assert_eq!(
            received[0].url.path(),
            "/open-apis/attendance/v1/shifts/query"
        );
    }
}

#[cfg(test)]
mod offline_forty_sixth_unit {
    use super::*;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    fn offline_mock_config(base: String) -> Config {
        Config::builder()
            .app_id("ci")
            .app_secret("ci")
            .base_url(base)
            .enable_token_cache(false)
            .build()
    }

    #[tokio::test]
    async fn offline_shift_query_remaining() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/open-apis/attendance/v1/shifts/query"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0, "msg": "success", "data": { "shift_list": [], "has_more": false }
            })))
            .mount(&server)
            .await;

        QueryShiftRequest::new(offline_mock_config(server.uri()))
            .shift_name("班次46".into())
            .page_size(20)
            .page_token("page46".into())
            .execute()
            .await
            .expect("query");
        QueryShiftRequest::new(offline_mock_config(server.uri()))
            .shift_name("班次46".into())
            .page_size(10)
            .page_token("page46".into())
            .execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
            .expect("options");
    }
}
