//! 获取自定义字段详情
//!
//! docPath: <https://open.feishu.cn/document/server-docs/docs/task-v2/custom_field/get>

use crate::common::api_endpoints::TaskApiV2;
use crate::v2::custom_field::models::GetCustomFieldResponse;
use openlark_core::{
    SDKResult,
    api::{ApiRequest, ApiResponseTrait, ResponseFormat},
    config::Config,
    validate_required,
};
use std::sync::Arc;

/// 获取自定义字段请求
#[derive(Debug, Clone)]
pub struct GetCustomFieldRequest {
    /// 配置信息
    config: Arc<Config>,
    /// 字段 GUID
    field_guid: String,
}

impl GetCustomFieldRequest {
    /// 创建新的请求构建器。
    pub fn new(config: Arc<Config>, field_guid: String) -> Self {
        Self { config, field_guid }
    }

    /// 执行请求
    pub async fn execute(self) -> SDKResult<GetCustomFieldResponse> {
        self.execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
    }

    /// 执行请求（带选项）
    pub async fn execute_with_options(
        self,
        option: openlark_core::req_option::RequestOption,
    ) -> SDKResult<GetCustomFieldResponse> {
        // 验证必填字段
        validate_required!(self.field_guid.trim(), "字段GUID不能为空");

        let api_endpoint = TaskApiV2::CustomFieldGet(self.field_guid.clone());
        let request = ApiRequest::<GetCustomFieldResponse>::get(api_endpoint.to_url());

        openlark_core::http::Transport::request_typed(
            request,
            &self.config,
            Some(option),
            "获取自定义字段",
        )
        .await
    }
}

impl ApiResponseTrait for GetCustomFieldResponse {
    fn data_format() -> ResponseFormat {
        ResponseFormat::Data
    }
}

#[cfg(test)]
#[allow(unused_imports)]
mod tests {
    use std::sync::Arc;

    use super::*;

    #[test]
    fn test_get_custom_field_request() {
        let config = openlark_core::config::Config::builder()
            .app_id("test")
            .app_secret("test")
            .build();

        let request = GetCustomFieldRequest::new(Arc::new(config), "field_456".to_string());

        assert_eq!(request.field_guid, "field_456");
    }
}

#[cfg(test)]
mod offline_thirty_first_unit {
    use super::*;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[tokio::test]
    async fn offline_custom_field_get() {
        let local = Arc::new(Config::builder().app_id("ci").app_secret("ci").build());
        assert!(
            GetCustomFieldRequest::new(local, " ".to_string())
                .execute()
                .await
                .is_err()
        );
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/open-apis/task/v2/custom_fields/f1"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0, "msg": "success", "data": { "field_guid": "f1", "name": "字段", "config": { "type": "text" }, "created_at": "1", "updated_at": "1" }
            })))
            .mount(&server).await;
        let config = Arc::new(
            Config::builder()
                .app_id("ci")
                .app_secret("ci")
                .base_url(server.uri())
                .enable_token_cache(false)
                .build(),
        );
        GetCustomFieldRequest::new(config.clone(), "f1".to_string())
            .execute()
            .await
            .expect("ok");
        GetCustomFieldRequest::new(config, "f1".to_string())
            .execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
            .expect("options");
    }
}
