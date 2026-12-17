//! 导入打卡流水
//!
//! docPath: <https://open.feishu.cn/document/server-docs/attendance-v1/user_flow/batch_create>

use openlark_core::{
    SDKResult,
    api::{ApiRequest, ApiResponseTrait, ResponseFormat},
    config::Config,
    http::Transport,
    validate_required, validate_required_list,
};

use super::models::{BatchCreateUserFlowRequestBody, BatchCreateUserFlowResponse, UserFlowRecord};

/// 导入打卡流水请求
#[derive(Debug, Clone)]
pub struct BatchCreateUserFlowRequest {
    /// 员工 ID 类型（必填，query 参数，可选值：employee_id、employee_no）
    employee_type: String,
    /// 打卡流水记录列表
    flow_records: Vec<UserFlowRecord>,
    /// 配置信息
    config: Config,
}

impl BatchCreateUserFlowRequest {
    /// 创建请求
    pub fn new(config: Config) -> Self {
        Self {
            employee_type: String::new(),
            flow_records: Vec::new(),
            config,
        }
    }

    /// 设置员工 ID 类型（必填，query 参数）
    pub fn employee_type(mut self, employee_type: String) -> Self {
        self.employee_type = employee_type;
        self
    }

    /// 添加打卡流水记录
    pub fn add_flow_record(mut self, record: UserFlowRecord) -> Self {
        self.flow_records.push(record);
        self
    }

    /// 设置打卡流水记录列表
    pub fn flow_records(mut self, records: Vec<UserFlowRecord>) -> Self {
        self.flow_records = records;
        self
    }

    /// 执行请求
    pub async fn execute(self) -> SDKResult<BatchCreateUserFlowResponse> {
        self.execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
    }

    /// 执行请求（带自定义选项）
    pub async fn execute_with_options(
        self,
        option: openlark_core::req_option::RequestOption,
    ) -> SDKResult<BatchCreateUserFlowResponse> {
        use crate::common::api_endpoints::AttendanceApiV1;

        // 1. 验证必填字段
        validate_required!(self.employee_type, "employee_type 不能为空");
        validate_required_list!(
            self.flow_records,
            100,
            "打卡流水记录列表不能为空且不能超过 100 个"
        );
        for (idx, record) in self.flow_records.iter().enumerate() {
            validate_required!(
                record.user_id.trim(),
                &format!("第 {} 条记录的用户 ID 不能为空", idx + 1)
            );
            validate_required!(
                record.punch_time.trim(),
                &format!("第 {} 条记录的打卡时间不能为空", idx + 1)
            );
        }

        // 2. 构建端点并附加必填 query 参数 employee_type
        let api_endpoint = AttendanceApiV1::UserFlowBatchCreate;
        let request = ApiRequest::<BatchCreateUserFlowResponse>::post(api_endpoint.to_url())
            .query("employee_type", &self.employee_type);

        // 3. 序列化请求体
        let request_body = BatchCreateUserFlowRequestBody {
            flow_records: self.flow_records,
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
            "导入打卡流水响应数据为空",
        )
        .await
    }
}

impl ApiResponseTrait for BatchCreateUserFlowResponse {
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
    fn test_batch_create_user_flow_request_builder_new() {
        let request = BatchCreateUserFlowRequest::new(TestConfigBuilder::new().build());
        let _ = request;
    }

    #[test]
    fn test_batch_create_user_flow_request_validation_fails_on_default_request() {
        let request = BatchCreateUserFlowRequest::new(TestConfigBuilder::new().build());
        let rt = tokio::runtime::Runtime::new().expect("创建 tokio runtime 失败");
        let result = rt.block_on(request.execute());
        assert!(result.is_err());
    }
    /// 端到端：Builder→execute→Transport→mock→assert 响应解析 + 实际请求形状。
    #[tokio::test]
    async fn test_attendance_v1_user_flow_batch_create_returns_data_on_success() {
        use serde_json::json;
        use wiremock::MockServer;
        use wiremock::matchers::{method, path, query_param};
        use wiremock::{Mock, ResponseTemplate};

        let server = MockServer::start().await;
        let data_body: serde_json::Value = serde_json::from_str(r#"{"results": []}"#).unwrap();
        Mock::given(method("POST"))
            .and(path("/open-apis/attendance/v1/user_flows/batch_create"))
            .and(query_param("employee_type", "employee_id"))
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

        let data = BatchCreateUserFlowRequest::new(config)
            .employee_type("employee_id".to_string())
            .add_flow_record(UserFlowRecord {
                user_id: "user_id_1".to_string(),
                punch_time: "2024-01-01 09:00:00".to_string(),
                punch_type: 1,
                punch_method: 1,
                punch_place_name: None,
                punch_place_id: None,
                longitude: None,
                latitude: None,
                wifi_name: None,
                wifi_mac: None,
                device_id: None,
                device_name: None,
                remark: None,
                photo_list: None,
                out_address: None,
                out_remark: None,
            })
            .execute()
            .await
            .expect("attendance_v1_user_flow_batch_create 应成功");

        let _ = &data;

        let received = server.received_requests().await.unwrap_or_default();
        assert_eq!(received.len(), 1);
        assert_eq!(
            received[0].url.path(),
            "/open-apis/attendance/v1/user_flows/batch_create"
        );
    }
}

#[cfg(test)]
mod offline_forty_second_unit {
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

