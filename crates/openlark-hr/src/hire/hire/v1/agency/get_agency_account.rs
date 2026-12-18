//! 查询猎头供应商下猎头列表
//!
//! docPath: <https://open.feishu.cn/document/server-docs/hire-v1/agency/get_agency_account>

use openlark_core::{
    SDKResult,
    api::{ApiRequest, ApiResponseTrait, ResponseFormat},
    config::Config,
    http::Transport,
};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;

use crate::hire::hire::common_models::AgencyAccountSummary;

/// 查询猎头供应商下猎头列表请求
#[derive(Debug, Clone)]
pub struct GetAgencyAccountRequest {
    /// 配置信息
    config: Config,
    agency_id: String,
    request_body: Option<Value>,
}

impl GetAgencyAccountRequest {
    /// 创建请求
    pub fn new(config: Config) -> Self {
        Self {
            config,
            agency_id: String::new(),
            request_body: None,
        }
    }

    /// 设置 `agency_id`。
    pub fn agency_id(mut self, agency_id: String) -> Self {
        self.agency_id = agency_id;
        self
    }

    /// 设置 `request_body`。
    pub fn request_body(mut self, request_body: Value) -> Self {
        self.request_body = Some(request_body);
        self
    }

    /// 执行请求
    pub async fn execute(self) -> SDKResult<GetAgencyAccountResponse> {
        self.execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
    }

    /// 使用指定请求选项执行请求。
    pub async fn execute_with_options(
        self,
        option: openlark_core::req_option::RequestOption,
    ) -> SDKResult<GetAgencyAccountResponse> {
        let mut request = ApiRequest::<GetAgencyAccountResponse>::post(
            "/open-apis/hire/v1/agencies/get_agency_account",
        );
        if let Some(request_body) = self.request_body {
            request = request.body(request_body);
        }

        Transport::request_typed(
            request,
            &self.config,
            Some(option),
            "查询猎头供应商下猎头列表响应数据为空",
        )
        .await
    }
}

/// 查询猎头供应商下猎头列表响应
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct GetAgencyAccountResponse {
    #[serde(default, alias = "accounts")]
    /// 结果项列表。
    pub items: Vec<AgencyAccountSummary>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 下一页分页标记。
    pub page_token: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 是否还有更多结果。
    pub has_more: Option<bool>,
    #[serde(default, flatten)]
    /// 扩展字段。
    pub extra: HashMap<String, Value>,
}

impl ApiResponseTrait for GetAgencyAccountResponse {
    fn data_format() -> ResponseFormat {
        ResponseFormat::Data
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use wiremock::MockServer;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, ResponseTemplate};

    /// 端到端：POST /open-apis/hire/v1/agencies/get_agency_account
    #[tokio::test]
    async fn test_get_agency_account_returns_data_on_success() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/open-apis/hire/v1/agencies/get_agency_account"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "code": 0, "msg": "success",
                "data": {
                    "items": [
                        {
                            "id": "6995312261554538796",
                            "reason": "这个猎头很不负责",
                            "create_time": "1639992265035",
                            "status": 1,
                            "user_info": {
                                "user_id": "7398623155442682156",
                                "name": { "zh_cn": "张三", "en_us": "Zhangsan" },
                                "email": "2718827211111.com",
                                "mobile": "18790871118"
                            },
                            "role": 1
                        }
                    ],
                    "has_more": false
                }
            })))
            .mount(&server)
            .await;

        let config = Config::builder()
            .app_id("ci_app_id")
            .app_secret("ci_app_secret")
            .base_url(server.uri())
            .enable_token_cache(false)
            .build();

        let resp = GetAgencyAccountRequest::new(config)
            .execute()
            .await
            .expect("请求应成功");
        let item = resp.items.first().expect("应返回 items 列表");
        assert_eq!(item.id.as_deref(), Some("6995312261554538796"));
        assert_eq!(item.role, Some(1));
        // 官方响应体含 user_info 嵌套（agency_account_user：user_id/name/email/mobile）
        let user_info = item.user_info.as_ref().expect("user_info 应反序列化");
        assert_eq!(user_info.user_id.as_deref(), Some("7398623155442682156"));
        assert_eq!(
            user_info.name.as_ref().and_then(|n| n.zh_cn.as_deref()),
            Some("张三")
        );
        assert_eq!(user_info.email.as_deref(), Some("2718827211111.com"));

        let received = server.received_requests().await.unwrap_or_default();
        assert_eq!(received.len(), 1);
    }
}

#[cfg(test)]
mod offline_forty_seventh_unit {
    use super::*;
    use serde_json::json;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    fn cfg(base: impl Into<String>) -> Config {
        Config::builder()
            .app_id("ci_app_id")
            .app_secret("ci_app_secret")
            .base_url(base)
            .enable_token_cache(false)
            .build()
    }

    #[tokio::test]
    async fn agency_request_body_and_agency_id() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/open-apis/hire/v1/agencies/get_agency_account"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "code": 0, "msg": "success", "data": {}
            })))
            .mount(&server)
            .await;
        GetAgencyAccountRequest::new(cfg(server.uri()))
            .agency_id("agency47".into())
            .request_body(json!({ "agency_id": "agency47" }))
            .execute()
            .await
            .ok();
    }
}
