//! Bitable 新增视图
//!
//! docPath: <https://open.feishu.cn/document/server-docs/docs/bitable-v1/app-table-view/create>

use openlark_core::{
    api::{ApiRequest, ApiResponseTrait, ResponseFormat},
    config::Config,
    error::SDKResult,
    http::Transport,
    req_option::RequestOption,
    validate_required,
};
use serde::{Deserialize, Serialize};

// 从 patch 模块导入 View 类型
use super::patch::View;

/// 新增视图请求
///
/// 用于在多维表格的数据表中创建新视图。
///
/// # 字段说明
///
/// - `app_token`: 多维表格的 app_token
/// - `table_id`: 数据表的 table_id
/// - `view`: 视图信息，包含视图名称和类型
///
/// # 示例
///
/// ```rust,ignore
/// use openlark_docs::base::bitable::v1::app::table::view::create::{CreateViewRequest, CreateViewData};
/// use openlark_core::Config;
///
/// let config = Config::default();
/// let view_data = CreateViewData::grid_view("我的表格视图");
/// let request = CreateViewRequest::new(config)
///     .app_token("app_token_xyz".to_string())
///     .table_id("table_id_xyz".to_string())
///     .view(view_data);
/// ```
#[derive(Debug, Clone)]
pub struct CreateViewRequest {
    /// 配置信息
    config: Config,
    /// 多维表格的 app_token
    app_token: String,
    /// 数据表的 table_id
    table_id: String,
    /// 视图信息
    view: CreateViewData,
}

