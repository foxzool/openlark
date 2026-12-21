//! Bitable 更新多维表格API
//!
//! docPath: <https://open.feishu.cn/document/server-docs/docs/bitable-v1/app/update>

use openlark_core::{
    SDKResult,
    api::{ApiRequest, ApiResponseTrait, ResponseFormat},
    config::Config,
    http::Transport,
    validate_required,
};
use serde::{Deserialize, Serialize};

use super::AppService;
use super::models::{App, AppSettings, UpdateAppRequest as UpdateAppRequestBody};

/// 更新多维表格请求。
pub struct UpdateAppRequest {
    /// 应用token
    app_token: String,
    /// 应用名称
    name: Option<String>,
    /// 应用图标
    avatar: Option<String>,
    /// 应用设置
    app_settings: Option<AppSettings>,
    /// 配置信息
    config: Config,
}

/// 更新多维表格响应
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct UpdateAppResponse {
    /// 应用信息
    pub app: App,
}

impl ApiResponseTrait for UpdateAppResponse {
    fn data_format() -> ResponseFormat {
        ResponseFormat::Data
    }
}

impl UpdateAppRequest {
    /// 创建新的多维表格更新请求。
    /// 创建更新多维表格请求
    pub fn new(config: Config) -> Self {
        Self {
            app_token: String::new(),
            name: None,
            avatar: None,
            app_settings: None,
            config,
        }
    }

    /// 设置应用token
    pub fn app_token(mut self, app_token: impl Into<String>) -> Self {
        self.app_token = app_token.into();
        self
    }

    /// 设置应用名称
    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = Some(name.into());
        self
    }

    /// 设置应用图标
    pub fn avatar(mut self, avatar: impl Into<String>) -> Self {
        self.avatar = Some(avatar.into());
        self
    }

    /// 设置应用设置
    pub fn app_settings(mut self, app_settings: AppSettings) -> Self {
        self.app_settings = Some(app_settings);
        self
    }

    /// 执行请求。
    pub async fn execute(self) -> SDKResult<UpdateAppResponse> {
        self.execute_with_options(openlark_core::req_option::RequestOption::default())
            .await
    }

    /// 使用指定请求选项执行请求。
    pub async fn execute_with_options(
        self,
        option: openlark_core::req_option::RequestOption,
    ) -> SDKResult<UpdateAppResponse> {
        // 验证必填字段
        validate_required!(self.app_token, "应用令牌不能为空");

        // 🚀 使用新的enum+builder系统生成API端点
        // 替代传统的字符串拼接方式，提供类型安全和IDE自动补全
        use crate::common::api_endpoints::BitableApiV1;
        let api_endpoint = BitableApiV1::AppUpdate(self.app_token.clone());

        // 构建请求体
        let request_body = UpdateAppRequestBody {
            name: self.name.clone(),
            avatar: self.avatar.clone(),
            app_settings: self.app_settings.clone(),
        };

        // #439: method 来自 catalog
        let api_request: ApiRequest<UpdateAppResponse> =
            api_endpoint.to_request::<UpdateAppResponse>().body(
                openlark_core::api::RequestData::Binary(serde_json::to_vec(&request_body)?),
            );

        // 发送请求
        Transport::request_typed(
            api_request,
            &self.config,
            Some(option),
            "Bitable 更新多维表格API",
        )
        .await
    }
}

impl AppService {
    /// 创建更新多维表格请求 builder。
    pub fn update_builder(&self, app_token: impl Into<String>) -> UpdateAppRequest {
        UpdateAppRequest::new(self.config.clone()).app_token(app_token)
    }

