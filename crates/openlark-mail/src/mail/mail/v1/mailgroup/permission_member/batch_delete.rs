//! 批量删除邮件组权限成员

use crate::common::api_utils::serialize_params;
use openlark_core::{
    SDKResult,
    api::{ApiRequest, ApiResponseTrait, ResponseFormat},
    config::Config,
    http::Transport,
    req_option::RequestOption,
    validate_required, validate_required_list,
};
use serde::{Deserialize, Serialize};
use std::sync::Arc;

/// Batch Delete Mail Group Permission Member Request。
#[derive(Debug, Clone)]
pub struct BatchDeleteMailGroupPermissionMemberRequest {
    config: Arc<Config>,
    mailgroup_id: String,
    body: BatchDeleteMailGroupPermissionMemberBody,
}

/// Batch Delete Mail Group Permission Member Body。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct BatchDeleteMailGroupPermissionMemberBody {
    /// 本次调用删除的权限成员 ID 列表（1～200 个）。
    pub permission_member_id_list: Vec<String>,
}

/// Batch Delete Mail Group Permission Member Response。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BatchDeleteMailGroupPermissionMemberResponse {
    /// 响应数据。
    pub data: Option<serde_json::Value>,
}

impl ApiResponseTrait for BatchDeleteMailGroupPermissionMemberResponse {
    fn data_format() -> ResponseFormat {
        ResponseFormat::Data
    }
}

impl BatchDeleteMailGroupPermissionMemberRequest {
    /// 创建新的实例。
    pub fn new(config: Arc<Config>, mailgroup_id: impl Into<String>) -> Self {
        Self {
            config,
            mailgroup_id: mailgroup_id.into(),
            body: BatchDeleteMailGroupPermissionMemberBody::default(),
        }
    }

    /// permission member id list。
    pub fn permission_member_id_list(mut self, ids: Vec<String>) -> Self {
        self.body.permission_member_id_list = ids;
        self
    }

    /// 执行请求。
    pub async fn execute(self) -> SDKResult<BatchDeleteMailGroupPermissionMemberResponse> {
        self.execute_with_options(RequestOption::default()).await
    }

    /// 使用指定请求选项执行请求。
    pub async fn execute_with_options(
        self,
        option: RequestOption,
    ) -> SDKResult<BatchDeleteMailGroupPermissionMemberResponse> {
        validate_required!(self.mailgroup_id.trim(), "mailgroup_id 不能为空");
        validate_required_list!(
            self.body.permission_member_id_list,
            200,
            "permission_member_id_list 不能为空且不能超过 200 个"
        );

        let path = format!(
            "/open-apis/mail/v1/mailgroups/{}/permission_members/batch_delete",
            self.mailgroup_id
        );
        let req: ApiRequest<BatchDeleteMailGroupPermissionMemberResponse> =
            ApiRequest::delete(&path).body(serialize_params(&self.body, "批量删除邮件组权限成员")?);

        Transport::request_typed(req, &self.config, Some(option), "批量删除邮件组权限成员").await
    }
}

#[cfg(test)]
#[allow(unused_imports)]
mod tests {
    use super::*;

    /// 端到端：DELETE .../mailgroups/{}/permission_members/batch_delete → BatchDeleteMailGroupPermissionMemberResponse 解析（双层 data 信封）。
    #[tokio::test]
    async fn test_batch_delete_mail_group_permission_member_returns_data_on_success() {
        use serde_json::json;
        use wiremock::MockServer;
        use wiremock::matchers::{method, path};
        use wiremock::{Mock, ResponseTemplate};

        let server = MockServer::start().await;
        Mock::given(method("DELETE"))
            .and(path(
                "/open-apis/mail/v1/mailgroups/group_001/permission_members/batch_delete",
            ))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "code": 0,
                "msg": "success",
                "data": { "data": {} }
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

        let resp = BatchDeleteMailGroupPermissionMemberRequest::new(config, "group_001")
            .permission_member_id_list(vec!["pm1".to_string()])
            .execute()
            .await
            .expect("批量删除邮件组权限成员应成功");
        assert!(resp.data.is_some());

        let received = server.received_requests().await.unwrap_or_default();
        assert_eq!(received.len(), 1);
        assert_eq!(
            received[0].url.path(),
            "/open-apis/mail/v1/mailgroups/group_001/permission_members/batch_delete"
        );
        let body: serde_json::Value =
            serde_json::from_slice(&received[0].body).expect("请求体应为 JSON");
        assert_eq!(body, json!({ "permission_member_id_list": ["pm1"] }));
    }

    #[tokio::test]
    async fn unit63_over_limit_list_is_rejected() {
        let config = std::sync::Arc::new(
            Config::builder()
                .app_id("ci_app_id")
                .app_secret("ci_app_secret")
                .build(),
        );
        let err = BatchDeleteMailGroupPermissionMemberRequest::new(config, "group_001")
            .permission_member_id_list((0..201).map(|i| format!("pm{i}")).collect())
            .execute()
            .await
            .expect_err("over limit");
        assert!(
            err.to_string().contains("permission_member_id_list"),
            "{err}"
        );
    }
}
