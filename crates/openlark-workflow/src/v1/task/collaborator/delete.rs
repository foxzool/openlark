//! 删除任务协作者（v1）
//!
//! docPath: <https://open.feishu.cn/document/server-docs/docs/task-v1/taskcollaborator/delete>

use openlark_core::{
    SDKResult,
    api::{ApiRequest, ApiResponseTrait, ResponseFormat},
    config::Config,
};
use serde::Deserialize;
use std::sync::Arc;

/// 删除任务协作者响应（v1）
#[derive(Debug, Clone, Deserialize)]
/// 删除任务协作者响应。
pub struct DeleteTaskCollaboratorResponseV1 {
    /// 是否成功删除
    pub success: bool,
}

/// 删除任务协作者请求（v1）
#[derive(Debug, Clone)]
/// 删除任务协作者请求构建器。
pub struct DeleteTaskCollaboratorRequestV1 {
    config: Arc<Config>,
    task_id: String,
    collaborator_id: String,
}

impl DeleteTaskCollaboratorRequestV1 {
    /// 创建新的请求构建器。
    pub fn new(
        config: Arc<Config>,
        task_id: impl Into<String>,
        collaborator_id: impl Into<String>,
    ) -> Self {
        Self {
            config,
            task_id: task_id.into(),
            collaborator_id: collaborator_id.into(),
        }
    }

    /// 执行请求
    pub async fn execute(self) -> SDKResult<DeleteTaskCollaboratorResponseV1> {
        self.execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
    }

    /// 执行请求（带选项）
    pub async fn execute_with_options(
        self,
        option: openlark_core::req_option::RequestOption,
    ) -> SDKResult<DeleteTaskCollaboratorResponseV1> {
        let api_endpoint = crate::common::api_endpoints::TaskApiV1::TaskCollaboratorDelete(
            self.task_id.clone(),
            self.collaborator_id.clone(),
        );
        let request = ApiRequest::<DeleteTaskCollaboratorResponseV1>::delete(api_endpoint.to_url());

        openlark_core::http::Transport::request_typed(
            request,
            &self.config,
            Some(option),
            "响应数据为空",
        )
        .await
    }
}

impl ApiResponseTrait for DeleteTaskCollaboratorResponseV1 {
    fn data_format() -> ResponseFormat {
        ResponseFormat::Data
    }
}

#[cfg(test)]
#[allow(unused_imports)]
mod tests {

    #[test]
    fn test_delete_task_collaborator_v1_url() {
        let endpoint = crate::common::api_endpoints::TaskApiV1::TaskCollaboratorDelete(
            "task_123".to_string(),
            "user_456".to_string(),
        );
        assert_eq!(
            endpoint.to_url(),
            "/open-apis/task/v1/tasks/task_123/collaborators/user_456"
        );
    }
}

#[cfg(test)]
mod offline_twenty_ninth_unit {
    use super::*;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[tokio::test]
    async fn offline_collaborator_delete() {
        let server = MockServer::start().await;
        Mock::given(method("DELETE"))
            .and(path("/open-apis/task/v1/tasks/t1/collaborators/c1"))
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
        DeleteTaskCollaboratorRequestV1::new(config.clone(), "t1", "c1")
            .execute()
            .await
            .expect("delete");
        DeleteTaskCollaboratorRequestV1::new(config, "t1", "c1")
            .execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
            .expect("options");
    }
}
