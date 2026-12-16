//! 查询指定生效日期的成本中心架构树
//!
//! docPath:

use openlark_core::{
    SDKResult, api::ApiRequest, config::Config, http::Transport, req_option::RequestOption,
};
use std::sync::Arc;

/// 查询指定生效日期的成本中心架构树请求。
#[derive(Debug, Clone)]
pub struct CostCenterTreeRequest {
    config: Arc<Config>,
}

impl CostCenterTreeRequest {
    /// 创建请求。
    pub fn new(config: Arc<Config>) -> Self {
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
        let path = "/open-apis/corehr/v2/cost_centers/tree".to_string();
        let req: ApiRequest<serde_json::Value> = ApiRequest::post(path).body(body);
        Transport::request_typed(
            req,
            &self.config,
            Some(option),
            "查询指定生效日期的成本中心架构树",
        )
        .await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builder_initializes() {
        let config = Arc::new(Config::default());
        let _request = CostCenterTreeRequest::new(config);
    }
}

#[cfg(test)]
mod offline_thirty_fourth_unit {
    use super::*;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[tokio::test]
    async fn offline_cost_center_tree() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/open-apis/corehr/v2/cost_centers/tree"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0, "msg": "success", "data": { "items": [] }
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
        let body = serde_json::json!({ "effective_date": "2006-01-02" });
        CostCenterTreeRequest::new(config.clone())
            .execute(body.clone())
            .await
            .expect("tree");
        CostCenterTreeRequest::new(config)
            .execute_with_options(body, RequestOption::default())
            .await
            .expect("options");
    }
}
