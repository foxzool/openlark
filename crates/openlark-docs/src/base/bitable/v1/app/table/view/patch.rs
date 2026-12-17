//! Bitable 更新视图
//!
//! docPath: <https://open.feishu.cn/document/server-docs/docs/bitable-v1/app-table-view/patch>

use crate::common::api_endpoints::BitableApiV1;
use openlark_core::{
    api::{ApiRequest, ApiResponseTrait, ResponseFormat},
    config::Config,
    error::SDKResult,
    http::Transport,
    req_option::RequestOption,
    validate_required,
};
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// 视图信息
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct View {
    /// 视图 ID
    pub view_id: String,
    /// 视图名称
    pub view_name: String,
    /// 视图类型
    pub view_type: String,
    /// 视图公共等级（部分接口返回）
    #[serde(skip_serializing_if = "Option::is_none")]
    pub view_public_level: Option<String>,
    /// 个人视图所有者的 ID（部分接口返回，ID 类型与 user_id_type 保持一致）
    #[serde(skip_serializing_if = "Option::is_none")]
    pub view_private_owner_id: Option<String>,
    /// 视图属性（仅部分接口返回）
    #[serde(skip_serializing_if = "Option::is_none")]
    pub property: Option<Value>,
    /// 创建时间（仅部分接口返回）
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_time: Option<String>,
    /// 更新时间（仅部分接口返回）
    #[serde(skip_serializing_if = "Option::is_none")]
    pub modified_time: Option<String>,
}

/// 更新视图请求体
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct PatchViewData {
    /// 视图名称
    #[serde(skip_serializing_if = "Option::is_none")]
    pub view_name: Option<String>,
    /// 视图属性
    #[serde(skip_serializing_if = "Option::is_none")]
    pub property: Option<Value>,
}

impl PatchViewData {
    /// 创建仅修改视图名称的更新载荷。
    pub fn new(view_name: impl Into<String>) -> Self {
        Self {
            view_name: Some(view_name.into()),
            property: None,
        }
    }

    /// 设置视图属性。
    pub fn with_property(mut self, property: Value) -> Self {
        self.property = Some(property);
        self
    }
}

/// 更新视图响应。
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct PatchViewResponse {
    /// 视图信息
    pub view: View,
}

impl ApiResponseTrait for PatchViewResponse {
    fn data_format() -> ResponseFormat {
        ResponseFormat::Data
    }
}

/// 更新视图请求
#[derive(Debug, Clone)]
pub struct PatchViewRequest {
    config: Config,
    app_token: String,
    table_id: String,
    view_id: String,
    payload: PatchViewData,
}

impl PatchViewRequest {
    /// 创建新的视图更新请求。
    pub fn new(config: Config) -> Self {
        Self {
            config,
            app_token: String::new(),
            table_id: String::new(),
            view_id: String::new(),
            payload: PatchViewData::default(),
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

    /// 设置更新载荷。
    pub fn payload(mut self, payload: PatchViewData) -> Self {
        self.payload = payload;
        self
    }

    /// 执行请求。
    pub async fn execute(self) -> SDKResult<PatchViewResponse> {
        self.execute_with_options(RequestOption::default()).await
    }

    /// 使用指定请求选项执行请求。
    pub async fn execute_with_options(self, option: RequestOption) -> SDKResult<PatchViewResponse> {
        validate_required!(self.app_token.trim(), "app_token");
        validate_required!(self.table_id.trim(), "table_id");
        validate_required!(self.view_id.trim(), "view_id");

        if self.payload.view_name.is_none() && self.payload.property.is_none() {
            return Err(openlark_core::error::validation_error(
                "payload",
                "至少需要提供一个更新字段（view_name 或 property）",
            ));
        }

        if let Some(ref view_name) = self.payload.view_name {
            if view_name.trim().is_empty() {
                return Err(openlark_core::error::validation_error(
                    "view_name",
                    "视图名称不能为空",
                ));
            }
            if view_name.len() > 100 {
                return Err(openlark_core::error::validation_error(
                    "view_name",
                    "视图名称长度不能超过100个字符",
                ));
            }
            if view_name.contains('[') || view_name.contains(']') {
                return Err(openlark_core::error::validation_error(
                    "view_name",
                    "视图名称不能包含 '[' 或 ']'",
                ));
            }
        }

        let api_endpoint = BitableApiV1::ViewPatch(self.app_token, self.table_id, self.view_id);
        // #439: method 来自 catalog
        let api_request: ApiRequest<PatchViewResponse> = api_endpoint
            .to_request()
            .body(serde_json::to_vec(&self.payload)?);

        Transport::request_typed(api_request, &self.config, Some(option), "Bitable 更新视图").await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use wiremock::MockServer;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, ResponseTemplate};

    /// 端到端：PATCH .../views/{view_id} → PatchViewResponse（view）。
    #[tokio::test]
    async fn test_patch_view_returns_data_on_success() {
        let server = MockServer::start().await;
        Mock::given(method("PATCH"))
            .and(path("/open-apis/bitable/v1/apps/app001/tables/tbl001/views/vw001"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "code": 0, "msg": "success",
                "data": { "view": { "view_id": "vw001", "view_name": "视图名", "view_type": "grid" } }
            })))
            .mount(&server).await;

        let config = Config::builder()
            .app_id("ci_app_id")
            .app_secret("ci_app_secret")
            .base_url(server.uri())
            .enable_token_cache(false)
            .build();

        let resp = PatchViewRequest::new(config)
            .app_token("app001".into())
            .table_id("tbl001".into())
            .view_id("vw001".into())
            .payload(PatchViewData::new("视图名"))
            .execute()
            .await
            .expect("更新视图应成功");
        assert_eq!(resp.view.view_id, "vw001");
        assert_eq!(resp.view.view_name, "视图名");

        let received = server.received_requests().await.unwrap_or_default();
        assert_eq!(received.len(), 1);
        assert_eq!(
            received[0].url.path(),
            "/open-apis/bitable/v1/apps/app001/tables/tbl001/views/vw001"
        );
    }
}

