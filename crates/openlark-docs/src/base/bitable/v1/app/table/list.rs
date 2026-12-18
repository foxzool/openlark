//! Bitable 列出数据表API
//!
//! docPath: <https://open.feishu.cn/document/server-docs/docs/bitable-v1/app-table/list>

use openlark_core::{
    api::{ApiRequest, ApiResponseTrait, ResponseFormat},
    config::Config,
    error::SDKResult,
    http::Transport,
    validate_required,
};
use serde::{Deserialize, Serialize};

/// 列出数据表请求。
#[derive(Debug, Clone)]
pub struct ListTablesRequest {
    /// 多维表格的 app_token
    app_token: String,
    /// 分页大小
    page_size: Option<i32>,
    /// 分页标记
    page_token: Option<String>,
    /// 配置信息
    config: Config,
}

impl ListTablesRequest {
    /// 创建新的数据表列表请求。
    pub fn new(config: Config) -> Self {
        Self {
            app_token: String::new(),
            page_size: None,
            page_token: None,
            config,
        }
    }

    /// 设置多维表格 token。
    pub fn app_token(mut self, app_token: String) -> Self {
        self.app_token = app_token;
        self
    }

    /// 设置分页大小。
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.page_size = Some(page_size.min(100)); // 限制最大100
        self
    }

    /// 设置分页标记。
    pub fn page_token(mut self, page_token: String) -> Self {
        self.page_token = Some(page_token);
        self
    }

    /// 执行请求。
    pub async fn execute(self) -> SDKResult<ListTablesResponse> {
        self.execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
    }

    /// 使用指定请求选项执行请求。
    pub async fn execute_with_options(
        self,
        option: openlark_core::req_option::RequestOption,
    ) -> SDKResult<ListTablesResponse> {
        // === 必填字段验证 ===
        validate_required!(self.app_token.trim(), "app_token");

        // === 边界值验证 ===
        if let Some(page_size) = self.page_size
            && page_size <= 0
        {
            return Err(openlark_core::error::validation_error(
                "page_size",
                "分页大小必须大于0",
            ));
        }

        // 🚀 使用新的enum+builder系统生成API端点
        // 替代传统的字符串拼接方式，提供类型安全和IDE自动补全
        use crate::common::api_endpoints::BitableApiV1;
        let api_endpoint = BitableApiV1::TableList(self.app_token.clone());
        // #439: method 来自 catalog
        let mut api_request: ApiRequest<ListTablesResponse> = api_endpoint.to_request();

        // 构建查询参数
        if let Some(page_size) = self.page_size {
            api_request = api_request.query("page_size", &page_size.to_string());
        }

        if let Some(ref page_token) = self.page_token {
            api_request = api_request.query("page_token", page_token);
        }

        // 发送请求
        Transport::request_typed(
            api_request,
            &self.config,
            Some(option),
            "Bitable 列出数据表API",
        )
        .await
    }
}

/// 数据表信息。
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct TableInfo {
    /// 数据表的ID
    #[serde(skip_serializing_if = "Option::is_none")]
    pub table_id: Option<String>,
    /// 数据表的版本号
    #[serde(skip_serializing_if = "Option::is_none")]
    pub revision: Option<i32>,
    /// 数据表的名称
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

/// 列出数据表响应。
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ListTablesResponse {
    /// 是否还有更多项
    #[serde(default)]
    pub has_more: bool,
    /// 分页标记
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page_token: Option<String>,
    /// 总数
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total: Option<i32>,
    /// 数据表列表
    #[serde(default)]
    pub items: Vec<TableInfo>,
}

impl ApiResponseTrait for ListTablesResponse {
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
        let request = ListTablesRequest::new(config).app_token("".to_string());
        let rt = test_runtime();
        let result = rt.block_on(request.execute());
        assert!(result.is_err());
        let err = result.unwrap_err();
        assert!(err.to_string().contains("app_token"));
    }

    #[test]
    fn test_invalid_page_size() {
        let config = Config::default();
        let request = ListTablesRequest::new(config)
            .app_token("app_token".to_string())
            .page_size(0);
        let rt = test_runtime();
        let result = rt.block_on(request.execute());
        assert!(result.is_err());
        let err = result.unwrap_err();
        assert!(err.to_string().contains("page_size"));
    }

    #[test]
    fn test_response_trait() {
        assert_eq!(ListTablesResponse::data_format(), ResponseFormat::Data);
    }
}

#[cfg(test)]
mod offline_thirty_sixth_unit {
    use super::*;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[tokio::test]
    async fn offline_bitable_table_list() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/open-apis/bitable/v1/apps/app001/tables"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0, "msg": "success", "data": { "items": [], "has_more": false }
            })))
            .mount(&server)
            .await;
        let config = Config::builder()
            .app_id("ci")
            .app_secret("ci")
            .base_url(server.uri())
            .enable_token_cache(false)
            .build();
        ListTablesRequest::new(config.clone())
            .app_token("app001".to_string())
            .page_size(10)
            .page_token("tok".to_string())
            .execute()
            .await
            .expect("list");
        ListTablesRequest::new(config)
            .app_token("app001".to_string())
            .page_size(10)
            .page_token("tok".to_string())
            .execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
            .expect("options");
    }
}

#[cfg(test)]
mod unit82_table_list_without_optional_query {
    use super::*;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[tokio::test]
    async fn unit82_table_list_without_optional_query() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/open-apis/bitable/v1/apps/app082/tables"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0,
                "msg": "success",
                "data": {
                    "items": [{ "table_id": "tbl082", "name": "无分页表" }],
                    "has_more": false,
                    "total": 1
                }
            })))
            .mount(&server)
            .await;
        let config = Config::builder()
            .app_id("ci_app_id")
            .app_secret("ci_app_secret")
            .base_url(server.uri())
            .enable_token_cache(false)
            .build();
        let resp = ListTablesRequest::new(config)
            .app_token("app082".to_string())
            .execute()
            .await
            .expect("table list without optional query");
        assert!(!resp.has_more);
        assert_eq!(resp.total, Some(1));
        assert_eq!(resp.items[0].table_id.as_deref(), Some("tbl082"));
        assert_eq!(resp.items[0].name.as_deref(), Some("无分页表"));
        let received = server.received_requests().await.unwrap_or_default();
        let query = received[0].url.query().unwrap_or("");
        assert!(!query.contains("page_size="), "{query}");
        assert!(!query.contains("page_token="), "{query}");
    }
}
