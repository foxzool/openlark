//! 删除任务提醒（v1）
//!
//! docPath: <https://open.feishu.cn/document/server-docs/docs/task-v1/taskreminder/delete>

use openlark_core::{
    SDKResult,
    api::{ApiRequest, ApiResponseTrait, ResponseFormat},
    config::Config,
};
use serde::Deserialize;
use std::sync::Arc;

/// 删除任务提醒响应（v1）
#[derive(Debug, Clone, Deserialize)]
/// 删除任务提醒响应。
pub struct DeleteTaskReminderResponseV1 {
    /// 是否成功删除
    pub success: bool,
}

/// 删除任务提醒请求（v1）
#[derive(Debug, Clone)]
/// 删除任务提醒请求构建器。
pub struct DeleteTaskReminderRequestV1 {
    config: Arc<Config>,
    task_id: String,
    reminder_id: String,
}

impl DeleteTaskReminderRequestV1 {
    /// 创建新的请求构建器。
    pub fn new(
        config: Arc<Config>,
        task_id: impl Into<String>,
        reminder_id: impl Into<String>,
    ) -> Self {
        Self {
            config,
            task_id: task_id.into(),
            reminder_id: reminder_id.into(),
        }
    }

    /// 执行请求
    pub async fn execute(self) -> SDKResult<DeleteTaskReminderResponseV1> {
        self.execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
    }

    /// 执行请求（带选项）
    pub async fn execute_with_options(
        self,
        option: openlark_core::req_option::RequestOption,
    ) -> SDKResult<DeleteTaskReminderResponseV1> {
        let api_endpoint = crate::common::api_endpoints::TaskApiV1::TaskReminderDelete(
            self.task_id.clone(),
            self.reminder_id.clone(),
        );
        let request = ApiRequest::<DeleteTaskReminderResponseV1>::delete(api_endpoint.to_url());

        openlark_core::http::Transport::request_typed(
            request,
            &self.config,
            Some(option),
            "响应数据为空",
        )
        .await
    }
}

impl ApiResponseTrait for DeleteTaskReminderResponseV1 {
    fn data_format() -> ResponseFormat {
        ResponseFormat::Data
    }
}

#[cfg(test)]
#[allow(unused_imports)]
mod tests {

    #[test]
    fn test_delete_task_reminder_v1_url() {
        let endpoint = crate::common::api_endpoints::TaskApiV1::TaskReminderDelete(
            "task_123".to_string(),
            "reminder_456".to_string(),
        );
        assert_eq!(
            endpoint.to_url(),
            "/open-apis/task/v1/tasks/task_123/reminders/reminder_456"
        );
    }
}

#[cfg(test)]
mod offline_twenty_ninth_unit {
    use super::*;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[tokio::test]
    async fn offline_reminder_delete() {
        let server = MockServer::start().await;
        Mock::given(method("DELETE"))
            .and(path("/open-apis/task/v1/tasks/t1/reminders/r1"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0, "msg": "success", "data": { "success": true }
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
        DeleteTaskReminderRequestV1::new(config.clone(), "t1", "r1")
            .execute()
            .await
            .expect("delete");
        DeleteTaskReminderRequestV1::new(config, "t1", "r1")
            .execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
            .expect("options");
    }
}
