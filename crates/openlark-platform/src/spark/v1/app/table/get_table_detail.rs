//! 获取数据表详细信息
//!
//! docPath:

use openlark_core::{
    SDKResult, api::ApiRequest, config::Config, http::Transport, req_option::RequestOption,
    validate_required,
};
use std::sync::Arc;

/// 获取数据表详细信息请求。
#[derive(Debug, Clone)]
pub struct AppTableGetTableDetailRequest {
    config: Arc<Config>,
    app_id: String,
    table_name: String,
}

impl AppTableGetTableDetailRequest {
    /// 创建请求。
    pub fn new(config: Arc<Config>) -> Self {
        Self {
            config,
            app_id: String::new(),
            table_name: String::new(),
        }
    }

    /// 设置路径参数 `app_id`。
    pub fn app_id(mut self, app_id: impl Into<String>) -> Self {
        self.app_id = app_id.into();
        self
    }

    /// 设置路径参数 `table_name`。
    pub fn table_name(mut self, table_name: impl Into<String>) -> Self {
        self.table_name = table_name.into();
        self
    }

    /// 执行请求。
    pub async fn execute(self) -> SDKResult<serde_json::Value> {
        self.execute_with_options(RequestOption::default()).await
    }

    /// 使用指定请求选项执行请求。
    pub async fn execute_with_options(self, option: RequestOption) -> SDKResult<serde_json::Value> {
        validate_required!(self.app_id, "app_id 不能为空");
        validate_required!(self.table_name, "table_name 不能为空");
        let path = format!(
            "/open-apis/spark/v1/apps/{}/tables/{}",
            self.app_id, self.table_name
        );
        let req: ApiRequest<serde_json::Value> = ApiRequest::get(path);
        Transport::request_typed(req, &self.config, Some(option), "获取数据表详细信息").await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builder_initializes() {
        let config = Arc::new(Config::default());
        let _request = AppTableGetTableDetailRequest::new(config);
    }
}

#[cfg(test)]
mod offline_thirty_fifth_unit {
    use super::*;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[tokio::test]
    async fn offline_table_detail() {
        let config = Arc::new(Config::builder().app_id("ci").app_secret("ci").build());
        assert!(
            AppTableGetTableDetailRequest::new(config.clone())
                .execute()
                .await
                .is_err()
        );
        assert!(
            AppTableGetTableDetailRequest::new(config)
                .app_id("app1")
                .execute()
                .await
                .is_err()
        );
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/open-apis/spark/v1/apps/app1/tables/t1"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0, "msg": "success", "data": { "name": "t1" }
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
        AppTableGetTableDetailRequest::new(config.clone())
            .app_id("app1")
            .table_name("t1")
            .execute()
            .await
            .expect("detail");
        AppTableGetTableDetailRequest::new(config)
            .app_id("app1")
            .table_name("t1")
            .execute_with_options(RequestOption::default())
            .await
            .expect("options");
    }
}
