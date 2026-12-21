//! 批量获取邮件组权限成员
//! docPath: <https://open.feishu.cn/document/server-docs/mail-v1/mail-group/mailgroup/list>

use openlark_core::{
    SDKResult,
    api::{ApiRequest, ApiResponseTrait, ResponseFormat},
    config::Config,
    http::Transport,
    req_option::RequestOption,
};
use serde::{Deserialize, Serialize};
use std::sync::Arc;

/// List Mail Group Permission Member Request。
#[derive(Debug, Clone)]
pub struct ListMailGroupPermissionMemberRequest {
    config: Arc<Config>,
    mailgroup_id: String,
}

/// List Mail Group Permission Member Response。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ListMailGroupPermissionMemberResponse {
    /// 响应数据。
    pub data: Option<serde_json::Value>,
}

impl ApiResponseTrait for ListMailGroupPermissionMemberResponse {
    fn data_format() -> ResponseFormat {
        ResponseFormat::Data
    }
}

impl ListMailGroupPermissionMemberRequest {
    /// 创建新的实例。
    pub fn new(config: Arc<Config>, mailgroup_id: impl Into<String>) -> Self {
        Self {
            config,
            mailgroup_id: mailgroup_id.into(),
        }
    }

    /// 执行请求。
    pub async fn execute(self) -> SDKResult<ListMailGroupPermissionMemberResponse> {
        self.execute_with_options(RequestOption::default()).await
    }

    /// 使用指定请求选项执行请求。
    pub async fn execute_with_options(
        self,
        option: RequestOption,
    ) -> SDKResult<ListMailGroupPermissionMemberResponse> {
        let path = format!(
            "/open-apis/mail/v1/mailgroups/{}/permission_members",
            self.mailgroup_id
        );
        let req: ApiRequest<ListMailGroupPermissionMemberResponse> = ApiRequest::get(&path);

        Transport::request_typed(req, &self.config, Some(option), "批量获取邮件组权限成员").await
    }
}

#[cfg(test)]
#[allow(unused_imports)]
mod tests {
    use super::*;

    use std::sync::Arc;

    #[test]
    fn test_builder_basic() {
        let arc_config = Arc::new(
            openlark_core::config::Config::builder()
                .app_id("test_app")
                .app_secret("test_secret")
                .build(),
        );
        let _config = openlark_core::config::Config::builder()
            .app_id("test_app")
            .app_secret("test_secret")
            .build();
        let request =
            ListMailGroupPermissionMemberRequest::new(arc_config.clone(), "test".to_string());
        let _ = request;
    }
}

#[cfg(test)]
mod offline_thirty_ninth_unit {
    use super::*;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[tokio::test]
    async fn offline_mailgroup_permission_member_list() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/open-apis/mail/v1/mailgroups/mg1/permission_members"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0, "msg": "success", "data": { "data": {} }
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
        ListMailGroupPermissionMemberRequest::new(config.clone(), "mg1")
            .execute()
            .await
            .expect("list");
        ListMailGroupPermissionMemberRequest::new(config, "mg1")
            .execute_with_options(RequestOption::default())
            .await
            .expect("options");
        assert_eq!(
            ListMailGroupPermissionMemberResponse::data_format(),
            ResponseFormat::Data
        );
    }
}
