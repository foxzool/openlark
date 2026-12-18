//! 创建动态订阅
//!
//! docPath: <https://open.feishu.cn/document/server-docs/docs/task-v2/tasklist-activity_subscription/create>

use crate::common::{api_endpoints::TaskApiV2, api_utils::*};
use crate::v2::tasklist::activity_subscription::models::{
    CreateActivitySubscriptionBody, CreateActivitySubscriptionResponse,
};
use crate::v2::tasklist::models::TasklistMemberDetail;
use openlark_core::{
    SDKResult,
    api::{ApiRequest, ApiResponseTrait, ResponseFormat},
    config::Config,
    validate_allow_empty_list, validate_required, validate_required_list,
};
use std::sync::Arc;

/// 创建动态订阅请求
#[derive(Debug, Clone)]
pub struct CreateActivitySubscriptionRequest {
    /// 配置信息
    config: Arc<Config>,
    /// 任务清单 GUID
    tasklist_guid: String,
    /// 请求体
    body: CreateActivitySubscriptionBody,
}

impl CreateActivitySubscriptionRequest {
    /// 创建新的请求构建器。
    pub fn new(config: Arc<Config>, tasklist_guid: impl Into<String>) -> Self {
        Self {
            config,
            tasklist_guid: tasklist_guid.into(),
            body: Default::default(),
        }
    }

    /// 设置订阅名称（必填，最大 50 个字符）
    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.body.name = name.into();
        self
    }

    /// 设置订阅者列表（必填，最大 50 个；member 目前仅支持 chat 类型）
    pub fn subscribers(mut self, subscribers: Vec<TasklistMemberDetail>) -> Self {
        self.body.subscribers = subscribers;
        self
    }

    /// 设置订阅的清单动态 event key 列表（必填，可为空数组；元素不可重复）
    pub fn include_keys(mut self, include_keys: Vec<i32>) -> Self {
        self.body.include_keys = include_keys;
        self
    }

    /// 设置该订阅是否停用
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.body.disabled = Some(disabled);
        self
    }

    /// 执行请求
    pub async fn execute(self) -> SDKResult<CreateActivitySubscriptionResponse> {
        self.execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
    }

    /// 执行请求（带选项）
    pub async fn execute_with_options(
        self,
        option: openlark_core::req_option::RequestOption,
    ) -> SDKResult<CreateActivitySubscriptionResponse> {
        // 验证必填字段
        validate_required!(self.tasklist_guid.trim(), "任务清单GUID不能为空");
        validate_required!(self.body.name.trim(), "订阅名称不能为空");
        validate_required_list!(
            self.body.subscribers,
            50,
            "subscribers 不能为空且不能超过 50 个"
        );
        validate_allow_empty_list!(self.body.include_keys);

        let api_endpoint = TaskApiV2::ActivitySubscriptionCreate(self.tasklist_guid.clone());
        let mut request =
            ApiRequest::<CreateActivitySubscriptionResponse>::post(api_endpoint.to_url());

        let request_body = &self.body;
        request = request.body(serialize_params(request_body, "创建动态订阅")?);

        openlark_core::http::Transport::request_typed(
            request,
            &self.config,
            Some(option),
            "创建动态订阅",
        )
        .await
    }
}

