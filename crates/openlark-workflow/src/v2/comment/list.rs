//! 获取评论列表
//!
//! docPath: <https://open.feishu.cn/document/task-v2/comment/list>

use crate::common::api_endpoints::TaskApiV2;
use crate::v2::comment::models::ListCommentsResponse;
use openlark_core::{
    SDKResult,
    api::{ApiRequest, ApiResponseTrait, ResponseFormat},
    config::Config,
    validate_required,
};
use std::sync::Arc;

/// 获取评论列表请求
#[derive(Debug, Clone)]
pub struct ListCommentsRequest {
    /// 配置信息
    config: Arc<Config>,
    /// 资源类型
    resource_type: String,
    /// 资源 ID
    resource_id: String,
    /// 分页大小
    page_size: Option<i32>,
    /// 分页标记
    page_token: Option<String>,
    /// 排序方向
    direction: Option<String>,
    /// 用户 ID 类型
    user_id_type: Option<String>,
}

impl ListCommentsRequest {
    /// 创建新的请求构建器。
    pub fn new(config: Arc<Config>, task_guid: String) -> Self {
        Self {
            config,
            resource_type: "task".to_string(),
            resource_id: task_guid,
            page_size: None,
            page_token: None,
            direction: None,
            user_id_type: None,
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

    /// 设置资源类型。
    pub fn resource_type(mut self, resource_type: impl Into<String>) -> Self {
        self.resource_type = resource_type.into();
        self
    }

    /// 设置资源 ID。
    pub fn resource_id(mut self, resource_id: impl Into<String>) -> Self {
        self.resource_id = resource_id.into();
        self
    }

    /// 设置排序方向（`asc` 或 `desc`）。
    pub fn direction(mut self, direction: impl Into<String>) -> Self {
        self.direction = Some(direction.into());
        self
    }

    /// 设置用户 ID 类型。
    pub fn user_id_type(mut self, user_id_type: impl Into<String>) -> Self {
        self.user_id_type = Some(user_id_type.into());
        self
    }

    /// 执行请求
    pub async fn execute(self) -> SDKResult<ListCommentsResponse> {
        self.execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
    }

    /// 执行请求（带选项）
    pub async fn execute_with_options(
        self,
        option: openlark_core::req_option::RequestOption,
    ) -> SDKResult<ListCommentsResponse> {
        // 验证必填字段
        validate_required!(self.resource_id.trim(), "资源ID不能为空");
        validate_required!(self.resource_type.trim(), "资源类型不能为空");

        let api_endpoint = TaskApiV2::CommentList;
        let mut request = ApiRequest::<ListCommentsResponse>::get(api_endpoint.to_url());

        // 构建查询参数
        if let Some(page_size) = self.page_size {
            request = request.query("page_size", page_size.to_string());
        }
        if let Some(page_token) = &self.page_token {
            request = request.query("page_token", page_token);
        }
        request = request.query("resource_type", &self.resource_type);
        request = request.query("resource_id", &self.resource_id);
        if let Some(direction) = &self.direction {
            request = request.query("direction", direction);
        }
        if let Some(user_id_type) = &self.user_id_type {
            request = request.query("user_id_type", user_id_type);
        }

        openlark_core::http::Transport::request_typed(
            request,
            &self.config,
            Some(option),
            "获取评论列表",
        )
        .await
    }
}

impl ApiResponseTrait for ListCommentsResponse {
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
    fn test_list_comments_request() {
        let config = openlark_core::config::Config::builder()
            .app_id("test")
            .app_secret("test")
            .build();

        let request =
            ListCommentsRequest::new(Arc::new(config), "task_123".to_string()).page_size(20);

        assert_eq!(request.resource_id, "task_123");
        assert_eq!(request.page_size, Some(20));
    }
}

#[cfg(test)]
mod offline_seventh_unit {
    use super::*;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[tokio::test]
    async fn offline_list_comments_filters_and_options() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/open-apis/task/v2/comments"))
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
        ListCommentsRequest::new(config.clone(), "task_1".into())
            .page_size(10)
            .page_token("tok")
            .resource_type("task")
            .resource_id("task_1")
            .direction("asc")
            .user_id_type("open_id")
            .execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
            .expect("list comments");
        ListCommentsRequest::new(config, "task_1".into())
            .execute()
            .await
            .expect("list execute");
        assert!(
            ListCommentsRequest::new(
                Arc::new(Config::builder().app_id("a").app_secret("b").build()),
                " ".into(),
            )
            .execute()
            .await
            .is_err()
        );
        assert_eq!(ListCommentsResponse::data_format(), ResponseFormat::Data);
    }
}
