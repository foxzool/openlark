//! 创建邮箱联系人

use crate::common::api_utils::serialize_params;
use openlark_core::{
    SDKResult,
    api::{ApiRequest, ApiResponseTrait, ResponseFormat},
    config::Config,
    http::Transport,
    req_option::RequestOption,
    validate_required,
};
use serde::{Deserialize, Serialize};
use std::sync::Arc;

/// Create Mail Contact Request。
#[derive(Debug, Clone)]
pub struct CreateMailContactRequest {
    config: Arc<Config>,
    user_mailbox_id: String,
    body: CreateMailContactBody,
}

/// 创建邮箱联系人的请求体。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CreateMailContactBody {
    /// 联系人姓名（1～64 字符）。
    pub name: String,
    /// 联系人公司（最大 64 字符）。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub company: Option<String>,
    /// 联系人手机号（最大 40 字符）。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phone: Option<String>,
    /// 联系人邮箱（最大 319 字符）。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mail_address: Option<String>,
    /// 联系人标签（最大 64 字符）。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tag: Option<String>,
    /// 联系人备注（最大 1000 字符）。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remark: Option<String>,
    /// 联系人职位（最大 64 字符）。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub position: Option<String>,
}

/// Create Mail Contact Response。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateMailContactResponse {
    /// 响应数据。
    pub data: Option<serde_json::Value>,
}

impl ApiResponseTrait for CreateMailContactResponse {
    fn data_format() -> ResponseFormat {
        ResponseFormat::Data
    }
}

impl CreateMailContactRequest {
    /// 创建新的实例。
    pub fn new(config: Arc<Config>, user_mailbox_id: impl Into<String>) -> Self {
        Self {
            config,
            user_mailbox_id: user_mailbox_id.into(),
            body: CreateMailContactBody::default(),
        }
    }

    /// 设置联系人姓名（必填，1～64 字符）。
    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.body.name = name.into();
        self
    }

    /// 设置联系人公司。
    pub fn company(mut self, company: impl Into<String>) -> Self {
        self.body.company = Some(company.into());
        self
    }

    /// 设置联系人手机号。
    pub fn phone(mut self, phone: impl Into<String>) -> Self {
        self.body.phone = Some(phone.into());
        self
    }

    /// 设置联系人邮箱。
    pub fn mail_address(mut self, mail_address: impl Into<String>) -> Self {
        self.body.mail_address = Some(mail_address.into());
        self
    }

    /// 设置联系人标签。
    pub fn tag(mut self, tag: impl Into<String>) -> Self {
        self.body.tag = Some(tag.into());
        self
    }

    /// 设置联系人备注。
    pub fn remark(mut self, remark: impl Into<String>) -> Self {
        self.body.remark = Some(remark.into());
        self
    }

    /// 设置联系人职位。
    pub fn position(mut self, position: impl Into<String>) -> Self {
        self.body.position = Some(position.into());
        self
    }

    /// 执行请求。
    pub async fn execute(self) -> SDKResult<CreateMailContactResponse> {
        self.execute_with_options(RequestOption::default()).await
    }

    /// 使用指定请求选项执行。
    pub async fn execute_with_options(
        self,
        option: RequestOption,
    ) -> SDKResult<CreateMailContactResponse> {
        validate_required!(self.user_mailbox_id, "user_mailbox_id 不能为空");
        validate_required!(self.body.name, "name 不能为空");
        let path = format!(
            "/open-apis/mail/v1/user_mailboxes/{}/mail_contacts",
            self.user_mailbox_id
        );
        let req: ApiRequest<CreateMailContactResponse> =
            ApiRequest::post(&path).body(serialize_params(&self.body, "创建邮箱联系人")?);

        Transport::request_typed(req, &self.config, Some(option), "创建邮箱联系人").await
    }
}

#[cfg(test)]
#[allow(unused_imports)]
mod tests {
    use super::*;

    /// 端到端：POST .../user_mailboxes/{umb}/mail_contacts → CreateMailContactResponse 解析，请求体对齐官方示例。
    #[tokio::test]
    async fn test_create_mail_contact_sends_official_body() {
        use serde_json::json;
        use wiremock::MockServer;
        use wiremock::matchers::{body_json, method, path};
        use wiremock::{Mock, ResponseTemplate};

        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path(
                "/open-apis/mail/v1/user_mailboxes/umb_001/mail_contacts",
            ))
            .and(body_json(json!({
                "name": "张三",
                "company": "张三科技有限公司",
                "mail_address": "zhangsan@example.com"
            })))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "code": 0,
                "msg": "success",
                "data": { "data": { "mail_contact_id": "mc_001" } }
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

        let resp = CreateMailContactRequest::new(config, "umb_001")
            .name("张三")
            .company("张三科技有限公司")
            .mail_address("zhangsan@example.com")
            .execute()
            .await
            .expect("创建邮箱联系人应成功");
        assert_eq!(resp.data.unwrap()["mail_contact_id"], "mc_001");

        let received = server.received_requests().await.unwrap_or_default();
        assert_eq!(received.len(), 1);
        assert_eq!(
            received[0].url.path(),
            "/open-apis/mail/v1/user_mailboxes/umb_001/mail_contacts"
        );
    }

    /// 失败路径：未设置 name 时本地校验报错，不发起请求。
    #[tokio::test]
    async fn test_create_mail_contact_rejects_missing_name() {
        let config = Arc::new(
            Config::builder()
                .app_id("ci_app_id")
                .app_secret("ci_app_secret")
                .build(),
        );

        let result = CreateMailContactRequest::new(config, "umb_001")
            .execute()
            .await;
        assert!(result.is_err());
    }
}

#[cfg(test)]
mod offline_fortieth_unit {
    use super::*;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[tokio::test]
    async fn offline_mail_contact_create() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path(
                "/open-apis/mail/v1/user_mailboxes/umb_001/mail_contacts",
            ))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": 0, "msg": "success", "data": { "data": { "mail_contact_id": "mc_001" } }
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
        CreateMailContactRequest::new(config.clone(), "umb_001")
            .name("张三")
            .phone("13800000000")
            .tag("客户")
            .remark("备注")
            .position("经理")
            .execute()
            .await
            .expect("create");
        CreateMailContactRequest::new(config, "umb_001")
            .name("李四")
            .phone("13900000000")
            .tag("同事")
            .remark("备注")
            .position("主管")
            .execute_with_options(RequestOption::default())
            .await
            .expect("options");
        assert_eq!(
            CreateMailContactResponse::data_format(),
            ResponseFormat::Data
        );
    }
}
