//! 退回审批任务（用户级，v4）
//!
//! docPath: <https://open.feishu.cn/document/uAjLw4CM/ukTMukTMukTM/reference/approval-v4/task/rollback>

use openlark_core::{
    SDKResult,
    api::{ApiRequest, ApiResponseTrait, ResponseFormat},
    config::Config,
    validate_required, validate_required_list,
};
use serde::{Deserialize, Serialize};
use std::sync::Arc;

use crate::common::api_utils::request_serialization_error;

/// 退回审批任务请求体（用户级，v4）
#[derive(Debug, Clone, Serialize, Default)]
pub struct RollbackTaskBodyV4 {
    /// 审批实例 Code
    pub instance_code: String,
    /// 审批任务 ID
    pub task_id: String,
    /// 退回原因
    #[serde(skip_serializing_if = "Option::is_none")]
    pub comment: Option<String>,
    /// 退回目标节点 ID 列表
    pub node_ids: Vec<String>,
}

/// 退回审批任务响应（用户级，v4）
#[derive(Debug, Clone, Deserialize, Default)]
pub struct RollbackTaskResponseV4 {}

/// 退回审批任务请求（用户级，v4）
#[derive(Debug, Clone)]
pub struct RollbackTaskRequestV4 {
    config: Arc<Config>,
    body: RollbackTaskBodyV4,
    user_id_type: Option<String>,
}

impl RollbackTaskRequestV4 {
    /// 创建请求实例
    pub fn new(config: Arc<Config>) -> Self {
        Self {
            config,
            body: RollbackTaskBodyV4::default(),
            user_id_type: None,
        }
    }

    /// 设置审批实例 Code
    pub fn instance_code(mut self, instance_code: impl Into<String>) -> Self {
        self.body.instance_code = instance_code.into();
        self
    }

    /// 设置审批任务 ID
    pub fn task_id(mut self, task_id: impl Into<String>) -> Self {
        self.body.task_id = task_id.into();
        self
    }

    /// 设置退回原因
    pub fn comment(mut self, comment: impl Into<String>) -> Self {
        self.body.comment = Some(comment.into());
        self
    }

    /// 添加退回目标节点 ID
    pub fn add_node_id(mut self, node_id: impl Into<String>) -> Self {
        self.body.node_ids.push(node_id.into());
        self
    }

    /// 设置退回目标节点 ID 列表
    pub fn node_ids(mut self, node_ids: Vec<String>) -> Self {
        self.body.node_ids = node_ids;
        self
    }

    /// 设置用户 ID 类型
    pub fn user_id_type(mut self, user_id_type: impl Into<String>) -> Self {
        self.user_id_type = Some(user_id_type.into());
        self
    }

    /// 执行请求
    pub async fn execute(self) -> SDKResult<RollbackTaskResponseV4> {
        self.execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
    }

    /// 执行请求（带选项）
    pub async fn execute_with_options(
        self,
        option: openlark_core::req_option::RequestOption,
    ) -> SDKResult<RollbackTaskResponseV4> {
        validate_required!(self.body.instance_code.trim(), "审批实例 Code 不能为空");
        validate_required!(self.body.task_id.trim(), "审批任务 ID 不能为空");
        validate_required_list!(self.body.node_ids, 1000, "退回目标节点 ID 列表不能为空");

        let api_endpoint = crate::common::api_endpoints::ApprovalApiV4::TaskRollback;
        let mut request = ApiRequest::<RollbackTaskResponseV4>::post(api_endpoint.to_url());

        if let Some(user_id_type) = self.user_id_type {
            request = request.query("user_id_type", user_id_type);
        }

        let body_json = serde_json::to_value(&self.body)
            .map_err(|e| request_serialization_error("退回审批任务（用户级）", e))?;

        request = request.body(body_json);

        openlark_core::http::Transport::request_typed(
            request,
            &self.config,
            Some(option),
            "退回审批任务（用户级）",
        )
        .await
    }
}

impl ApiResponseTrait for RollbackTaskResponseV4 {
    fn data_format() -> ResponseFormat {
        ResponseFormat::Data
    }
}

#[cfg(test)]
#[allow(unused_imports)]
mod tests {
    use super::*;

    #[test]
    fn test_task_rollback_v4_url() {
        let endpoint = crate::common::api_endpoints::ApprovalApiV4::TaskRollback;
        assert_eq!(endpoint.to_url(), "/open-apis/approval/v4/tasks/rollback");
    }

    #[test]
    fn test_rollback_task_request_builder() {
        let config = Arc::new(
            Config::builder()
                .app_id("test_app")
                .app_secret("test_secret")
                .build(),
        );
        let request = RollbackTaskRequestV4::new(config)
            .instance_code("instance_code")
            .task_id("task_123")
            .add_node_id("node_1")
            .add_node_id("node_2")
            .comment("退回原因")
            .user_id_type("open_id");

        assert_eq!(request.body.instance_code, "instance_code");
        assert_eq!(request.body.task_id, "task_123");
        assert_eq!(request.body.node_ids, vec!["node_1", "node_2"]);
        assert_eq!(request.body.comment.as_deref(), Some("退回原因"));
    }
}

#[cfg(test)]
mod offline_eighteenth_unit {
    use super::*;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    fn ready(config: Arc<Config>) -> RollbackTaskRequestV4 {
        RollbackTaskRequestV4::new(config)
            .instance_code("ins")
            .task_id("task")
            .comment("退回")
            .node_ids(vec!["n1".to_string()])
            .user_id_type("open_id")
    }

    #[tokio::test]
    async fn offline_task_rollback_execute_and_validation() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/open-apis/approval/v4/tasks/rollback"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0, "msg": "success", "data": {}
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
        ready(config.clone()).execute().await.expect("rollback");
        ready(config)
            .execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
            .expect("rollback options");
        let blank = Arc::new(Config::builder().app_id("a").app_secret("b").build());
        assert!(
            RollbackTaskRequestV4::new(blank.clone())
                .execute()
                .await
                .is_err()
        );
        assert!(ready(blank).node_ids(Vec::new()).execute().await.is_err());
        assert_eq!(RollbackTaskResponseV4::data_format(), ResponseFormat::Data);
    }

    #[tokio::test]
    async fn unit87_rollback_without_user_id_type() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/open-apis/approval/v4/tasks/rollback"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0, "msg": "success", "data": {}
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
        let response = RollbackTaskRequestV4::new(config)
            .instance_code("ins")
            .task_id("task")
            .node_ids(vec!["n1".to_string()])
            .execute()
            .await
            .expect("rollback without user id type");
        let _ = response;
        assert_eq!(RollbackTaskResponseV4::data_format(), ResponseFormat::Data);
    }
}
