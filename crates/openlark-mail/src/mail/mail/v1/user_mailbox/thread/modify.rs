//! 修改邮件会话
//!
//! docPath:

use openlark_core::{
    SDKResult, api::ApiRequest, config::Config, http::Transport, req_option::RequestOption,
    validate_required,
};
use std::sync::Arc;

/// 修改邮件会话请求。
#[derive(Debug, Clone)]
pub struct UserMailboxThreadModifyRequest {
    config: Arc<Config>,
    user_mailbox_id: String,
    thread_id: String,
}

impl UserMailboxThreadModifyRequest {
    /// 创建请求。
    pub fn new(config: Arc<Config>) -> Self {
        Self {
            config,
            user_mailbox_id: String::new(),
            thread_id: String::new(),
        }
    }

    /// 设置路径参数 `user_mailbox_id`。
    pub fn user_mailbox_id(mut self, user_mailbox_id: impl Into<String>) -> Self {
        self.user_mailbox_id = user_mailbox_id.into();
        self
    }

    /// 设置路径参数 `thread_id`。
    pub fn thread_id(mut self, thread_id: impl Into<String>) -> Self {
        self.thread_id = thread_id.into();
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
        validate_required!(self.thread_id, "thread_id 不能为空");
        let path = format!(
            "/open-apis/mail/v1/user_mailboxes/{}/threads/{}/modify",
            self.user_mailbox_id, self.thread_id
        );
        let req: ApiRequest<serde_json::Value> = ApiRequest::post(path).body(body);
        Transport::request_typed(req, &self.config, Some(option), "修改邮件会话").await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builder_initializes() {
        let config = Arc::new(Config::default());
        let _request = UserMailboxThreadModifyRequest::new(config);
    }
}

#[cfg(test)]
mod offline_twenty_second_unit {
    use super::*;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[tokio::test]
    async fn offline_user_mailbox_thread_modify() {
        let config = Arc::new(
            Config::builder()
                .app_id("ci_app_id")
                .app_secret("ci_app_secret")
                .build(),
        );
        assert!(
            UserMailboxThreadModifyRequest::new(config.clone())
                .execute(serde_json::json!({}))
                .await
                .is_err()
        );
        assert!(
            UserMailboxThreadModifyRequest::new(config)
                .user_mailbox_id("mb_1")
                .execute(serde_json::json!({}))
                .await
                .is_err()
        );

        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path(
                "/open-apis/mail/v1/user_mailboxes/mb_1/threads/th_1/modify",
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
        UserMailboxThreadModifyRequest::new(config.clone())
            .user_mailbox_id("mb_1")
            .thread_id("th_1")
            .execute(serde_json::json!({ "add_label_ids": ["l1"] }))
            .await
            .expect("modify");
        UserMailboxThreadModifyRequest::new(config)
            .user_mailbox_id("mb_1")
            .thread_id("th_1")
            .execute_with_options(serde_json::json!({}), RequestOption::default())
            .await
            .expect("modify options");
    }
}
