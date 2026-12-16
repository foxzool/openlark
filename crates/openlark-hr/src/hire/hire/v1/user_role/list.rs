//! 获取用户角色列表
//!
//! docPath: <https://open.feishu.cn/document/server-docs/hire-v1/user_role/list>

use openlark_core::{
    SDKResult,
    api::{ApiRequest, ApiResponseTrait, ResponseFormat},
    config::Config,
    error,
    http::Transport,
};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;

use crate::common::shared_models::{I18nText, IdNameObject};

/// `ListRequest` 请求。
#[derive(Debug, Clone)]
pub struct ListRequest {
    config: Config,
    page_token: Option<String>,
    page_size: Option<i32>,
    user_id: Option<String>,
    role_id: Option<String>,
    update_start_time: Option<String>,
    update_end_time: Option<String>,
    user_id_type: Option<String>,
}

impl ListRequest {
    /// 创建新的请求实例。
    pub fn new(config: Config) -> Self {
        Self {
            config,
            page_token: None,
            page_size: None,
            user_id: None,
            role_id: None,
            update_start_time: None,
            update_end_time: None,
            user_id_type: None,
        }
    }

    /// 设置分页标记。
    pub fn page_token(mut self, page_token: impl Into<String>) -> Self {
        self.page_token = Some(page_token.into());
        self
    }

    /// 设置分页大小。
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.page_size = Some(page_size);
        self
    }

    /// 设置 `user_id`。
    pub fn user_id(mut self, user_id: impl Into<String>) -> Self {
        self.user_id = Some(user_id.into());
        self
    }

    /// 设置 `role_id`。
    pub fn role_id(mut self, role_id: impl Into<String>) -> Self {
        self.role_id = Some(role_id.into());
        self
    }

    /// 设置 `update_start_time`。
    pub fn update_start_time(mut self, update_start_time: impl Into<String>) -> Self {
        self.update_start_time = Some(update_start_time.into());
        self
    }

    /// 设置 `update_end_time`。
    pub fn update_end_time(mut self, update_end_time: impl Into<String>) -> Self {
        self.update_end_time = Some(update_end_time.into());
        self
    }

    /// 设置用户 ID 类型。
    pub fn user_id_type(mut self, user_id_type: impl Into<String>) -> Self {
        self.user_id_type = Some(user_id_type.into());
        self
    }

    /// 执行请求。
    pub async fn execute(self) -> SDKResult<ListResponse> {
        self.execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
    }

    /// 使用指定请求选项执行请求。
    pub async fn execute_with_options(
        self,
        option: openlark_core::req_option::RequestOption,
    ) -> SDKResult<ListResponse> {
        if let Some(page_size) = self.page_size
            && !(1..=100).contains(&page_size)
        {
            return Err(error::validation_error(
                "page_size",
                "page_size 必须在 1-100 之间",
            ));
        }

        let mut request = ApiRequest::<ListResponse>::get("/open-apis/hire/v1/user_roles");
        if let Some(page_token) = self.page_token {
            request = request.query("page_token", page_token);
        }
        if let Some(page_size) = self.page_size {
            request = request.query("page_size", page_size.to_string());
        }
        if let Some(user_id) = self.user_id {
            request = request.query("user_id", user_id);
        }
        if let Some(role_id) = self.role_id {
            request = request.query("role_id", role_id);
        }
        if let Some(update_start_time) = self.update_start_time {
            request = request.query("update_start_time", update_start_time);
        }
        if let Some(update_end_time) = self.update_end_time {
            request = request.query("update_end_time", update_end_time);
        }
        if let Some(user_id_type) = self.user_id_type {
            request = request.query("user_id_type", user_id_type);
        }
        Transport::request_typed(
            request,
            &self.config,
            Some(option),
            "获取用户角色列表响应数据为空",
        )
        .await
    }
}

/// `ScopeRule`。
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct ScopeRule {
    #[serde(skip_serializing_if = "Option::is_none")]
    /// `rule_type` 字段。
    pub rule_type: Option<i32>,
    #[serde(default, flatten)]
    /// 扩展字段。
    pub extra: HashMap<String, Value>,
}

/// `BusinessManagementScope`。
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct BusinessManagementScope {
    #[serde(skip_serializing_if = "Option::is_none")]
    /// `entity` 字段。
    pub entity: Option<IdNameObject>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// `scope_rule` 字段。
    pub scope_rule: Option<ScopeRule>,
    #[serde(default, flatten)]
    /// 扩展字段。
    pub extra: HashMap<String, Value>,
}

/// `UserRoleItem`。
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct UserRoleItem {
    #[serde(skip_serializing_if = "Option::is_none")]
    /// `user_id` 字段。
    pub user_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// `role_id` 字段。
    pub role_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// `modify_time` 字段。
    pub modify_time: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// `role_name` 字段。
    pub role_name: Option<I18nText>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// `role_description` 字段。
    pub role_description: Option<I18nText>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// `business_management_scopes` 字段。
    pub business_management_scopes: Option<Vec<BusinessManagementScope>>,
    #[serde(default, flatten)]
    /// 扩展字段。
    pub extra: HashMap<String, Value>,
}

/// `ListResponse` 响应。
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct ListResponse {
    #[serde(default)]
    /// 结果项列表。
    pub items: Vec<UserRoleItem>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 下一页分页标记。
    pub page_token: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 是否还有更多结果。
    pub has_more: Option<bool>,
    #[serde(default, flatten)]
    /// 扩展字段。
    pub extra: HashMap<String, Value>,
}

impl ApiResponseTrait for ListResponse {
    fn data_format() -> ResponseFormat {
        ResponseFormat::Data
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use wiremock::MockServer;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, ResponseTemplate};

    /// 端到端：GET /open-apis/hire/v1/user_roles
    #[tokio::test]
    async fn test_list_returns_data_on_success() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/open-apis/hire/v1/user_roles"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "code": 0, "msg": "success", "data": {  }
            })))
            .mount(&server)
            .await;

        let config = Config::builder()
            .app_id("ci_app_id")
            .app_secret("ci_app_secret")
            .base_url(server.uri())
            .enable_token_cache(false)
            .build();

        ListRequest::new(config)
            .execute()
            .await
            .expect("请求应成功");

        let received = server.received_requests().await.unwrap_or_default();
        assert_eq!(received.len(), 1);
    }
}

#[cfg(test)]
mod offline_sixteenth_unit {
    use super::*;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[tokio::test]
    async fn offline_user_role_list_filters_and_validation() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/open-apis/hire/v1/user_roles"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0, "msg": "success", "data": { "items": [], "has_more": false }
            })))
            .mount(&server)
            .await;
        let config = Config::builder()
            .app_id("ci_app_id")
            .app_secret("ci_app_secret")
            .base_url(server.uri())
            .enable_token_cache(false)
            .build();
        ListRequest::new(config)
            .page_token("tok")
            .page_size(10)
            .user_id("ou_1")
            .role_id("role_1")
            .update_start_time("1")
            .update_end_time("2")
            .user_id_type("open_id")
            .execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
            .expect("list options");
        let blank = Config::builder().app_id("a").app_secret("b").build();
        assert!(
            ListRequest::new(blank.clone())
                .page_size(0)
                .execute()
                .await
                .is_err()
        );
        assert!(
            ListRequest::new(blank)
                .page_size(101)
                .execute()
                .await
                .is_err()
        );
        assert_eq!(ListResponse::data_format(), ResponseFormat::Data);
    }
}
