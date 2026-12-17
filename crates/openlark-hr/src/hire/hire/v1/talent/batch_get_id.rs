//! 批量获取候选人ID
//!
//! docPath: <https://open.feishu.cn/document/server-docs/hire-v1/talent/batch_get_id>

use openlark_core::{
    SDKResult,
    api::{ApiRequest, ApiResponseTrait, ResponseFormat},
    config::Config,
    http::Transport,
    validate_required_list,
};

use super::models::{BatchGetIdRequestBody, BatchGetIdResponse};

/// 批量获取候选人ID请求
#[derive(Debug, Clone)]
pub struct BatchGetIdRequest {
    /// 配置信息
    config: Config,
    /// 候选人 ID 列表（必填，最多100个）
    talent_ids: Vec<String>,
}

impl BatchGetIdRequest {
    /// 创建请求
    pub fn new(config: Config) -> Self {
        Self {
            config,
            talent_ids: Vec::new(),
        }
    }

    /// 设置候选人 ID 列表（必填，最多100个）
    pub fn talent_ids(mut self, talent_ids: Vec<String>) -> Self {
        self.talent_ids = talent_ids;
        self
    }

    /// 添加单个候选人 ID
    pub fn add_talent_id(mut self, talent_id: String) -> Self {
        self.talent_ids.push(talent_id);
        self
    }

    /// 执行请求
    pub async fn execute(self) -> SDKResult<BatchGetIdResponse> {
        self.execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
    }

    /// 执行请求（带自定义选项）
    pub async fn execute_with_options(
        self,
        option: openlark_core::req_option::RequestOption,
    ) -> SDKResult<BatchGetIdResponse> {
        use crate::common::api_endpoints::HireApiV1;

        // 1. 验证必填字段
        validate_required_list!(
            self.talent_ids,
            100,
            "候选人 ID 列表不能为空且不能超过 100 个"
        );

        // 2. 构建端点
        let api_endpoint = HireApiV1::TalentBatchGetId;
        let request = ApiRequest::<BatchGetIdResponse>::post(api_endpoint.to_url());

        // 3. 序列化请求体
        let request_body = BatchGetIdRequestBody {
            talent_ids: self.talent_ids,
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
            "批量获取候选人ID响应数据为空",
        )
        .await
    }
}

impl ApiResponseTrait for BatchGetIdResponse {
    fn data_format() -> ResponseFormat {
        ResponseFormat::Data
    }
}

#[cfg(test)]
#[allow(unused_imports)]
mod tests {
    use super::*;
    use openlark_core::testing::prelude::TestConfigBuilder;

    #[test]
    fn test_batch_get_id_request_builder_new() {
        let request = BatchGetIdRequest::new(TestConfigBuilder::new().build())
            .talent_ids(vec!["test".to_string()]);
        let _ = request;
    }
}

#[cfg(test)]
mod offline_forty_third_unit {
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

    #[tokio::test]
    async fn offline_talent_batch_get_id() {
        assert!(
            BatchGetIdRequest::new(offline_plain_config())
                .execute()
                .await
                .is_err()
        );

        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/open-apis/hire/v1/talents/batch_get_id"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0, "msg": "success", "data": { "talent_id_list": [] }
            })))
            .mount(&server)
            .await;

        BatchGetIdRequest::new(offline_mock_config(server.uri()))
            .add_talent_id("tal_43".into())
            .execute()
            .await
            .expect("get");
        BatchGetIdRequest::new(offline_mock_config(server.uri()))
            .talent_ids(vec!["tal_43".into()])
            .execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
            .expect("options");
    }
}

#[cfg(test)]
mod offline_forty_eighth_unit {
    use super::*;

    #[tokio::test]
    async fn talent_batch_get_rejects_empty_ids() {
        let err = BatchGetIdRequest::new(Config::default())
            .execute()
            .await
            .expect_err("empty");
        assert!(err.to_string().contains("候选人"));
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
        let _ = BatchGetIdRequest::new(cfg(server.uri()))
            .talent_ids(vec!["tal49".into()])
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
        let _ = BatchGetIdRequest::new(cfg(server.uri()))
            .talent_ids(vec!["tal49".into()])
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
        let _ = BatchGetIdRequest::new(cfg(server.uri()))
            .talent_ids(vec!["tal49".into()])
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
        let _ = BatchGetIdRequest::new(cfg(server.uri()))
            .talent_ids(vec!["tal49".into()])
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
        let _ = BatchGetIdRequest::new(cfg(server.uri()))
            .talent_ids(vec!["tal49".into()])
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
        let empty = BatchGetIdRequest::new(cfg())
            .execute()
            .await
            .expect_err("empty ids");
        assert!(empty.to_string().contains("候选人") || empty.to_string().contains("不能为空"));
        let over = BatchGetIdRequest::new(cfg())
            .talent_ids((0..101).map(|i| format!("t{i}")).collect())
            .execute()
            .await
            .expect_err("over ids");
        assert!(over.to_string().contains("100") || over.to_string().contains("候选人"));
    }
}
