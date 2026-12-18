//! 移除任务提醒
//!
//! docPath: <https://open.feishu.cn/document/server-docs/docs/task-v2/task-remove_reminders/create>

use crate::common::{api_endpoints::TaskApiV2, api_utils::*};
use openlark_core::{
    SDKResult,
    api::{ApiRequest, ApiResponseTrait, ResponseFormat},
    config::Config,
    validate_required,
};
use serde::{Deserialize, Serialize};
use std::sync::Arc;

/// 移除任务提醒请求体
#[derive(Debug, Clone, Serialize, Default)]
pub struct RemoveRemindersBody {
    /// 要移除的提醒 ID 列表
    pub reminder_ids: Vec<String>,
}

/// 移除任务提醒响应
#[derive(Debug, Clone, Deserialize)]
pub struct RemoveRemindersResponse {
    /// 任务 GUID
    pub task_guid: String,
    /// 移除的提醒 GUID 列表
    #[serde(default)]
    pub removed_reminders: Vec<String>,
}

/// 移除任务提醒请求
#[derive(Debug, Clone)]
pub struct RemoveRemindersRequest {
    /// 配置信息
    config: Arc<Config>,
    /// 任务 GUID
    task_guid: String,
    /// 请求体
    body: RemoveRemindersBody,
}

impl RemoveRemindersRequest {
    /// 创建新的请求构建器。
    pub fn new(config: Arc<Config>, task_guid: impl Into<String>) -> Self {
        Self {
            config,
            task_guid: task_guid.into(),
            body: RemoveRemindersBody::default(),
        }
    }

    /// 设置要移除的提醒 ID 列表
    pub fn reminder_ids(mut self, reminder_ids: Vec<String>) -> Self {
        self.body.reminder_ids = reminder_ids;
        self
    }

    /// 移除单个提醒
    pub fn remove_reminder(mut self, reminder_id: impl Into<String>) -> Self {
        self.body.reminder_ids.push(reminder_id.into());
        self
    }

    /// 执行请求
    pub async fn execute(self) -> SDKResult<RemoveRemindersResponse> {
        self.execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
    }

    /// 执行请求（带选项）
    pub async fn execute_with_options(
        self,
        option: openlark_core::req_option::RequestOption,
    ) -> SDKResult<RemoveRemindersResponse> {
        // 验证必填字段
        validate_required!(self.task_guid.trim(), "任务GUID不能为空");
        validate_required!(self.body.reminder_ids, "提醒ID列表不能为空");

        let api_endpoint = TaskApiV2::TaskRemoveReminders(self.task_guid.clone());
        let mut request = ApiRequest::<RemoveRemindersResponse>::post(api_endpoint.to_url());

        let request_body = &self.body;
        request = request.body(serialize_params(request_body, "移除任务提醒")?);

        openlark_core::http::Transport::request_typed(
            request,
            &self.config,
            Some(option),
            "移除任务提醒",
        )
        .await
    }
}

impl ApiResponseTrait for RemoveRemindersResponse {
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
    fn test_remove_reminders_builder() {
        let config = Arc::new(
            openlark_core::config::Config::builder()
                .app_id("test")
                .app_secret("test")
                .build(),
        );

        let request = RemoveRemindersRequest::new(config, "task_123")
            .reminder_ids(vec!["7202449098622894100".to_string()]);

        assert_eq!(request.task_guid, "task_123");
        assert_eq!(request.body.reminder_ids, vec!["7202449098622894100"]);
    }

    #[test]
    fn test_remove_reminder_single() {
        let config = Arc::new(
            openlark_core::config::Config::builder()
                .app_id("test")
                .app_secret("test")
                .build(),
        );

        let request = RemoveRemindersRequest::new(config, "task_123")
            .remove_reminder("7202449098622894100")
            .remove_reminder("7202449098622894101");

        assert_eq!(
            request.body.reminder_ids,
            vec!["7202449098622894100", "7202449098622894101"]
        );
    }

    #[test]
    fn test_task_remove_reminders_api_v2_url() {
        let endpoint = TaskApiV2::TaskRemoveReminders("task_123".to_string());
        assert_eq!(
            endpoint.to_url(),
            "/open-apis/task/v2/tasks/task_123/remove_reminders"
        );
    }
}

#[cfg(test)]
mod offline_twenty_eighth_unit {
    use super::*;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[tokio::test]
    async fn offline_task_remove_reminders() {
        let config = Arc::new(Config::builder().app_id("ci").app_secret("ci").build());
        assert!(
            RemoveRemindersRequest::new(config.clone(), " ")
                .execute()
                .await
                .is_err()
        );
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/open-apis/task/v2/tasks/t1/remove_reminders"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0, "msg": "success", "data": { "task_guid": "t1", "removed_reminders": [] }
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
        RemoveRemindersRequest::new(config.clone(), "t1")
            .reminder_ids(vec!["r1".into()])
            .execute()
            .await
            .expect("execute");
        RemoveRemindersRequest::new(config.clone(), "t1")
            .reminder_ids(vec!["r1".into()])
            .execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
            .expect("options");
    }
}