impl CreateViewRequest {
    /// 创建新的视图创建请求。
    pub fn new(config: Config) -> Self {
        Self {
            config,
            app_token: String::new(),
            table_id: String::new(),
            view: CreateViewData::default(),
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

    /// 设置视图信息。
    pub fn view(mut self, view: CreateViewData) -> Self {
        self.view = view;
        self
    }

    /// 执行请求。
    pub async fn execute(self) -> SDKResult<CreateViewResponse> {
        self.execute_with_options(RequestOption::default()).await
    }

    /// 使用指定请求选项执行请求。
    pub async fn execute_with_options(
        self,
        option: RequestOption,
    ) -> SDKResult<CreateViewResponse> {
        // === 必填字段验证 ===
        validate_required!(self.app_token.trim(), "app_token");

        validate_required!(self.table_id.trim(), "table_id");

        if self.view.view_name.trim().is_empty() {
            return Err(openlark_core::error::validation_error(
                "view.view_name",
                "视图名称不能为空",
            ));
        }

        // === 业务规则验证 ===
        if self.view.view_name.len() > 100 {
            return Err(openlark_core::error::validation_error(
                "view.view_name",
                "视图名称长度不能超过100个字符",
            ));
        }

        // 视图名称不能包含 [ ]
        if self.view.view_name.contains('[') || self.view.view_name.contains(']') {
            return Err(openlark_core::error::validation_error(
                "view.view_name",
                "视图名称不能包含 '[' 或 ']'",
            ));
        }

        // === 枚举值验证 ===
        // 验证视图类型
        if let Some(ref view_type) = self.view.view_type {
            let valid_types = ["grid", "kanban", "gallery", "gantt", "form"];
            if !valid_types.contains(&view_type.as_str()) {
                return Err(openlark_core::error::validation_error(
                    "view.view_type",
                    "视图类型必须是以下之一: grid, kanban, gallery, gantt, form",
                ));
            }
        }

        // 🚀 使用新的enum+builder系统生成API端点
        // 替代传统的字符串拼接方式，提供类型安全和IDE自动补全
        use crate::common::api_endpoints::BitableApiV1;
        let api_endpoint = BitableApiV1::ViewCreate(self.app_token.clone(), self.table_id.clone());
        // #439: method 来自 catalog
        let api_request: ApiRequest<CreateViewResponse> = api_endpoint
            .to_request()
            .body(serde_json::to_vec(&self.view)?);

        // 发送请求
        Transport::request_typed(api_request, &self.config, Some(option), "Bitable 新增视图").await
    }
}

#[derive(Serialize, Default, Debug, Clone)]
/// 新增视图请求体。
pub struct CreateViewRequestBody {
    /// 视图名称
    pub view_name: String,
    /// 视图类型，可选值：grid (表格视图)、kanban (看板视图)、gallery (画册视图)、gantt (甘特视图)、form (表单视图)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub view_type: Option<String>,
}

/// 兼容旧名：视图数据即新增视图请求体。
pub type CreateViewData = CreateViewRequestBody;

impl CreateViewRequestBody {
    /// 创建仅包含名称的视图配置。
    pub fn new(view_name: impl ToString) -> Self {
        Self {
            view_name: view_name.to_string(),
            view_type: None,
        }
    }

    /// 创建表格视图
    pub fn grid_view(view_name: impl ToString) -> Self {
        Self {
            view_name: view_name.to_string(),
            view_type: Some("grid".to_string()),
        }
    }

    /// 创建看板视图
    pub fn kanban_view(view_name: impl ToString) -> Self {
        Self {
            view_name: view_name.to_string(),
            view_type: Some("kanban".to_string()),
        }
    }

    /// 创建画册视图
    pub fn gallery_view(view_name: impl ToString) -> Self {
        Self {
            view_name: view_name.to_string(),
            view_type: Some("gallery".to_string()),
        }
    }

    /// 创建甘特视图
    pub fn gantt_view(view_name: impl ToString) -> Self {
        Self {
            view_name: view_name.to_string(),
            view_type: Some("gantt".to_string()),
        }
    }

    /// 设置视图类型。
    pub fn with_view_type(mut self, view_type: impl ToString) -> Self {
        self.view_type = Some(view_type.to_string());
        self
    }
}

/// 创建视图响应。
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct CreateViewResponse {
    /// 视图信息
    pub view: View,
}

impl ApiResponseTrait for CreateViewResponse {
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
        let view_data = CreateViewData::grid_view("测试视图");
        let request = CreateViewRequest::new(config)
            .app_token("".to_string())
            .table_id("table_id".to_string())
            .view(view_data);

        let rt = test_runtime();
        let result = rt.block_on(request.execute());

        assert!(result.is_err());
        let err = result.unwrap_err();
        assert!(err.to_string().contains("app_token") || err.to_string().contains("app_token"));
    }

    #[test]
    fn test_empty_table_id() {
        let config = Config::default();
        let view_data = CreateViewData::grid_view("测试视图");
        let request = CreateViewRequest::new(config)
            .app_token("app_token".to_string())
            .table_id("".to_string())
            .view(view_data);

        let rt = test_runtime();
        let result = rt.block_on(request.execute());

        assert!(result.is_err());
        let err = result.unwrap_err();
        assert!(err.to_string().contains("table_id"));
    }

    #[test]
    fn test_empty_view_name() {
        let config = Config::default();
        let view_data = CreateViewData {
            view_name: "".to_string(),
            view_type: Some("grid".to_string()),
        };
        let request = CreateViewRequest::new(config)
            .app_token("app_token".to_string())
            .table_id("table_id".to_string())
            .view(view_data);

        let rt = test_runtime();
        let result = rt.block_on(request.execute());

        assert!(result.is_err());
        let err = result.unwrap_err();
        assert!(err.to_string().contains("view_name"));
    }

    #[test]
    fn test_view_name_too_long() {
        let config = Config::default();
        let long_name = "a".repeat(101);
        let view_data = CreateViewData {
            view_name: long_name,
            view_type: Some("grid".to_string()),
        };
        let request = CreateViewRequest::new(config)
            .app_token("app_token".to_string())
            .table_id("table_id".to_string())
            .view(view_data);

        let rt = test_runtime();
        let result = rt.block_on(request.execute());

        assert!(result.is_err());
        let err = result.unwrap_err();
        assert!(err.to_string().contains("100"));
    }

    #[test]
    fn test_invalid_view_type() {
        let config = Config::default();
        let view_data = CreateViewData {
            view_name: "测试视图".to_string(),
            view_type: Some("invalid_type".to_string()),
        };
        let request = CreateViewRequest::new(config)
            .app_token("app_token".to_string())
            .table_id("table_id".to_string())
            .view(view_data);

        let rt = test_runtime();
        let result = rt.block_on(request.execute());

        assert!(result.is_err());
        let err = result.unwrap_err();
        assert!(err.to_string().contains("view_type"));
    }

    #[test]
    fn test_view_name_with_brackets() {
        let config = Config::default();
        let view_data = CreateViewData {
            view_name: "测试[视图]".to_string(),
            view_type: Some("grid".to_string()),
        };
        let request = CreateViewRequest::new(config)
            .app_token("app_token".to_string())
            .table_id("table_id".to_string())
            .view(view_data);

        let rt = test_runtime();
        let result = rt.block_on(request.execute());

        assert!(result.is_err());
        let err = result.unwrap_err();
        assert!(err.to_string().contains("[") || err.to_string().contains("]"));
    }
}

#[cfg(test)]
mod offline_seventeenth_unit {
    use super::*;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[tokio::test]
    async fn offline_view_create_execute_and_helpers() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/open-apis/bitable/v1/apps/app/tables/tbl/views"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0, "msg": "success",
                "data": { "view": { "view_id": "vew", "view_name": "表格", "view_type": "grid" } }
            })))
            .mount(&server)
            .await;
        let config = Config::builder()
            .app_id("ci_app_id")
            .app_secret("ci_app_secret")
            .base_url(server.uri())
            .enable_token_cache(false)
            .build();
        let _ = CreateViewData::new("表格");
        let _ = CreateViewData::kanban_view("看板");
        let _ = CreateViewData::gallery_view("画册");
        let _ = CreateViewData::gantt_view("甘特").with_view_type("gantt");
        CreateViewRequest::new(config.clone())
            .app_token("app".to_string())
            .table_id("tbl".to_string())
            .view(CreateViewData::grid_view("表格"))
            .execute()
            .await
            .expect("create view");
        CreateViewRequest::new(config)
            .app_token("app".to_string())
            .table_id("tbl".to_string())
            .view(CreateViewData::grid_view("表格"))
            .execute_with_options(RequestOption::default())
            .await
            .expect("create view options");
        assert_eq!(CreateViewResponse::data_format(), ResponseFormat::Data);
    }
}

#[cfg(test)]
mod unit85_view_create_without_view_type {
    use super::*;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[tokio::test]
    async fn unit85_view_create_without_view_type() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/open-apis/bitable/v1/apps/app085/tables/tbl085/views"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0,
                "msg": "success",
                "data": { "view": { "view_id": "vew085", "view_name": "表格", "view_type": "grid" } }
            })))
            .mount(&server)
            .await;
        let config = Config::builder()
            .app_id("ci_app_id")
            .app_secret("ci_app_secret")
            .base_url(server.uri())
            .enable_token_cache(false)
            .build();
        let resp = CreateViewRequest::new(config)
            .app_token("app085".to_string())
            .table_id("tbl085".to_string())
            .view(CreateViewData::new("表格"))
            .execute()
            .await
            .expect("view create without view_type");
        assert_eq!(resp.view.view_id, "vew085");
        assert_eq!(resp.view.view_name, "表格");
        let received = server.received_requests().await.unwrap_or_default();
        let sent: serde_json::Value =
            serde_json::from_slice(&received[0].body).expect("request body");
        assert_eq!(sent["view_name"], "表格");
        assert!(sent.get("view_type").is_none(), "{sent}");
    }
}
