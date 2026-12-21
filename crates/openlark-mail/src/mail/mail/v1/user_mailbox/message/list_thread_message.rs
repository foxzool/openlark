//! 查询会话下邮件信息
//!
//! docPath:

use openlark_core::{
    SDKResult, api::ApiRequest, config::Config, http::Transport, req_option::RequestOption,
    validate_required,
};
use std::sync::Arc;

/// 查询会话下邮件信息请求。
#[derive(Debug, Clone)]
pub struct UserMailboxMessageListThreadMessageRequest {
    config: Arc<Config>,
    user_mailbox_id: String,
    thread_id: String,
}

impl UserMailboxMessageListThreadMessageRequest {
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
    pub async fn execute(self) -> SDKResult<serde_json::Value> {
        self.execute_with_options(RequestOption::default()).await
    }

    /// 使用指定请求选项执行请求。
    pub async fn execute_with_options(self, option: RequestOption) -> SDKResult<serde_json::Value> {
        validate_required!(self.user_mailbox_id, "user_mailbox_id 不能为空");
        validate_required!(self.thread_id, "thread_id 不能为空");
        let path = format!(
            "/open-apis/mail/v1/user_mailboxes/{}/threads/{}/messages",
            self.user_mailbox_id, self.thread_id
        );
        let req: ApiRequest<serde_json::Value> = ApiRequest::get(path);
        Transport::request_typed(req, &self.config, Some(option), "查询会话下邮件信息").await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builder_initializes() {
        let config = Arc::new(Config::default());
        let _request = UserMailboxMessageListThreadMessageRequest::new(config);
    }
}

#[cfg(test)]
mod offline_twenty_fourth_unit {
    use super::*;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[tokio::test]
    async fn offline_list_thread_message() {
        let config = Arc::new(Config::builder().app_id("ci").app_secret("ci").build());
        assert!(
            UserMailboxMessageListThreadMessageRequest::new(config.clone())
                .execute()
                .await
                .is_err()
        );
        assert!(
            UserMailboxMessageListThreadMessageRequest::new(config)
                .user_mailbox_id("mb_1")
                .execute()
                .await
                .is_err()
        );
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path(
                "/open-apis/mail/v1/user_mailboxes/mb_1/threads/th_1/messages",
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
        UserMailboxMessageListThreadMessageRequest::new(config.clone())
            .user_mailbox_id("mb_1")
            .thread_id("th_1")
            .execute()
            .await
            .expect("list");
        UserMailboxMessageListThreadMessageRequest::new(config)
            .user_mailbox_id("mb_1")
            .thread_id("th_1")
            .execute_with_options(RequestOption::default())
            .await
            .expect("list options");
    }
}