    fn offline_plain_config() -> Config {
        Config::builder().app_id("ci").app_secret("ci").build()
    }

    fn sample_record(user_id: &str, punch_time: &str) -> UserFlowRecord {
        UserFlowRecord {
            user_id: user_id.into(),
            punch_time: punch_time.into(),
            punch_type: 1,
            punch_method: 1,
            punch_place_name: None,
            punch_place_id: None,
            longitude: None,
            latitude: None,
            wifi_name: None,
            wifi_mac: None,
            device_id: None,
            device_name: None,
            remark: None,
            photo_list: None,
            out_address: None,
            out_remark: None,
        }
    }

    #[tokio::test]
    async fn offline_user_flow_batch_create_remaining() {
        assert!(
            BatchCreateUserFlowRequest::new(offline_plain_config())
                .employee_type("employee_id".into())
                .execute()
                .await
                .is_err()
        );
        assert!(
            BatchCreateUserFlowRequest::new(offline_plain_config())
                .employee_type("employee_id".into())
                .flow_records(vec![sample_record("  ", "2024-01-01 09:00:00")])
                .execute()
                .await
                .is_err()
        );
        assert!(
            BatchCreateUserFlowRequest::new(offline_plain_config())
                .employee_type("employee_id".into())
                .flow_records(vec![sample_record("u_42", "  ")])
                .execute()
                .await
                .is_err()
        );

        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/open-apis/attendance/v1/user_flows/batch_create"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0, "msg": "success", "data": { "results": [] }
            })))
            .mount(&server)
            .await;

        BatchCreateUserFlowRequest::new(offline_mock_config(server.uri()))
            .employee_type("employee_id".into())
            .flow_records(vec![sample_record("u_42", "2024-01-01 09:00:00")])
            .execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
            .expect("options");
    }
}

#[cfg(test)]
mod offline_forty_eighth_unit {
    use super::*;

