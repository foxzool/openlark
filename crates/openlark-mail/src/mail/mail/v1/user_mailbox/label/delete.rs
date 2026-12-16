//! 删除标签
//!
//! docPath:

use openlark_core::{
    SDKResult, api::ApiRequest, config::Config, http::Transport, req_option::RequestOption,
    validate_required,
};
use std::sync::Arc;

/// 删除标签请求。
#[derive(Debug, Clone)]
pub struct UserMailboxLabelDeleteRequest {
    config: Arc<Config>,
    user_mailbox_id: String,
    label_id: String,
}

impl UserMailboxLabelDeleteRequest {
    /// 创建请求。
    pub fn new(config: Arc<Config>) -> Self {
        Self {
            config,
            user_mailbox_id: String::new(),
            label_id: String::new(),
        }
    }

    /// 设置路径参数 `user_mailbox_id`。
    pub fn user_mailbox_id(mut self, user_mailbox_id: impl Into<String>) -> Self {
        self.user_mailbox_id = user_mailbox_id.into();
        self
    }

    /// 设置路径参数 `label_id`。
    pub fn label_id(mut self, label_id: impl Into<String>) -> Self {
        self.label_id = label_id.into();
        self
    }

    /// 执行请求。
    pub async fn execute(self) -> SDKResult<serde_json::Value> {
        self.execute_with_options(RequestOption::default()).await
    }

    /// 使用指定请求选项执行请求。
    pub async fn execute_with_options(self, option: RequestOption) -> SDKResult<serde_json::Value> {
        validate_required!(self.user_mailbox_id, "user_mailbox_id 不能为空");
        validate_required!(self.label_id, "label_id 不能为空");
        let path = format!(
            "/open-apis/mail/v1/user_mailboxes/{}/labels/{}",
            self.user_mailbox_id, self.label_id
        );
        let req: ApiRequest<serde_json::Value> = ApiRequest::delete(path);
        Transport::request_typed(req, &self.config, Some(option), "删除标签").await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builder_initializes() {
        let config = Arc::new(Config::default());
        let _request = UserMailboxLabelDeleteRequest::new(config);
    }
}

#[cfg(test)]
mod offline_thirty_fourth_unit {
    use super::*;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[tokio::test]
    async fn offline_label_delete() {
        let config = Arc::new(Config::builder().app_id("ci").app_secret("ci").build());
        assert!(
            UserMailboxLabelDeleteRequest::new(config.clone())
                .execute()
                .await
                .is_err()
        );
        assert!(
            UserMailboxLabelDeleteRequest::new(config)
                .user_mailbox_id("mb1")
                .execute()
                .await
                .is_err()
        );
        let server = MockServer::start().await;
        Mock::given(method("DELETE"))
            .and(path("/open-apis/mail/v1/user_mailboxes/mb1/labels/l1"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0, "msg": "success", "data": {}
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
        UserMailboxLabelDeleteRequest::new(config.clone())
            .user_mailbox_id("mb1")
            .label_id("l1")
            .execute()
            .await
            .expect("delete");
        UserMailboxLabelDeleteRequest::new(config)
            .user_mailbox_id("mb1")
            .label_id("l1")
            .execute_with_options(RequestOption::default())
            .await
            .expect("options");
    }
}
