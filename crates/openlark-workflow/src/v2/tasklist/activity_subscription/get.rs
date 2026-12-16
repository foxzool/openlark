//! 获取动态订阅
//!
//! docPath: <https://open.feishu.cn/document/server-docs/docs/task-v2/tasklist-activity_subscription/get>

use crate::common::api_endpoints::TaskApiV2;
use crate::v2::tasklist::activity_subscription::models::GetActivitySubscriptionResponse;
use openlark_core::{
    SDKResult,
    api::{ApiRequest, ApiResponseTrait, ResponseFormat},
    config::Config,
    validate_required,
};
use std::sync::Arc;

/// 获取动态订阅请求
#[derive(Debug, Clone)]
pub struct GetActivitySubscriptionRequest {
    /// 配置信息
    config: Arc<Config>,
    /// 任务清单 GUID
    tasklist_guid: String,
    /// 订阅 GUID
    subscription_guid: String,
}

impl GetActivitySubscriptionRequest {
    /// 创建新的请求构建器。
    pub fn new(
        config: Arc<Config>,
        tasklist_guid: impl Into<String>,
        subscription_guid: impl Into<String>,
    ) -> Self {
        Self {
            config,
            tasklist_guid: tasklist_guid.into(),
            subscription_guid: subscription_guid.into(),
        }
    }

    /// 执行请求
    pub async fn execute(self) -> SDKResult<GetActivitySubscriptionResponse> {
        self.execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
    }

    /// 执行请求（带选项）
    pub async fn execute_with_options(
        self,
        option: openlark_core::req_option::RequestOption,
    ) -> SDKResult<GetActivitySubscriptionResponse> {
        // 验证必填字段
        validate_required!(self.tasklist_guid.trim(), "任务清单GUID不能为空");
        validate_required!(self.subscription_guid.trim(), "订阅GUID不能为空");

        let api_endpoint = TaskApiV2::ActivitySubscriptionGet(
            self.tasklist_guid.clone(),
            self.subscription_guid.clone(),
        );
        let request = ApiRequest::<GetActivitySubscriptionResponse>::get(api_endpoint.to_url());

        openlark_core::http::Transport::request_typed(
            request,
            &self.config,
            Some(option),
            "获取动态订阅",
        )
        .await
    }
}

impl ApiResponseTrait for GetActivitySubscriptionResponse {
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
    fn test_get_activity_subscription_request() {
        let config = openlark_core::config::Config::builder()
            .app_id("test")
            .app_secret("test")
            .build();

        let request = GetActivitySubscriptionRequest::new(
            Arc::new(config),
            "tasklist_123",
            "subscription_456",
        );

        assert_eq!(request.tasklist_guid, "tasklist_123");
        assert_eq!(request.subscription_guid, "subscription_456");
    }

    #[test]
    fn test_activity_subscription_get_api_v2_url() {
        let endpoint = TaskApiV2::ActivitySubscriptionGet(
            "tasklist_123".to_string(),
            "subscription_456".to_string(),
        );
        assert_eq!(
            endpoint.to_url(),
            "/open-apis/task/v2/tasklists/tasklist_123/activity_subscriptions/subscription_456"
        );
    }
}

#[cfg(test)]
mod offline_twenty_seventh_unit {
    use super::*;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[tokio::test]
    async fn offline_activity_subscription_get() {
        let config = Arc::new(Config::builder().app_id("ci").app_secret("ci").build());
        assert!(
            GetActivitySubscriptionRequest::new(config.clone(), " ", "s1")
                .execute()
                .await
                .is_err()
        );
        assert!(
            GetActivitySubscriptionRequest::new(config, "tl1", " ")
                .execute()
                .await
                .is_err()
        );
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path(
                "/open-apis/task/v2/tasklists/tl1/activity_subscriptions/s1",
            ))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0, "msg": "success",
                "data": { "activity_subscription": { "guid": "s1" } }
            })))
            .mount(&server)
            .await;
        let config = Arc::new(
            Config::builder()
                .app_id("ci")
                .app_secret("ci")
                .base_url(server.uri())
                .enable_token_cache(false)
                .build(),
        );
        GetActivitySubscriptionRequest::new(config.clone(), "tl1", "s1")
            .execute()
            .await
            .expect("get");
        GetActivitySubscriptionRequest::new(config, "tl1", "s1")
            .execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
            .expect("options");
    }
}
