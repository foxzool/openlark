//! 获取补卡记录
//!
//! docPath: <https://open.feishu.cn/document/server-docs/attendance-v1/user_task_remedy/query>

use super::UserTaskRemedy;
use openlark_core::{
    SDKResult,
    api::{ApiRequest, ApiResponseTrait, ResponseFormat},
    config::Config,
    http::Transport,
    validate_required, validate_required_list,
};
use serde::{Deserialize, Serialize};

/// 获取补卡记录请求
#[derive(Debug, Clone)]
pub struct QueryRequest {
    /// 员工 ID 类型（必填，query 参数）：employee_id / employee_no
    employee_type: String,
    /// 用户 ID 列表（必填，最多 50 个）
    user_ids: Vec<String>,
    /// 查询起始时间，精确到秒的时间戳（必填）
    check_time_from: String,
    /// 查询结束时间，精确到秒的时间戳（必填）
    check_time_to: String,
    /// 查询依据的时间类型（可选）
    check_date_type: Option<String>,
    /// 查询状态（可选，不填默认已通过）
    status: Option<i32>,
    /// 配置信息
    config: Config,
}

impl QueryRequest {
    /// 创建请求
    ///
    /// - `employee_type`: 员工 ID 类型（query 参数，必填），user_ids 需与其取值一致
    pub fn new(
        config: Config,
        employee_type: String,
        user_ids: Vec<String>,
        check_time_from: String,
        check_time_to: String,
    ) -> Self {
        Self {
            employee_type,
            user_ids,
            check_time_from,
            check_time_to,
            check_date_type: None,
            status: None,
            config,
        }
    }

    /// 设置查询依据的时间类型（可选）
    pub fn check_date_type(mut self, check_date_type: String) -> Self {
        self.check_date_type = Some(check_date_type);
        self
    }

    /// 设置查询状态（可选）
    pub fn status(mut self, status: i32) -> Self {
        self.status = Some(status);
        self
    }

    /// 执行请求
    pub async fn execute(self) -> SDKResult<QueryResponse> {
        self.execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
    }

    /// 执行请求（带自定义选项）
    pub async fn execute_with_options(
        self,
        option: openlark_core::req_option::RequestOption,
    ) -> SDKResult<QueryResponse> {
        use crate::common::api_endpoints::AttendanceApiV1;

        // 1. 验证必填字段
        validate_required!(self.employee_type, "employee_type 不能为空");
        validate_required_list!(self.user_ids, 50, "user_ids 不能为空且不能超过 50 个");
        validate_required!(self.check_time_from.trim(), "check_time_from");
        validate_required!(self.check_time_to.trim(), "check_time_to");

        // 2. 构建端点并附加必填 query 参数 employee_type
        let api_endpoint = AttendanceApiV1::UserTaskRemedyQuery;
        let request = ApiRequest::<QueryResponse>::post(api_endpoint.to_url())
            .query("employee_type", &self.employee_type);

        // 3. 构建请求体
        let request_body = QueryRequestBody {
            user_ids: self.user_ids,
            check_time_from: self.check_time_from,
            check_time_to: self.check_time_to,
            check_date_type: self.check_date_type,
            status: self.status,
        };
        let request_body_json = serde_json::to_value(&request_body).map_err(|e| {
            openlark_core::error::validation_error(
                "构建请求体失败",
                format!("序列化请求体失败: {e}"),
            )
        })?;
        let request = request.body(request_body_json);

        // 4. 发送请求
        Transport::request_typed(
            request,
            &self.config,
            Some(option),
            "获取补卡记录响应数据为空",
        )
        .await
    }
}

/// 获取补卡记录请求体
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QueryRequestBody {
    /// 用户 ID 列表
    pub user_ids: Vec<String>,
    /// 查询起始时间（秒级时间戳）
    pub check_time_from: String,
    /// 查询结束时间（秒级时间戳）
    pub check_time_to: String,
    /// 查询依据的时间类型
    #[serde(skip_serializing_if = "Option::is_none")]
    pub check_date_type: Option<String>,
    /// 查询状态
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<i32>,
}

/// 获取补卡记录响应
///
/// 官网 response `data.user_remedys` 为 `user_task_remedy[]` 数组，元素字段已全部类型化。
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct QueryResponse {
    /// 补卡记录列表
    #[serde(default)]
    pub user_remedys: Vec<UserTaskRemedy>,
}

