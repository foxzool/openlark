//! 创建邮件组权限成员
//! docPath: <https://open.feishu.cn/document/server-docs/mail-v1/mail-group/mailgroup-permission_member/create>

use crate::common::api_utils::serialize_params;
use openlark_core::{
    SDKResult,
    api::{ApiRequest, ApiResponseTrait, ResponseFormat},
    config::Config,
    http::Transport,
    req_option::RequestOption,
    validate_required,
};
use serde::{Deserialize, Serialize};
use std::sync::Arc;

/// Create Mail Group Permission Member Request。
#[derive(Debug, Clone)]
pub struct CreateMailGroupPermissionMemberRequest {
    config: Arc<Config>,
    mailgroup_id: String,
    body: CreateMailGroupPermissionMemberBody,
}

/// Create Mail Group Permission Member Body。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CreateMailGroupPermissionMemberBody {
    /// 租户内用户的唯一标识（当成员类型是 USER 时有值）。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_id: Option<String>,
    /// 租户内部门的唯一标识（当成员类型是 DEPARTMENT 时有值）。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub department_id: Option<String>,
    /// 成员邮箱地址（当成员类型是 MAIL_GROUP/PUBLIC_MAILBOX 时有值）。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
    /// 成员类型（USER/DEPARTMENT/MAIL_GROUP/PUBLIC_MAILBOX）。
    #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
    pub member_type: Option<String>,
}

/// Create Mail Group Permission Member Response。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateMailGroupPermissionMemberResponse {
    /// 响应数据。
    pub data: Option<PermissionMemberData>,
}

impl ApiResponseTrait for CreateMailGroupPermissionMemberResponse {
    fn data_format() -> ResponseFormat {
        ResponseFormat::Data
    }
}

/// Permission Member Data。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PermissionMemberData {
    /// 权限成员 ID。
    pub permission_member_id: String,
}

impl CreateMailGroupPermissionMemberRequest {
    /// 创建新的实例。
    pub fn new(config: Arc<Config>, mailgroup_id: impl Into<String>) -> Self {
        Self {
            config,
            mailgroup_id: mailgroup_id.into(),
            body: CreateMailGroupPermissionMemberBody::default(),
        }
    }

    /// user id。
    pub fn user_id(mut self, user_id: impl Into<String>) -> Self {
        self.body.user_id = Some(user_id.into());
        self
    }

    /// department id。
    pub fn department_id(mut self, department_id: impl Into<String>) -> Self {
        self.body.department_id = Some(department_id.into());
        self
    }

    /// email。
    pub fn email(mut self, email: impl Into<String>) -> Self {
        self.body.email = Some(email.into());
        self
    }

    /// member type（USER/DEPARTMENT/MAIL_GROUP/PUBLIC_MAILBOX）。
    pub fn member_type(mut self, member_type: impl Into<String>) -> Self {
        self.body.member_type = Some(member_type.into());
        self
    }

    /// 执行请求。
    pub async fn execute(self) -> SDKResult<CreateMailGroupPermissionMemberResponse> {
        self.execute_with_options(RequestOption::default()).await
    }

    /// 使用指定请求选项执行请求。
    pub async fn execute_with_options(
        self,
        option: RequestOption,
    ) -> SDKResult<CreateMailGroupPermissionMemberResponse> {
        validate_required!(self.mailgroup_id, "mailgroup_id 不能为空");
        let path = format!(
            "/open-apis/mail/v1/mailgroups/{}/permission_members",
            self.mailgroup_id
        );
        let req: ApiRequest<CreateMailGroupPermissionMemberResponse> =
            ApiRequest::post(&path).body(serialize_params(&self.body, "请求")?);

        Transport::request_typed(req, &self.config, Some(option), "创建邮件组权限成员").await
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
        let request =
            CreateMailGroupPermissionMemberRequest::new(arc_config.clone(), "test".to_string())
                .user_id("ou_123")
                .member_type("USER");
        assert_eq!(request.body.user_id.as_deref(), Some("ou_123"));
        assert_eq!(request.body.member_type.as_deref(), Some("USER"));
        // wire format：member_type 序列化为官方字段名 type
        let value = serde_json::to_value(&request.body).expect("序列化 body");
        assert_eq!(
            value,
            serde_json::json!({ "user_id": "ou_123", "type": "USER" })
        );
    }
}

#[cfg(test)]
mod offline_twenty_second_unit {
    use super::*;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[tokio::test]
    async fn offline_mailgroup_permission_member_create() {
        let config = Arc::new(
            Config::builder()
                .app_id("ci_app_id")
                .app_secret("ci_app_secret")
                .build(),
        );
        assert!(
            CreateMailGroupPermissionMemberRequest::new(config, "")
                .execute()
                .await
                .is_err()
        );

        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path(
                "/open-apis/mail/v1/mailgroups/mg_1/permission_members",
            ))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0, "msg": "success",
                "data": { "data": { "permission_member_id": "pm_1" } }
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
        CreateMailGroupPermissionMemberRequest::new(config.clone(), "mg_1")
            .user_id("ou_1")
            .department_id("od_1")
            .email("a@example.com")
            .member_type("USER")
            .execute()
            .await
            .expect("create");
        CreateMailGroupPermissionMemberRequest::new(config, "mg_1")
            .execute_with_options(RequestOption::default())
            .await
            .expect("create options");
        assert_eq!(
            CreateMailGroupPermissionMemberResponse::data_format(),
            ResponseFormat::Data
        );
    }
}