impl ApiResponseTrait for CreateActivitySubscriptionResponse {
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
    fn test_create_activity_subscription_builder() {
        let config = Arc::new(
            openlark_core::config::Config::builder()
                .app_id("test")
                .app_secret("test")
                .build(),
        );

        let request = CreateActivitySubscriptionRequest::new(config, "tasklist_123")
            .name("我的订阅")
            .subscribers(vec![TasklistMemberDetail {
                id: Some("oc_2cefb2f014f8d0c6c2d2eb7bafb0e54f".to_string()),
                r#type: Some("chat".to_string()),
                ..Default::default()
            }])
            .include_keys(vec![100, 103]);

        assert_eq!(request.tasklist_guid, "tasklist_123");
        assert_eq!(request.body.name, "我的订阅");
        assert_eq!(request.body.subscribers.len(), 1);
        assert_eq!(request.body.include_keys, vec![100, 103]);

        // 必填字段以官方形状序列化：name / subscribers / include_keys 位于顶层
        let json = serde_json::to_value(&request.body).unwrap();
        assert_eq!(json["name"], "我的订阅");
        assert_eq!(json["include_keys"], serde_json::json!([100, 103]));
        assert_eq!(
            json["subscribers"][0]["id"],
            "oc_2cefb2f014f8d0c6c2d2eb7bafb0e54f"
        );
    }

    #[test]
    fn test_activity_subscription_create_api_v2_url() {
        let endpoint = TaskApiV2::ActivitySubscriptionCreate("tasklist_123".to_string());
        assert_eq!(
            endpoint.to_url(),
            "/open-apis/task/v2/tasklists/tasklist_123/activity_subscriptions"
        );
    }
}

#[cfg(test)]
mod offline_nineteenth_unit {
    use super::*;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    fn config_only() -> Arc<Config> {
        Arc::new(
            Config::builder()
                .app_id("ci_app_id")
                .app_secret("ci_app_secret")
                .build(),
        )
    }

    fn subscriber() -> TasklistMemberDetail {
        TasklistMemberDetail {
            id: Some("oc_1".to_string()),
            r#type: Some("chat".to_string()),
            ..Default::default()
        }
    }

    #[tokio::test]
    async fn offline_activity_subscription_create_execute_and_validation() {
        assert!(
            CreateActivitySubscriptionRequest::new(config_only(), "  ")
                .name("n")
                .subscribers(vec![subscriber()])
                .execute()
                .await
                .is_err()
        );
        assert!(
            CreateActivitySubscriptionRequest::new(config_only(), "tl_1")
                .name("  ")
                .subscribers(vec![subscriber()])
                .execute()
                .await
                .is_err()
        );
        assert!(
            CreateActivitySubscriptionRequest::new(config_only(), "tl_1")
                .name("n")
                .execute()
                .await
                .is_err()
        );

        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path(
                "/open-apis/task/v2/tasklists/tl_1/activity_subscriptions",
            ))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0, "msg": "success",
                "data": { "activity_subscription": { "guid": "sub_1", "name": "n" } }
            })))
            .mount(&server)
            .await;
        let config = Arc::new(
            Config::builder()
                .app_id("ci_app_id")
                .app_secret("ci_app_secret")
                .base_url(server.uri())
                .enable_token_cache(false)
                .build(),
        );
        CreateActivitySubscriptionRequest::new(config.clone(), "tl_1")
            .name("n")
            .subscribers(vec![subscriber()])
            .include_keys(vec![1])
            .disabled(false)
            .execute()
            .await
            .expect("create");
        CreateActivitySubscriptionRequest::new(config, "tl_1")
            .name("n")
            .subscribers(vec![subscriber()])
            .execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
            .expect("create options");
        assert_eq!(
            CreateActivitySubscriptionResponse::data_format(),
            ResponseFormat::Data
        );
    }

    #[tokio::test]
    async fn unit63_over_limit_list_is_rejected() {
        let config = std::sync::Arc::new(
            Config::builder()
                .app_id("ci_app_id")
                .app_secret("ci_app_secret")
                .build(),
        );
        let subscribers = (0..51)
            .map(|i| TasklistMemberDetail {
                id: Some(format!("oc_{i}")),
                r#type: Some("chat".to_string()),
                ..Default::default()
            })
            .collect();
        let err = CreateActivitySubscriptionRequest::new(config, "tl_1")
            .name("n")
            .subscribers(subscribers)
            .include_keys(vec![1])
            .execute()
            .await
            .expect_err("over limit");
        assert!(err.to_string().contains("subscribers"), "{err}");
    }
}
