//! 新增人员自定义组织变更记录
//!
//! docPath: <https://open.feishu.cn/document/corehr-v1/employee/employee-custom_org/create_emp_custom_org>

use openlark_core::{
    SDKResult, api::ApiRequest, config::Config, http::Transport, req_option::RequestOption,
};
use std::sync::Arc;

/// 新增人员自定义组织变更记录请求。
#[derive(Debug, Clone)]
pub struct EmployeeCustomOrgCreateEmpCustomOrgRequest {
    config: Arc<Config>,
}

impl EmployeeCustomOrgCreateEmpCustomOrgRequest {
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
        let path = "/open-apis/corehr/v2/custom_org/create_emp_custom_org".to_string();
        let req: ApiRequest<serde_json::Value> = ApiRequest::post(path).body(body);
        Transport::request_typed(
            req,
            &self.config,
            Some(option),
            "新增人员自定义组织变更记录",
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
        let _request = EmployeeCustomOrgCreateEmpCustomOrgRequest::new(config);
    }
}

#[cfg(test)]
mod offline_thirty_fourth_unit {
    use super::*;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[tokio::test]
    async fn offline_custom_org_create() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path(
                "/open-apis/corehr/v2/custom_org/create_emp_custom_org",
            ))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0, "msg": "success", "data": { "ok": true }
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
        let body = serde_json::json!({ "employment_id": "e1" });
        EmployeeCustomOrgCreateEmpCustomOrgRequest::new(config.clone())
            .execute(body.clone())
            .await
            .expect("create");
        EmployeeCustomOrgCreateEmpCustomOrgRequest::new(config)
            .execute_with_options(body, RequestOption::default())
            .await
            .expect("options");
    }
}
