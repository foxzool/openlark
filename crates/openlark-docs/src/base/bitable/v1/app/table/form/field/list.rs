//! Bitable 列出表单问题
//!
//! docPath: <https://open.feishu.cn/document/server-docs/docs/bitable-v1/app-table-form-field/list>

use openlark_core::{
    SDKResult,
    api::{ApiRequest, ApiResponseTrait, ResponseFormat},
    config::Config,
    http::Transport,
    validate_required,
};
use serde::{Deserialize, Serialize};

/// 表单问题项
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct FormFieldQuestion {
    /// 字段 ID。
    pub field_id: String,
    /// 问题标题。
    pub title: String,
    /// 问题描述。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// 是否必答。
    pub required: bool,
    /// 是否可见。
    pub visible: bool,
}

/// 列出表单问题请求
#[derive(Debug, Clone)]
pub struct ListFormFieldQuestionRequest {
    config: Config,
    app_token: String,
    table_id: String,
    form_id: String,
    page_size: Option<i32>,
    page_token: Option<String>,
}

impl ListFormFieldQuestionRequest {
    /// 创建新的表单问题列表请求。
    pub fn new(config: Config) -> Self {
        Self {
            config,
            app_token: String::new(),
            table_id: String::new(),
            form_id: String::new(),
            page_size: None,
            page_token: None,
        }
    }

    /// 设置多维表格 token。
    pub fn app_token(mut self, app_token: String) -> Self {
        self.app_token = app_token;
        self
    }

    /// 设置数据表 ID。
    pub fn table_id(mut self, table_id: String) -> Self {
        self.table_id = table_id;
        self
    }

    /// 设置表单 ID。
    pub fn form_id(mut self, form_id: String) -> Self {
        self.form_id = form_id;
        self
    }

    /// 设置分页大小。
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.page_size = Some(page_size);
        self
    }

    /// 设置分页标记。
    pub fn page_token(mut self, page_token: String) -> Self {
        self.page_token = Some(page_token);
        self
    }

    /// 执行请求。
    pub async fn execute(self) -> SDKResult<ListFormFieldQuestionResponse> {
        self.execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
    }

    /// 使用指定请求选项执行请求。
    pub async fn execute_with_options(
        self,
        option: openlark_core::req_option::RequestOption,
    ) -> SDKResult<ListFormFieldQuestionResponse> {
        // === 必填字段验证 ===
        validate_required!(self.app_token.trim(), "应用令牌不能为空");
        validate_required!(self.table_id.trim(), "数据表ID不能为空");
        validate_required!(self.form_id.trim(), "表单ID不能为空");

        // === 边界值验证 ===
        if let Some(page_size) = self.page_size
            && (page_size < 1 || page_size > 100)
        {
            return Err(openlark_core::error::validation_error(
                "page_size",
                "page_size 必须在 1~100 之间",
            ));
        }

        use crate::common::api_endpoints::BitableApiV1;
        let api_endpoint = BitableApiV1::FormFieldList(
            self.app_token.clone(),
            self.table_id.clone(),
            self.form_id.clone(),
        );

        let mut api_request: ApiRequest<ListFormFieldQuestionResponse> = api_endpoint.to_request();

        if let Some(page_size) = self.page_size {
            api_request = api_request.query("page_size", &page_size.to_string());
        }
        if let Some(page_token) = &self.page_token {
            api_request = api_request.query("page_token", page_token);
        }

        Transport::request_typed(api_request, &self.config, Some(option), "列出表单问题").await
    }
}

/// 列出表单问题响应（data）。
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ListFormFieldQuestionResponse {
    /// 问题列表。
    pub items: Vec<FormFieldQuestion>,
    /// 下一页分页标记。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page_token: Option<String>,
    /// 是否还有更多数据。
    pub has_more: bool,
    /// 总数。
    pub total: i32,
}

impl ApiResponseTrait for ListFormFieldQuestionResponse {
    fn data_format() -> ResponseFormat {
        ResponseFormat::Data
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use openlark_core::testing::prelude::test_runtime;

    #[test]
    fn test_empty_app_token() {
        let config = Config::default();
        let request = ListFormFieldQuestionRequest::new(config)
            .app_token("".to_string())
            .table_id("table_id".to_string())
            .form_id("form_id".to_string());
        let rt = test_runtime();
        let result = rt.block_on(request.execute());
        assert!(result.is_err());
    }

    #[test]
    fn test_page_size_out_of_range() {
        let config = Config::default();
        let request = ListFormFieldQuestionRequest::new(config)
            .app_token("app_token".to_string())
            .table_id("table_id".to_string())
            .form_id("form_id".to_string())
            .page_size(101);
        let rt = test_runtime();
        let result = rt.block_on(request.execute());
        assert!(result.is_err());
        let err = result.unwrap_err();
        assert!(err.to_string().contains("page_size"));
    }

    #[test]
    fn test_response_trait() {
        assert_eq!(
            ListFormFieldQuestionResponse::data_format(),
            ResponseFormat::Data
        );
    }
}

#[cfg(test)]
mod offline_thirty_eighth_unit {
    use super::*;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[tokio::test]
    async fn offline_form_field_list() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path(
                "/open-apis/bitable/v1/apps/app001/tables/tbl001/forms/form001/fields",
            ))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0, "msg": "success", "data": { "items": [], "has_more": false, "total": 0 }
            })))
            .mount(&server)
            .await;
        let config = Config::builder()
            .app_id("ci")
            .app_secret("ci")
            .base_url(server.uri())
            .enable_token_cache(false)
            .build();
        ListFormFieldQuestionRequest::new(config.clone())
            .app_token("app001".to_string())
            .table_id("tbl001".to_string())
            .form_id("form001".to_string())
            .page_size(10)
            .page_token("tok".to_string())
            .execute()
            .await
            .expect("list");
        ListFormFieldQuestionRequest::new(config)
            .app_token("app001".to_string())
            .table_id("tbl001".to_string())
            .form_id("form001".to_string())
            .page_size(10)
            .page_token("tok".to_string())
            .execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
            .expect("options");
    }
}

#[cfg(test)]
mod unit83_form_fields_without_optional_query {
    use super::*;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[tokio::test]
    async fn unit83_form_fields_without_optional_query() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path(
                "/open-apis/bitable/v1/apps/app083/tables/tbl083/forms/form083/fields",
            ))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0,
                "msg": "success",
                "data": { "items": [], "has_more": false, "total": 0 }
            })))
            .mount(&server)
            .await;
        let config = Config::builder()
            .app_id("ci_app_id")
            .app_secret("ci_app_secret")
            .base_url(server.uri())
            .enable_token_cache(false)
            .build();
        let resp = ListFormFieldQuestionRequest::new(config)
            .app_token("app083".to_string())
            .table_id("tbl083".to_string())
            .form_id("form083".to_string())
            .execute()
            .await
            .expect("form fields without optional query");
        assert!(resp.items.is_empty());
        assert!(!resp.has_more);
        assert_eq!(resp.total, 0);
        let received = server.received_requests().await.unwrap_or_default();
        let query = received[0].url.query().unwrap_or("");
        assert!(!query.contains("page_size="), "{query}");
        assert!(!query.contains("page_token="), "{query}");
    }
}
