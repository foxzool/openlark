//! 获取任务协作者列表（v1）
//!
//! docPath: <https://open.feishu.cn/document/server-docs/docs/task-v1/taskcollaborator/list>

use openlark_core::{
    SDKResult,
    api::{ApiRequest, ApiResponseTrait, ResponseFormat},
    config::Config,
};
use serde::Deserialize;
use std::sync::Arc;

/// 任务协作者列表项（v1）
#[derive(Debug, Clone, Deserialize)]
/// 任务协作者列表项。
pub struct TaskCollaboratorItemV1 {
    /// 协作者用户 ID
    pub collaborator_id: String,
    /// 协作者名称
    pub name: Option<String>,
}

/// 获取任务协作者列表响应（v1）
#[derive(Debug, Clone, Deserialize)]
/// 任务协作者列表响应。
pub struct ListTaskCollaboratorResponseV1 {
    /// 协作者列表
    pub items: Vec<TaskCollaboratorItemV1>,
    /// 是否有更多数据
    pub has_more: Option<bool>,
    /// 翻页标记
    pub page_token: Option<String>,
}

/// 获取任务协作者列表请求（v1）
#[derive(Debug, Clone)]
/// 获取任务协作者列表请求构建器。
pub struct ListTaskCollaboratorRequestV1 {
    config: Arc<Config>,
    task_id: String,
    /// 每页数量
    page_size: Option<i32>,
    /// 翻页标记
    page_token: Option<String>,
}

impl ListTaskCollaboratorRequestV1 {
    /// 创建新的请求构建器。
    pub fn new(config: Arc<Config>, task_id: impl Into<String>) -> Self {
        Self {
            config,
            task_id: task_id.into(),
            page_size: None,
            page_token: None,
        }
    }

    /// 设置每页数量
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.page_size = Some(page_size);
        self
    }

    /// 设置翻页标记
    pub fn page_token(mut self, page_token: impl Into<String>) -> Self {
        self.page_token = Some(page_token.into());
        self
    }

    /// 执行请求
    pub async fn execute(self) -> SDKResult<ListTaskCollaboratorResponseV1> {
        self.execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
    }

    /// 执行请求（带选项）
    pub async fn execute_with_options(
        self,
        option: openlark_core::req_option::RequestOption,
    ) -> SDKResult<ListTaskCollaboratorResponseV1> {
        let api_endpoint =
            crate::common::api_endpoints::TaskApiV1::TaskCollaboratorList(self.task_id.clone());
        let mut request = ApiRequest::<ListTaskCollaboratorResponseV1>::get(api_endpoint.to_url());

        if let Some(page_size) = self.page_size {
            request = request.query("page_size", page_size.to_string());
        }
        if let Some(page_token) = self.page_token {
            request = request.query("page_token", page_token);
        }

        openlark_core::http::Transport::request_typed(
            request,
            &self.config,
            Some(option),
            "响应数据为空",
        )
        .await
    }
}

impl ApiResponseTrait for ListTaskCollaboratorResponseV1 {
    fn data_format() -> ResponseFormat {
        ResponseFormat::Data
    }
}

#[cfg(test)]
#[allow(unused_imports)]
mod tests {

    #[test]
    fn test_list_task_collaborator_v1_url() {
        let endpoint =
            crate::common::api_endpoints::TaskApiV1::TaskCollaboratorList("task_123".to_string());
        assert_eq!(
            endpoint.to_url(),
            "/open-apis/task/v1/tasks/task_123/collaborators"
        );
    }
}

#[cfg(test)]
mod offline_nineteenth_unit {
    use super::*;
    use wiremock::matchers::{method, path_regex};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[tokio::test]
    async fn offline_task_collaborator_list_execute_and_filters() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path_regex(
                r"^/open-apis/task/v1/tasks/task_123/collaborators",
            ))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0, "msg": "success",
                "data": { "items": [], "has_more": false }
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
        ListTaskCollaboratorRequestV1::new(config.clone(), "task_123")
            .page_size(10)
            .page_token("tok")
            .execute()
            .await
            .expect("list");
        ListTaskCollaboratorRequestV1::new(config, "task_123")
            .execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
            .expect("list options");
        assert_eq!(
            ListTaskCollaboratorResponseV1::data_format(),
            ResponseFormat::Data
        );
    }
}