    /// 创建更新多维表格请求（带完整参数）
    pub fn update_app(
        &self,
        app_token: impl Into<String>,
        name: Option<impl Into<String>>,
        avatar: Option<impl Into<String>>,
        app_settings: Option<AppSettings>,
    ) -> UpdateAppRequest {
        let mut request = UpdateAppRequest::new(self.config.clone()).app_token(app_token);

        if let Some(name) = name {
            request = request.name(name);
        }

        if let Some(avatar) = avatar {
            request = request.avatar(avatar);
        }

        if let Some(app_settings) = app_settings {
            request = request.app_settings(app_settings);
        }

        request
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use wiremock::MockServer;
    use wiremock::matchers::{header, method, path};
    use wiremock::{Mock, ResponseTemplate};

    /// 端到端：PUT .../apps/{app_token} → UpdateAppResponse。
    #[tokio::test]
    async fn test_update_app_returns_data_on_success() {
        let server = MockServer::start().await;
        Mock::given(method("PUT"))
            .and(path("/open-apis/bitable/v1/apps/app001"))
            .and(header("Authorization", "Bearer test-tenant-token"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "code": 0, "msg": "success", "data": { "app": { "app_token": "app001", "name": "新名称" } }
            })))
            .mount(&server)
            .await;
        let config = Config::builder()
            .app_id("ci_app_id")
            .app_secret("ci_app_secret")
            .base_url(server.uri())
            .enable_token_cache(false)
            .build();
        let option = openlark_core::req_option::RequestOption::builder()
            .tenant_access_token("test-tenant-token")
            .build();
        let response = UpdateAppRequest::new(config)
            .app_token("app001")
            .name("新名称")
            .execute_with_options(option)
            .await
            .expect("更新多维表格应成功");
        assert_eq!(response.app.name, "新名称");
        let received = server.received_requests().await.unwrap_or_default();
        assert_eq!(received.len(), 1);
        assert_eq!(received[0].method, "PUT");
        assert_eq!(received[0].url.path(), "/open-apis/bitable/v1/apps/app001");
        let body: serde_json::Value =
            serde_json::from_slice(&received[0].body).expect("请求体应为 JSON");
        assert_eq!(body["name"], "新名称");
        assert_eq!(
            received[0]
                .headers
                .get("authorization")
                .and_then(|value| value.to_str().ok()),
            Some("Bearer test-tenant-token")
        );
    }
}

#[cfg(test)]
mod offline_twentieth_unit {
    use super::*;
    use crate::base::bitable::v1::app::AppService;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[tokio::test]
    async fn offline_bitable_app_update_execute_and_service() {
        let config = Config::builder()
            .app_id("ci_app_id")
            .app_secret("ci_app_secret")
            .build();
        assert!(UpdateAppRequest::new(config).execute().await.is_err());

        let server = MockServer::start().await;
        Mock::given(method("PUT"))
            .and(path("/open-apis/bitable/v1/apps/app001"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0, "msg": "success",
                "data": { "app": { "app_token": "app001", "name": "新名称" } }
            })))
            .mount(&server)
            .await;
        let config = Config::builder()
            .app_id("ci_app_id")
            .app_secret("ci_app_secret")
            .base_url(server.uri())
            .enable_token_cache(false)
            .build();
        UpdateAppRequest::new(config.clone())
            .app_token("app001")
            .name("新名称")
            .avatar("https://example.com/a.png")
            .app_settings(AppSettings {
                time_zone: Some("Asia/Shanghai".to_string()),
                language: Some("zh".to_string()),
            })
            .execute()
            .await
            .expect("update");
        let service = AppService::new(config);
        let _ = service.update_builder("app001");
        let _ = service.update_app(
            "app001",
            Some("n"),
            Some("a"),
            Some(AppSettings {
                time_zone: None,
                language: None,
            }),
        );
    }
}

#[cfg(test)]
mod unit81_update_app_without_optional_fields {
    use super::*;
    use crate::base::bitable::v1::app::AppService;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[tokio::test]
    async fn unit81_update_app_without_optional_fields() {
        let server = MockServer::start().await;
        Mock::given(method("PUT"))
            .and(path("/open-apis/bitable/v1/apps/app001"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0,
                "msg": "success",
                "data": { "app": { "app_token": "app001", "name": "仅令牌更新" } }
            })))
            .mount(&server)
            .await;
        let config = Config::builder()
            .app_id("ci_app_id")
            .app_secret("ci_app_secret")
            .base_url(server.uri())
            .enable_token_cache(false)
            .build();
        let resp = AppService::new(config)
            .update_app("app001", None::<&str>, None::<&str>, None)
            .execute()
            .await
            .expect("update without optional fields");
        assert_eq!(resp.app.app_token, "app001");
        assert_eq!(resp.app.name, "仅令牌更新");
        let received = server.received_requests().await.unwrap_or_default();
        let body: serde_json::Value =
            serde_json::from_slice(&received[0].body).expect("update body");
        assert!(body.get("name").is_none(), "{body}");
        assert!(body.get("avatar").is_none(), "{body}");
        assert!(body.get("app_settings").is_none(), "{body}");
    }
}
