//! 列出邮箱文件夹

use openlark_core::{
    SDKResult,
    api::{ApiRequest, ApiResponseTrait, ResponseFormat},
    config::Config,
    http::Transport,
    req_option::RequestOption,
};
use serde::{Deserialize, Serialize};
use std::sync::Arc;

/// List Mailbox Folder Request。
#[derive(Debug, Clone)]
pub struct ListMailboxFolderRequest {
    config: Arc<Config>,
    user_mailbox_id: String,
}

/// List Mailbox Folder Response。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ListMailboxFolderResponse {
    /// 响应数据。
    pub data: Option<serde_json::Value>,
}

impl ApiResponseTrait for ListMailboxFolderResponse {
    fn data_format() -> ResponseFormat {
        ResponseFormat::Data
    }
}

impl ListMailboxFolderRequest {
    /// 创建新的实例。
    pub fn new(config: Arc<Config>, user_mailbox_id: impl Into<String>) -> Self {
        Self {
            config,
            user_mailbox_id: user_mailbox_id.into(),
        }
    }

    /// 执行请求。
    pub async fn execute(self) -> SDKResult<ListMailboxFolderResponse> {
        self.execute_with_options(RequestOption::default()).await
    }

    /// 使用指定请求选项执行请求。
    pub async fn execute_with_options(
        self,
        option: RequestOption,
    ) -> SDKResult<ListMailboxFolderResponse> {
        let path = format!(
            "/open-apis/mail/v1/user_mailboxes/{}/folders",
            self.user_mailbox_id
        );
        let req: ApiRequest<ListMailboxFolderResponse> = ApiRequest::get(&path);

        Transport::request_typed(req, &self.config, Some(option), "列出邮箱文件夹").await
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
        let request = ListMailboxFolderRequest::new(arc_config.clone(), "test".to_string());
        let _ = request;
    }
}

#[cfg(test)]
mod offline_thirty_ninth_unit {
    use super::*;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[tokio::test]
    async fn offline_mailbox_folder_list() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/open-apis/mail/v1/user_mailboxes/umb1/folders"))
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
        ListMailboxFolderRequest::new(config.clone(), "umb1")
            .execute()
            .await
            .expect("list");
        ListMailboxFolderRequest::new(config, "umb1")
            .execute_with_options(RequestOption::default())
            .await
            .expect("options");
        assert_eq!(
            ListMailboxFolderResponse::data_format(),
            ResponseFormat::Data
        );
    }
}
