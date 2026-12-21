//! 更新邮件模板
//!
//! docPath:

use openlark_core::{
    SDKResult, api::ApiRequest, config::Config, http::Transport, req_option::RequestOption,
    validate_required,
};
use std::sync::Arc;

/// 更新邮件模板请求。
#[derive(Debug, Clone)]
pub struct UserMailboxTemplateUpdateRequest {
    config: Arc<Config>,
    user_mailbox_id: String,
    template_id: String,
}

impl UserMailboxTemplateUpdateRequest {
    /// 创建请求。
    pub fn new(config: Arc<Config>) -> Self {
        Self {
            config,
            user_mailbox_id: String::new(),
            template_id: String::new(),
        }
    }

    /// 设置路径参数 `user_mailbox_id`。
    pub fn user_mailbox_id(mut self, user_mailbox_id: impl Into<String>) -> Self {
        self.user_mailbox_id = user_mailbox_id.into();
        self
    }

    /// 设置路径参数 `template_id`。
    pub fn template_id(mut self, template_id: impl Into<String>) -> Self {
        self.template_id = template_id.into();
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
        validate_required!(self.template_id, "template_id 不能为空");
        let path = format!(
            "/open-apis/mail/v1/user_mailboxes/{}/templates/{}",
            self.user_mailbox_id, self.template_id
        );
        let req: ApiRequest<serde_json::Value> = ApiRequest::put(path).body(body);
        Transport::request_typed(req, &self.config, Some(option), "更新邮件模板").await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builder_initializes() {
        let config = Arc::new(Config::default());
        let _request = UserMailboxTemplateUpdateRequest::new(config);
    }
}

#[cfg(test)]
mod offline_twenty_second_unit {
    use super::*;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[tokio::test]
    async fn offline_user_mailbox_template_update() {
        let config = Arc::new(
            Config::builder()
                .app_id("ci_app_id")
                .app_secret("ci_app_secret")
                .build(),
        );
        assert!(
            UserMailboxTemplateUpdateRequest::new(config.clone())
                .execute(serde_json::json!({}))
                .await
                .is_err()
        );
        assert!(
            UserMailboxTemplateUpdateRequest::new(config)
                .user_mailbox_id("mb_1")
                .execute(serde_json::json!({}))
                .await
                .is_err()
        );

        let server = MockServer::start().await;
        Mock::given(method("PUT"))
            .and(path(
                "/open-apis/mail/v1/user_mailboxes/mb_1/templates/tpl_1",
            ))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0, "msg": "success", "data": {}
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
        UserMailboxTemplateUpdateRequest::new(config.clone())
            .user_mailbox_id("mb_1")
            .template_id("tpl_1")
            .execute(serde_json::json!({ "name": "tpl" }))
            .await
            .expect("update");
        UserMailboxTemplateUpdateRequest::new(config)
            .user_mailbox_id("mb_1")
            .template_id("tpl_1")
            .execute_with_options(serde_json::json!({}), RequestOption::default())
            .await
            .expect("update options");
    }
}
