//! 创建邮件模板
//!
//! docPath:

use openlark_core::{
    SDKResult, api::ApiRequest, config::Config, http::Transport, req_option::RequestOption,
    validate_required,
};
use std::sync::Arc;

/// 创建邮件模板请求。
#[derive(Debug, Clone)]
pub struct UserMailboxTemplateCreateRequest {
    config: Arc<Config>,
    user_mailbox_id: String,
}

impl UserMailboxTemplateCreateRequest {
    /// 创建请求。
    pub fn new(config: Arc<Config>) -> Self {
        Self {
            config,
            user_mailbox_id: String::new(),
        }
    }

    /// 设置路径参数 `user_mailbox_id`。
    pub fn user_mailbox_id(mut self, user_mailbox_id: impl Into<String>) -> Self {
        self.user_mailbox_id = user_mailbox_id.into();
        self
    }

    /// 执行请求。
    pub async fn execute(self, body: serde_json::Value) -> SDKResult<serde_json::Value> {
        self.execute_with_options(body, RequestOption::default())
            .await
    }

    /// 使用指定请求选项执行请求。
    pub async fn execute_with_options(
        self,
        body: serde_json::Value,
        option: RequestOption,
    ) -> SDKResult<serde_json::Value> {
        validate_required!(self.user_mailbox_id, "user_mailbox_id 不能为空");
        let path = format!(
            "/open-apis/mail/v1/user_mailboxes/{}/templates",
            self.user_mailbox_id
        );
        let req: ApiRequest<serde_json::Value> = ApiRequest::post(path).body(body);
        Transport::request_typed(req, &self.config, Some(option), "创建邮件模板").await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builder_initializes() {
        let config = Arc::new(Config::default());
        let _request = UserMailboxTemplateCreateRequest::new(config);
    }
}

#[cfg(test)]
mod offline_thirty_fourth_unit {
    use super::*;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[tokio::test]
    async fn offline_template_create() {
        let config = Arc::new(Config::builder().app_id("ci").app_secret("ci").build());
        assert!(
            UserMailboxTemplateCreateRequest::new(config)
                .execute(serde_json::json!({}))
                .await
                .is_err()
        );
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/open-apis/mail/v1/user_mailboxes/mb1/templates"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0, "msg": "success", "data": { "template_id": "t1" }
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
        let body = serde_json::json!({ "name": "模板" });
        UserMailboxTemplateCreateRequest::new(config.clone())
            .user_mailbox_id("mb1")
            .execute(body.clone())
            .await
            .expect("create");
        UserMailboxTemplateCreateRequest::new(config)
            .user_mailbox_id("mb1")
            .execute_with_options(body, RequestOption::default())
            .await
            .expect("options");
    }
}
