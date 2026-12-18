//! Bitable 删除视图
//!
//! docPath: <https://open.feishu.cn/document/server-docs/docs/bitable-v1/app-table-view/delete>

use openlark_core::{
    api::{ApiRequest, ApiResponseTrait, ResponseFormat},
    config::Config,
    error::SDKResult,
    http::Transport,
    req_option::RequestOption,
    validate_required,
};
use serde::{Deserialize, Serialize};

/// 删除视图请求
///
/// 用于删除多维表格数据表中的指定视图。
///
/// # 字段说明
///
/// - `app_token`: 多维表格的 app_token
/// - `table_id`: 数据表的 table_id
/// - `view_id`: 视图的 view_id
///
/// # 示例
///
/// ```rust,ignore
/// use openlark_docs::base::bitable::v1::app::table::view::delete::DeleteViewRequest;
/// use openlark_core::Config;
///
/// let config = Config::default();
/// let request = DeleteViewRequest::new(config)
///     .app_token("app_token_xyz".to_string())
///     .table_id("table_id_xyz".to_string())
///     .view_id("view_id_xyz".to_string());
/// ```
#[derive(Debug, Clone)]
pub struct DeleteViewRequest {
    /// 配置信息
    config: Config,
    /// 多维表格的 app_token
    app_token: String,
    /// 数据表的 table_id
    table_id: String,
    /// 视图的 view_id
    view_id: String,
}

impl DeleteViewRequest {
    /// 创建新的视图删除请求。
    pub fn new(config: Config) -> Self {
        Self {
            config,
            app_token: String::new(),
            table_id: String::new(),
            view_id: String::new(),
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

    /// 设置视图 ID。
    pub fn view_id(mut self, view_id: String) -> Self {
        self.view_id = view_id;
        self
    }

    /// 执行请求。
    pub async fn execute(self) -> SDKResult<DeleteViewResponse> {
        self.execute_with_options(RequestOption::default()).await
    }

    /// 使用指定请求选项执行请求。
    pub async fn execute_with_options(
        self,
        option: RequestOption,
    ) -> SDKResult<DeleteViewResponse> {
        // === 必填字段验证 ===
        validate_required!(self.app_token.trim(), "app_token");

        validate_required!(self.table_id.trim(), "table_id");

        validate_required!(self.view_id.trim(), "view_id");

        // 🚀 使用新的enum+builder系统生成API端点
        // 替代传统的字符串拼接方式，提供类型安全和IDE自动补全
        use crate::common::api_endpoints::BitableApiV1;
        let api_endpoint = BitableApiV1::ViewDelete(
            self.app_token.clone(),
            self.table_id.clone(),
            self.view_id.clone(),
        );

        // 创建API请求 - 使用类型安全的URL生成
        let api_request: ApiRequest<DeleteViewResponse> = api_endpoint.to_request();

        // 发送请求
        Transport::request_typed(api_request, &self.config, Some(option), "Bitable 删除视图").await
    }
}

/// 删除视图响应。
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct DeleteViewResponse {}

impl ApiResponseTrait for DeleteViewResponse {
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
        let request = DeleteViewRequest::new(config)
            .app_token("".to_string())
            .table_id("table_id".to_string())
            .view_id("view_id".to_string());

        let rt = test_runtime();
        let result = rt.block_on(request.execute());

        assert!(result.is_err());
        let err = result.unwrap_err();
        assert!(err.to_string().contains("app_token"));
    }

    #[test]
    fn test_empty_table_id() {
        let config = Config::default();
        let request = DeleteViewRequest::new(config)
            .app_token("app_token".to_string())
            .table_id("".to_string())
            .view_id("view_id".to_string());

        let rt = test_runtime();
        let result = rt.block_on(request.execute());

        assert!(result.is_err());
        let err = result.unwrap_err();
        assert!(err.to_string().contains("table_id"));
    }

    #[test]
    fn test_empty_view_id() {
        let config = Config::default();
        let request = DeleteViewRequest::new(config)
            .app_token("app_token".to_string())
            .table_id("table_id".to_string())
            .view_id("".to_string());

        let rt = test_runtime();
        let result = rt.block_on(request.execute());

        assert!(result.is_err());
        let err = result.unwrap_err();
        assert!(err.to_string().contains("view_id"));
    }

    #[test]
    fn test_delete_view_request_builder() {
        let config = Config::default();
        let request = DeleteViewRequest::new(config)
            .app_token("app_token".to_string())
            .table_id("table_id".to_string())
            .view_id("view_id".to_string());

        assert_eq!(request.app_token, "app_token");
        assert_eq!(request.table_id, "table_id");
        assert_eq!(request.view_id, "view_id");
    }
}

#[cfg(test)]
mod offline_forty_sixth_unit {
    use super::*;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    fn offline_mock_config(base: String) -> Config {
        Config::builder()
            .app_id("ci")
            .app_secret("ci")
            .base_url(base)
            .enable_token_cache(false)
            .build()
    }

    #[tokio::test]
    async fn offline_view_delete_remaining() {
        let server = MockServer::start().await;
        Mock::given(method("DELETE"))
            .and(path(
                "/open-apis/bitable/v1/apps/app46/tables/tbl46/views/vew46",
            ))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0, "msg": "success", "data": {}
            })))
            .mount(&server)
            .await;

        DeleteViewRequest::new(offline_mock_config(server.uri()))
            .app_token("app46".into())
            .table_id("tbl46".into())
            .view_id("vew46".into())
            .execute()
            .await
            .expect("delete");
        DeleteViewRequest::new(offline_mock_config(server.uri()))
            .app_token("app46".into())
            .table_id("tbl46".into())
            .view_id("vew46".into())
            .execute_with_options(RequestOption::default())
            .await
            .expect("options");
        assert_eq!(DeleteViewResponse::data_format(), ResponseFormat::Data);
    }
}
