//! 批量删除任务协作者（v1）
//!
//! docPath: <https://open.feishu.cn/document/server-docs/docs/task-v1/taskcollaborator/batch_delete>

use openlark_core::{
    SDKResult,
    api::{ApiRequest, ApiResponseTrait, ResponseFormat},
    config::Config,
};
use serde::{Deserialize, Serialize};
use std::sync::Arc;

/// 批量删除任务协作者请求体（v1）
#[derive(Debug, Clone, Serialize, Default)]
/// 批量删除任务协作者请求体。
pub struct BatchDeleteTaskCollaboratorBodyV1 {
    /// 需要删除的协作者用户 ID 列表（值为 user_id 或 open_id，由 user_id_type 决定）
    pub id_list: Vec<String>,
}

/// 批量删除任务协作者响应（v1）
#[derive(Debug, Clone, Deserialize)]
/// 批量删除任务协作者响应。
pub struct BatchDeleteTaskCollaboratorResponseV1 {
    /// 删除的协作者用户 ID 列表
    pub collaborators: Option<Vec<String>>,
}

/// 批量删除任务协作者请求（v1）
#[derive(Debug, Clone)]
/// 批量删除任务协作者请求构建器。
pub struct BatchDeleteTaskCollaboratorRequestV1 {
    config: Arc<Config>,
    task_id: String,
    body: BatchDeleteTaskCollaboratorBodyV1,
}

impl BatchDeleteTaskCollaboratorRequestV1 {
    /// 创建新的请求构建器。
    pub fn new(config: Arc<Config>, task_id: impl Into<String>) -> Self {
        Self {
            config,
            task_id: task_id.into(),
            body: BatchDeleteTaskCollaboratorBodyV1::default(),
        }
    }

    /// 设置需要删除的协作者用户 ID 列表
    pub fn id_list(mut self, id_list: Vec<impl Into<String>>) -> Self {
        self.body.id_list = id_list.into_iter().map(|v| v.into()).collect();
        self
    }

    /// 执行请求
    pub async fn execute(self) -> SDKResult<BatchDeleteTaskCollaboratorResponseV1> {
        self.execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
    }

    /// 执行请求（带选项）
    pub async fn execute_with_options(
        self,
        option: openlark_core::req_option::RequestOption,
    ) -> SDKResult<BatchDeleteTaskCollaboratorResponseV1> {
        if self.body.id_list.is_empty() {
            return Err(openlark_core::error::validation_error(
                "协作者用户 ID 列表不能为空",
                "",
            ));
        }

        let api_endpoint = crate::common::api_endpoints::TaskApiV1::TaskCollaboratorBatchDelete(
            self.task_id.clone(),
        );
        let mut request =
            ApiRequest::<BatchDeleteTaskCollaboratorResponseV1>::post(api_endpoint.to_url());

        let body_json = serde_json::to_value(&self.body).map_err(|e| {
            openlark_core::error::validation_error("序列化请求体失败", e.to_string().as_str())
        })?;

        request = request.body(body_json);

        openlark_core::http::Transport::request_typed(
            request,
            &self.config,
            Some(option),
            "响应数据为空",
        )
        .await
    }
}

impl ApiResponseTrait for BatchDeleteTaskCollaboratorResponseV1 {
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
    fn test_batch_delete_task_collaborator_v1_builder() {
        let config = Arc::new(Config::builder().app_id("test").app_secret("test").build());

        let request = BatchDeleteTaskCollaboratorRequestV1::new(config.clone(), "task_123")
            .id_list(vec!["user_1", "user_2"]);

        assert_eq!(request.body.id_list.len(), 2);
        assert_eq!(request.task_id, "task_123");
    }

    #[test]
    fn test_task_collaborator_batch_delete_v1_url() {
        let endpoint = crate::common::api_endpoints::TaskApiV1::TaskCollaboratorBatchDelete(
            "task_123".to_string(),
        );
        assert_eq!(
            endpoint.to_url(),
            "/open-apis/task/v1/tasks/task_123/batch_delete_collaborator"
        );
    }
}

#[cfg(test)]
mod offline_eighteenth_unit {
    use super::*;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[tokio::test]
    async fn offline_collaborator_batch_delete_execute_and_validation() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path(
                "/open-apis/task/v1/tasks/task_123/batch_delete_collaborator",
            ))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0, "msg": "success",
                "data": { "collaborators": ["ou_1"] }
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
        BatchDeleteTaskCollaboratorRequestV1::new(config.clone(), "task_123")
            .id_list(vec!["ou_1"])
            .execute()
            .await
            .expect("batch delete");
        BatchDeleteTaskCollaboratorRequestV1::new(config, "task_123")
            .id_list(vec!["ou_1"])
            .execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
            .expect("batch delete options");
        assert!(
            BatchDeleteTaskCollaboratorRequestV1::new(
                Arc::new(Config::builder().app_id("a").app_secret("b").build()),
                "task_123",
            )
            .execute()
            .await
            .is_err()
        );
        assert_eq!(
            BatchDeleteTaskCollaboratorResponseV1::data_format(),
            ResponseFormat::Data
        );
    }
}
