//! 取消订阅纪要变更事件
//!
//! docPath: <https://open.feishu.cn/document/server-docs/docs/vc-v1/notes/unsubscription>

use openlark_core::{
    SDKResult, api::ApiRequest, config::Config, http::Transport, req_option::RequestOption,
};

use crate::common::{api_endpoints::VcApiV1, api_utils::serialize_params};

/// 取消订阅纪要变更事件请求。
pub struct UnsubscribeNoteRequest {
    config: Config,
}

impl UnsubscribeNoteRequest {
    /// 创建新的请求构建器。
    pub fn new(config: Config) -> Self {
        Self { config }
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
        if body.is_null() {
            return Err(openlark_core::error::validation_error(
                "body",
                "请求体不能为空",
            ));
        }

        let req: ApiRequest<serde_json::Value> =
            ApiRequest::post(VcApiV1::NoteUnsubscription.to_url())
                .body(serialize_params(&body, "取消订阅纪要变更事件")?);
        Transport::request_typed(req, &self.config, Some(option), "取消订阅纪要变更事件").await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn note_unsubscription_rejects_null_body() {
        let err = UnsubscribeNoteRequest::new(Config::default())
            .execute(serde_json::Value::Null)
            .await
            .expect_err("空请求体必须失败");

        assert!(err.to_string().contains("请求体不能为空"));
    }
}

#[cfg(test)]
mod offline_sixty_fifth_unit {
    use super::*;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    fn cfg(base: &str) -> Config {
        Config::builder()
            .app_id("ci")
            .app_secret("ci")
            .base_url(base)
            .enable_token_cache(false)
            .build()
    }

    #[tokio::test]
    async fn unit65_note_unsubscription_returns_decoded_body() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/open-apis/vc/v1/notes/unsubscription"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0,
                "msg": "success",
                "data": { "unsubscribed": true }
            })))
            .mount(&server)
            .await;
        let body = serde_json::json!({ "note_id": "n1" });
        let resp = UnsubscribeNoteRequest::new(cfg(&server.uri()))
            .execute(body.clone())
            .await
            .expect("unsubscribe");
        assert_eq!(resp["unsubscribed"], serde_json::json!(true));
        let again = UnsubscribeNoteRequest::new(cfg(&server.uri()))
            .execute_with_options(body, RequestOption::default())
            .await
            .expect("unsubscribe options");
        assert_eq!(again["unsubscribed"], serde_json::json!(true));
    }
}