#[cfg(test)]
mod offline_thirty_fourth_unit {
    use super::*;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    fn ready(config: Config) -> PatchViewRequest {
        PatchViewRequest::new(config)
            .app_token("app001".into())
            .table_id("tbl001".into())
            .view_id("vw001".into())
    }

    #[tokio::test]
    async fn offline_bitable_view_patch() {
        let config = Config::builder().app_id("ci").app_secret("ci").build();
        assert!(ready(config.clone()).execute().await.is_err());
        assert!(
            ready(config.clone())
                .payload(PatchViewData::new(" "))
                .execute()
                .await
                .is_err()
        );
        assert!(
            ready(config.clone())
                .payload(PatchViewData::new("a".repeat(101)))
                .execute()
                .await
                .is_err()
        );
        assert!(
            ready(config)
                .payload(PatchViewData::new("bad["))
                .execute()
                .await
                .is_err()
        );

        let server = MockServer::start().await;
        Mock::given(method("PATCH"))
            .and(path(
                "/open-apis/bitable/v1/apps/app001/tables/tbl001/views/vw001",
            ))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0, "msg": "success",
                "data": { "view": { "view_id": "vw001", "view_name": "视图", "view_type": "grid" } }
            })))
            .mount(&server)
            .await;
        let config = Config::builder()
            .app_id("ci")
            .app_secret("ci")
            .base_url(server.uri())
            .enable_token_cache(false)
            .build();
        ready(config)
            .payload(PatchViewData::new("视图").with_property(serde_json::json!({ "filter": [] })))
            .execute_with_options(RequestOption::default())
            .await
            .expect("patch");
    }
}

#[cfg(test)]
mod unit85_view_patch_property_only {
    use super::*;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[tokio::test]
    async fn unit85_view_patch_property_only() {
        let server = MockServer::start().await;
        Mock::given(method("PATCH"))
            .and(path(
                "/open-apis/bitable/v1/apps/app085/tables/tbl085/views/vw085",
            ))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0,
                "msg": "success",
                "data": { "view": { "view_id": "vw085", "view_name": "视图", "view_type": "grid" } }
            })))
            .mount(&server)
            .await;
        let config = Config::builder()
            .app_id("ci_app_id")
            .app_secret("ci_app_secret")
            .base_url(server.uri())
            .enable_token_cache(false)
            .build();
        let resp = PatchViewRequest::new(config)
            .app_token("app085".into())
            .table_id("tbl085".into())
            .view_id("vw085".into())
            .payload(PatchViewData {
                view_name: None,
                property: Some(serde_json::json!({ "filter": [] })),
            })
            .execute()
            .await
            .expect("view patch property only");
        assert_eq!(resp.view.view_id, "vw085");
        assert_eq!(resp.view.view_name, "视图");
        let received = server.received_requests().await.unwrap_or_default();
        let sent: serde_json::Value =
            serde_json::from_slice(&received[0].body).expect("request body");
        assert_eq!(sent["property"]["filter"], serde_json::json!([]));
        assert!(sent.get("view_name").is_none(), "{sent}");
    }
}
