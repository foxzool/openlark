//! 将 Exchange 账户绑定到飞书账户
//!
//! docPath: <https://open.feishu.cn/document/server-docs/calendar-v4/exchange_binding/create>

use openlark_core::{
    SDKResult, api::ApiRequest, config::Config, http::Transport, req_option::RequestOption,
};

use super::models::{CreateExchangeBindingRequestBody, CreateExchangeBindingResponse};
use crate::{common::api_endpoints::CalendarApiV4, common::api_utils::serialize_params};

/// 将 Exchange 账户绑定到飞书账户请求
pub struct CreateExchangeBindingRequest {
    config: Config,
}

impl CreateExchangeBindingRequest {
    /// 创建新的请求构建器。
    pub fn new(config: Config) -> Self {
        Self { config }
    }

    /// 执行请求
    ///
    /// 说明：该接口请求体字段较多，建议直接按文档构造 JSON 传入。
    ///
    /// docPath: <https://open.feishu.cn/document/server-docs/calendar-v4/exchange_binding/create>
    pub async fn execute(
        self,
        body: CreateExchangeBindingRequestBody,
    ) -> SDKResult<CreateExchangeBindingResponse> {
        self.execute_with_options(body, RequestOption::default())
            .await
    }
    /// 使用指定请求选项执行请求。
    pub async fn execute_with_options(
        self,
        body: CreateExchangeBindingRequestBody,
        option: RequestOption,
    ) -> SDKResult<CreateExchangeBindingResponse> {
        let api_endpoint = CalendarApiV4::ExchangeBindingCreate;
        let req: ApiRequest<CreateExchangeBindingResponse> =
            ApiRequest::post(api_endpoint.to_url())
                .body(serialize_params(&body, "将 Exchange 账户绑定到飞书账户")?);

        Transport::request_typed(
            req,
            &self.config,
            Some(option),
            "将 Exchange 账户绑定到飞书账户",
        )
        .await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_builder_basic() {
        let config = openlark_core::config::Config::builder()
            .app_id("test_app")
            .app_secret("test_secret")
            .build();
        let request = CreateExchangeBindingRequest::new(config.clone());
        let _ = request;
    }
}

#[cfg(test)]
mod offline_thirtieth_unit {
    use super::*;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[tokio::test]
    async fn offline_exchange_binding_create() {
        let body = CreateExchangeBindingRequestBody {
            user_id: "u1".into(),
            exchange_account: "a@example.com".into(),
            exchange_server_url: None,
            exchange_password: None,
            sync_setting: None,
        };
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/open-apis/calendar/v4/exchange_bindings"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0, "msg": "success", "data": { "exchange_binding_id": "b1" }
            })))
            .mount(&server)
            .await;
        let config = Config::builder()
            .app_id("ci")
            .app_secret("ci")
            .base_url(server.uri())
            .enable_token_cache(false)
            .build();
        CreateExchangeBindingRequest::new(config.clone())
            .execute(body.clone())
            .await
            .expect("create");
        CreateExchangeBindingRequest::new(config)
            .execute_with_options(body, RequestOption::default())
            .await
            .expect("options");
    }
}
