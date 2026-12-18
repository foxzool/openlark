//! 查询任务列表（v4）
//!
//! docPath: <https://open.feishu.cn/document/server-docs/approval-v4/approval-search/search>

use openlark_core::{
    SDKResult,
    api::{ApiRequest, ApiResponseTrait, ResponseFormat},
    config::Config,
};
use serde::Deserialize;
use std::sync::Arc;

/// 审批任务列表项（v4）
#[derive(Debug, Clone, Deserialize)]
pub struct TaskItemV4 {
    /// 任务 ID
    pub task_id: String,
    /// 审批实例 Code
    pub instance_code: String,
    /// 任务状态
    pub status: String,
}

/// 查询任务列表响应（v4）
#[derive(Debug, Clone, Deserialize)]
pub struct SearchTaskResponseV4 {
    /// 任务列表
    pub items: Vec<TaskItemV4>,
    /// 是否有更多数据
    pub has_more: Option<bool>,
}

/// 查询任务列表请求（v4）
#[derive(Debug, Clone)]
pub struct SearchTaskRequestV4 {
    config: Arc<Config>,
}

impl SearchTaskRequestV4 {
    /// 创建请求实例。
    pub fn new(config: Arc<Config>) -> Self {
        Self { config }
    }

    /// 执行请求
    pub async fn execute(self) -> SDKResult<SearchTaskResponseV4> {
        self.execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
    }

    /// 执行请求（带选项）
    pub async fn execute_with_options(
        self,
        option: openlark_core::req_option::RequestOption,
    ) -> SDKResult<SearchTaskResponseV4> {
        let api_endpoint = crate::common::api_endpoints::ApprovalApiV4::TaskSearch;
        let request = ApiRequest::<SearchTaskResponseV4>::post(api_endpoint.to_url());

        openlark_core::http::Transport::request_typed(
            request,
            &self.config,
            Some(option),
            "响应数据为空",
        )
        .await
    }
}

impl ApiResponseTrait for SearchTaskResponseV4 {
    fn data_format() -> ResponseFormat {
        ResponseFormat::Data
    }
}

#[cfg(test)]
#[allow(unused_imports)]
mod tests {

    #[test]
    fn test_task_search_v4_url() {
        let endpoint = crate::common::api_endpoints::ApprovalApiV4::TaskSearch;
        assert_eq!(endpoint.to_url(), "/open-apis/approval/v4/tasks/search");
    }
}

#[cfg(test)]
mod offline_twenty_ninth_unit {
    use super::*;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[tokio::test]
    async fn offline_task_search() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/open-apis/approval/v4/tasks/search"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0, "msg": "success", "data": { "items": [] }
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
        SearchTaskRequestV4::new(config.clone())
            .execute()
            .await
            .expect("search");
        SearchTaskRequestV4::new(config)
            .execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
            .expect("options");
    }
}
