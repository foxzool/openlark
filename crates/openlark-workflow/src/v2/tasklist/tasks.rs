//! 获取清单任务列表
//!
//! docPath: <https://open.feishu.cn/document/server-docs/docs/task-v2/tasklist-tasks/list>

use crate::common::api_endpoints::TaskApiV2;
use crate::v2::task::models::TaskItem;
use openlark_core::{
    SDKResult,
    api::{ApiRequest, ApiResponseTrait, ResponseFormat},
    config::Config,
    validate_required,
};
use serde::{Deserialize, Serialize};
use std::sync::Arc;

/// 获取清单任务列表响应
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ListTasklistTasksResponse {
    /// 是否还有更多项
    #[serde(default)]
    pub has_more: bool,

    /// 分页标记
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page_token: Option<String>,

    /// 总数
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total: Option<i32>,

    /// 任务列表
    #[serde(default)]
    pub items: Vec<TaskItem>,
}

/// 获取清单任务列表请求
#[derive(Debug, Clone)]
pub struct GetTasklistTasksRequest {
    /// 配置信息
    config: Arc<Config>,
    /// 任务清单 GUID
    tasklist_guid: String,
    /// 分页大小
    page_size: Option<i32>,
    /// 分页标记
    page_token: Option<String>,
    /// 筛选条件（公式字符串）
    filter: Option<String>,
    /// 排序条件（JSON 数组）
    sort: Option<serde_json::Value>,
}

impl GetTasklistTasksRequest {
    /// 创建新的请求构建器。
    pub fn new(config: Arc<Config>, tasklist_guid: impl Into<String>) -> Self {
        Self {
            config,
            tasklist_guid: tasklist_guid.into(),
            page_size: None,
            page_token: None,
            filter: None,
            sort: None,
        }
    }

    /// 设置分页大小
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.page_size = Some(page_size);
        self
    }

    /// 设置分页标记
    pub fn page_token(mut self, page_token: impl Into<String>) -> Self {
        self.page_token = Some(page_token.into());
        self
    }

    /// 设置筛选条件（公式字符串）
    pub fn filter(mut self, filter: impl Into<String>) -> Self {
        self.filter = Some(filter.into());
        self
    }

    /// 设置排序条件（JSON 数组）
    pub fn sort(mut self, sort: serde_json::Value) -> Self {
        self.sort = Some(sort);
        self
    }

    /// 执行请求
    pub async fn execute(self) -> SDKResult<ListTasklistTasksResponse> {
        self.execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
    }

    /// 执行请求（带选项）
    pub async fn execute_with_options(
        self,
        option: openlark_core::req_option::RequestOption,
    ) -> SDKResult<ListTasklistTasksResponse> {
        // 验证必填字段
        validate_required!(self.tasklist_guid.trim(), "任务清单GUID不能为空");

        let api_endpoint = TaskApiV2::TasklistGetTasks(self.tasklist_guid.clone());
        let mut request = ApiRequest::<ListTasklistTasksResponse>::get(api_endpoint.to_url());

        // 构建查询参数
        if let Some(page_size) = self.page_size {
            request = request.query("page_size", page_size.to_string());
        }
        if let Some(page_token) = &self.page_token {
            request = request.query("page_token", page_token);
        }
        if let Some(filter) = &self.filter {
            request = request.query("filter", filter);
        }
        if let Some(sort) = &self.sort {
            request = request.query("sort", sort.to_string());
        }

        openlark_core::http::Transport::request_typed(
            request,
            &self.config,
            Some(option),
            "获取清单任务列表",
        )
        .await
    }
}

impl ApiResponseTrait for ListTasklistTasksResponse {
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
    fn test_get_tasklist_tasks_request() {
        let config = openlark_core::config::Config::builder()
            .app_id("test")
            .app_secret("test")
            .build();

        let request = GetTasklistTasksRequest::new(Arc::new(config), "tasklist_123")
            .page_size(20)
            .filter("priority = 1");

        assert_eq!(request.tasklist_guid, "tasklist_123");
        assert_eq!(request.page_size, Some(20));
        assert_eq!(request.filter, Some("priority = 1".to_string()));
    }

    #[test]
    fn test_tasklist_get_tasks_api_v2_url() {
        let endpoint = TaskApiV2::TasklistGetTasks("tasklist_123".to_string());
        assert_eq!(
            endpoint.to_url(),
            "/open-apis/task/v2/tasklists/tasklist_123/tasks"
        );
    }
}

#[cfg(test)]
mod offline_fifteenth_unit {
    use super::*;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[tokio::test]
    async fn offline_tasklist_tasks_filters_and_validation() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/open-apis/task/v2/tasklists/tl_1/tasks"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0, "msg": "success",
                "data": { "has_more": false, "items": [] }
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
        GetTasklistTasksRequest::new(config.clone(), "tl_1")
            .page_size(10)
            .page_token("tok")
            .filter("priority = 1")
            .sort(serde_json::json!([{ "field": "created_at" }]))
            .execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
            .expect("list options");
        GetTasklistTasksRequest::new(config, "tl_1")
            .execute()
            .await
            .expect("list execute");
        assert!(
            GetTasklistTasksRequest::new(
                Arc::new(Config::builder().app_id("a").app_secret("b").build()),
                " ",
            )
            .execute()
            .await
            .is_err()
        );
        assert_eq!(
            ListTasklistTasksResponse::data_format(),
            ResponseFormat::Data
        );
    }
}
