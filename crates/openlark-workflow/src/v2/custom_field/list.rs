//! 获取自定义字段列表
//!
//! docPath: <https://open.feishu.cn/document/server-docs/docs/task-v2/custom_field/list>

use crate::common::api_endpoints::TaskApiV2;
use crate::v2::custom_field::models::ListCustomFieldsResponse;
use openlark_core::{
    SDKResult,
    api::{ApiRequest, ApiResponseTrait, ResponseFormat},
    config::Config,
};
use std::sync::Arc;

/// 获取自定义字段列表请求
#[derive(Debug, Clone)]
pub struct ListCustomFieldsRequest {
    /// 配置信息
    config: Arc<Config>,
    /// 分页大小
    page_size: Option<i32>,
    /// 分页标记
    page_token: Option<String>,
}

impl ListCustomFieldsRequest {
    /// 创建新的请求构建器。
    pub fn new(config: Arc<Config>) -> Self {
        Self {
            config,
            page_size: None,
            page_token: None,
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

    /// 执行请求
    pub async fn execute(self) -> SDKResult<ListCustomFieldsResponse> {
        self.execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
    }

    /// 执行请求（带选项）
    pub async fn execute_with_options(
        self,
        option: openlark_core::req_option::RequestOption,
    ) -> SDKResult<ListCustomFieldsResponse> {
        // 验证必填字段
        let api_endpoint = TaskApiV2::CustomFieldList;
        let mut request = ApiRequest::<ListCustomFieldsResponse>::get(api_endpoint.to_url());

        // 构建查询参数
        if let Some(page_size) = self.page_size {
            request = request.query("page_size", page_size.to_string());
        }
        if let Some(page_token) = &self.page_token {
            request = request.query("page_token", page_token);
        }

        openlark_core::http::Transport::request_typed(
            request,
            &self.config,
            Some(option),
            "获取自定义字段列表",
        )
        .await
    }
}

impl ApiResponseTrait for ListCustomFieldsResponse {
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
    fn test_list_custom_fields_request() {
        let config = openlark_core::config::Config::builder()
            .app_id("test")
            .app_secret("test")
            .build();

        let request = ListCustomFieldsRequest::new(Arc::new(config)).page_size(20);

        assert_eq!(request.page_size, Some(20));
    }
}

#[cfg(test)]
mod offline_twenty_first_unit {
    use super::*;
    use wiremock::matchers::{method, path_regex};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[tokio::test]
    async fn offline_custom_field_list_execute_and_filters() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path_regex(r"^/open-apis/task/v2/custom_fields"))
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
        ListCustomFieldsRequest::new(config.clone())
            .page_size(10)
            .page_token("tok")
            .execute()
            .await
            .expect("list");
        ListCustomFieldsRequest::new(config)
            .execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
            .expect("list options");
        assert_eq!(
            ListCustomFieldsResponse::data_format(),
            ResponseFormat::Data
        );
    }
}