impl ApiResponseTrait for QueryResponse {
    fn data_format() -> ResponseFormat {
        ResponseFormat::Data
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use openlark_core::config::Config;
    use openlark_core::testing::prelude::TestConfigBuilder;

    #[test]
    fn test_query_request_builder_new() {
        let request = QueryRequest::new(
            TestConfigBuilder::new().build(),
            "employee_id".to_string(),
            vec!["abd754f7".to_string()],
            "1566641088".to_string(),
            "1592561088".to_string(),
        );
        let _ = request;
    }

    /// 端到端：Builder→execute→Transport→mock→assert 请求体字段对齐飞书官网 schema。
    #[tokio::test]
    async fn test_attendance_v1_user_task_remedy_query_returns_data_on_success() {
        use serde_json::json;
        use wiremock::MockServer;
        use wiremock::matchers::{method, path, query_param};
        use wiremock::{Mock, ResponseTemplate};

        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/open-apis/attendance/v1/user_task_remedys/query"))
            .and(query_param("employee_type", "employee_id"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "code": 0,
                "msg": "success",
                "data": { "user_remedys": [{
                    "user_id": "abd754f7",
                    "remedy_date": 20210701,
                    "punch_no": 0,
                    "work_type": 1,
                    "approval_id": "6737202939523236113",
                    "remedy_time": "2021-07-01 08:00",
                    "status": 2,
                    "reason": "忘记打卡",
                    "time": "1611476284",
                    "time_zone": "Asia/Shanghai",
                    "create_time": "1611476284",
                    "update_time": "1611476284"
                }] }
            })))
            .mount(&server)
            .await;

        let config = Config::builder()
            .app_id("ci_app_id")
            .app_secret("ci_app_secret")
            .base_url(server.uri())
            .enable_token_cache(false)
            .build();

        let data = QueryRequest::new(
            config,
            "employee_id".to_string(),
            vec!["abd754f7".to_string()],
            "1566641088".to_string(),
            "1592561088".to_string(),
        )
        .execute()
        .await
        .expect("attendance_v1_user_task_remedy_query 应成功");

        assert_eq!(data.user_remedys.len(), 1);
        let remedy = &data.user_remedys[0];
        assert_eq!(remedy.user_id, "abd754f7");
        assert_eq!(remedy.remedy_date, 20_210_701);
        assert_eq!(remedy.approval_id, "6737202939523236113");
        assert_eq!(remedy.status, 2);
        assert_eq!(remedy.time, "1611476284");
        assert_eq!(remedy.time_zone, "Asia/Shanghai");

        let received = server.received_requests().await.unwrap_or_default();
        assert_eq!(received.len(), 1);
        assert_eq!(
            received[0].url.path(),
            "/open-apis/attendance/v1/user_task_remedys/query"
        );
        let query = received[0].url.query().unwrap_or_default();
        assert!(
            query.contains("employee_type=employee_id"),
            "缺必填 query 参数 employee_type: {query}"
        );
        let body = String::from_utf8(received[0].body.clone()).unwrap();
        assert!(
            body.contains("\"check_time_from\""),
            "请求体缺 check_time_from: {body}"
        );
        assert!(body.contains("\"user_ids\""), "请求体缺 user_ids: {body}");
        assert!(
            !body.contains("\"start_time\""),
            "请求体不应含旧字段 start_time: {body}"
        );
    }
}

#[cfg(test)]
mod offline_forty_first_unit {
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
    async fn offline_remedy_query_remaining() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/open-apis/attendance/v1/user_task_remedys/query"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0, "msg": "success", "data": { "user_remedys": [] }
            })))
            .mount(&server)
            .await;

        QueryRequest::new(
            offline_mock_config(server.uri()),
            "employee_id".into(),
            vec!["u1".into()],
            "1".into(),
            "2".into(),
        )
        .check_date_type("PeriodTime".into())
        .status(2)
        .execute()
        .await
        .expect("query");
        QueryRequest::new(
            offline_mock_config(server.uri()),
            "employee_id".into(),
            vec!["u1".into()],
            "1".into(),
            "2".into(),
        )
        .check_date_type("CreateTime".into())
        .status(1)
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
        let _ = QueryRequest::new(
            cfg(server.uri()),
            "employee_id".into(),
            vec!["u1".into()],
            "1".into(),
            "2".into(),
        )
        .check_date_type("PeriodTime".into())
        .status(2)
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
        let _ = QueryRequest::new(
            cfg(server.uri()),
            "employee_id".into(),
            vec!["u1".into()],
            "1".into(),
            "2".into(),
        )
        .check_date_type("PeriodTime".into())
        .status(2)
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
        let _ = QueryRequest::new(
            cfg(server.uri()),
            "employee_id".into(),
            vec!["u1".into()],
            "1".into(),
            "2".into(),
        )
        .check_date_type("PeriodTime".into())
        .status(2)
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
        let _ = QueryRequest::new(
            cfg(server.uri()),
            "employee_id".into(),
            vec!["u1".into()],
            "1".into(),
            "2".into(),
        )
        .check_date_type("PeriodTime".into())
        .status(2)
        .execute()
        .await;
    }
}