    #[tokio::test]
    async fn user_flow_batch_create_rejects_empty_records() {
        let err = BatchCreateUserFlowRequest::new(Config::default())
            .employee_type("employee_id".into())
            .execute()
            .await
            .expect_err("empty records");
        assert!(err.to_string().contains("打卡流水") || err.to_string().contains("不能为空"));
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

    #[tokio::test]
    async fn unit49_mock_execute() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "code": 0, "msg": "success", "data": {}
            })))
            .mount(&server)
            .await;
        let _ = BatchCreateUserFlowRequest::new(cfg(server.uri()))
            .employee_type("employee_id".into())
            .flow_records(vec![UserFlowRecord {
                user_id: "ou_49".into(),
                punch_time: "2024-01-01 09:00:00".into(),
                punch_type: 1,
                punch_method: 1,
                punch_place_name: None,
                punch_place_id: None,
                longitude: None,
                latitude: None,
                wifi_name: None,
                wifi_mac: None,
                device_id: None,
                device_name: None,
                remark: None,
                photo_list: None,
                out_address: None,
                out_remark: None,
            }])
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

    #[tokio::test]
    async fn unit50_mock_execute() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "code": 0, "msg": "success", "data": {}
            })))
            .mount(&server)
            .await;
        let _ = BatchCreateUserFlowRequest::new(cfg(server.uri()))
            .employee_type("employee_id".into())
            .flow_records(vec![UserFlowRecord {
                user_id: "ou_50".into(),
                punch_time: "2024-01-01 09:00:00".into(),
                punch_type: 1,
                punch_method: 1,
                punch_place_name: None,
                punch_place_id: None,
                longitude: None,
                latitude: None,
                wifi_name: None,
                wifi_mac: None,
                device_id: None,
                device_name: None,
                remark: None,
                photo_list: None,
                out_address: None,
                out_remark: None,
            }])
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

    #[tokio::test]
    async fn unit50_mock_execute() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "code": 0, "msg": "success", "data": {}
            })))
            .mount(&server)
            .await;
        let _ = BatchCreateUserFlowRequest::new(cfg(server.uri()))
            .employee_type("employee_id".into())
            .flow_records(vec![UserFlowRecord {
                user_id: "ou_50".into(),
                punch_time: "2024-01-01 09:00:00".into(),
                punch_type: 1,
                punch_method: 1,
                punch_place_name: None,
                punch_place_id: None,
                longitude: None,
                latitude: None,
                wifi_name: None,
                wifi_mac: None,
                device_id: None,
                device_name: None,
                remark: None,
                photo_list: None,
                out_address: None,
                out_remark: None,
            }])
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

    #[tokio::test]
    async fn unit50_mock_execute() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "code": 0, "msg": "success", "data": {}
            })))
            .mount(&server)
            .await;
        let _ = BatchCreateUserFlowRequest::new(cfg(server.uri()))
            .employee_type("employee_id".into())
            .flow_records(vec![UserFlowRecord {
                user_id: "ou_50".into(),
                punch_time: "2024-01-01 09:00:00".into(),
                punch_type: 1,
                punch_method: 1,
                punch_place_name: None,
                punch_place_id: None,
                longitude: None,
                latitude: None,
                wifi_name: None,
                wifi_mac: None,
                device_id: None,
                device_name: None,
                remark: None,
                photo_list: None,
                out_address: None,
                out_remark: None,
            }])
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

    #[tokio::test]
    async fn unit50_mock_execute() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "code": 0, "msg": "success", "data": {}
            })))
            .mount(&server)
            .await;
        let _ = BatchCreateUserFlowRequest::new(cfg(server.uri()))
            .employee_type("employee_id".into())
            .flow_records(vec![UserFlowRecord {
                user_id: "ou_50".into(),
                punch_time: "2024-01-01 09:00:00".into(),
                punch_type: 1,
                punch_method: 1,
                punch_place_name: None,
                punch_place_id: None,
                longitude: None,
                latitude: None,
                wifi_name: None,
                wifi_mac: None,
                device_id: None,
                device_name: None,
                remark: None,
                photo_list: None,
                out_address: None,
                out_remark: None,
            }])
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
        let blank = BatchCreateUserFlowRequest::new(cfg())
            .execute()
            .await
            .expect_err("blank type");
        assert!(!blank.to_string().is_empty());
        let empty = BatchCreateUserFlowRequest::new(cfg())
            .employee_type("employee_id".to_string())
            .execute()
            .await
            .expect_err("empty records");
        assert!(!empty.to_string().is_empty());
        let bad = BatchCreateUserFlowRequest::new(cfg())
            .employee_type("employee_id".to_string())
            .flow_records(vec![UserFlowRecord {
                user_id: "  ".to_string(),
                punch_time: "2024-01-01 09:00:00".to_string(),
                punch_type: 1,
                punch_method: 3,
                punch_place_name: None,
                punch_place_id: None,
                longitude: None,
                latitude: None,
                wifi_name: None,
                wifi_mac: None,
                device_id: None,
                device_name: None,
                remark: None,
                photo_list: None,
                out_address: None,
                out_remark: None,
            }])
            .execute()
            .await;
        let _ = bad;
    }

    #[tokio::test]
    async fn unit62_over_limit_list_is_rejected() {
        let config = Config::builder()
            .app_id("ci_app_id")
            .app_secret("ci_app_secret")
            .build();
        let records = (0..101)
            .map(|i| UserFlowRecord {
                user_id: format!("ou_{i}"),
                punch_time: "2024-01-01 09:00:00".to_string(),
                punch_type: 1,
                punch_method: 1,
                punch_place_name: None,
                punch_place_id: None,
                longitude: None,
                latitude: None,
                wifi_name: None,
                wifi_mac: None,
                device_id: None,
                device_name: None,
                remark: None,
                photo_list: None,
                out_address: None,
                out_remark: None,
            })
            .collect();
        let err = BatchCreateUserFlowRequest::new(config)
            .employee_type("employee_id".to_string())
            .flow_records(records)
            .execute()
            .await
            .expect_err("over limit");
        assert!(err.to_string().contains("打卡流水"), "{err}");
    }
}
