//! 批量创建拦截发件人。
//!
//! `POST /open-apis/mail/v1/user_mailboxes/:user_mailbox_id/blocked_senders/batch_create`，只接受 user access token。
//!
//! docPath: <https://open.feishu.cn/document/uAjLw4CM/ukTMukTMukTM/reference/mail-v1/user_mailbox-blocked_sender/batch_create>

use crate::common::api_endpoints::MailApiV1;
use crate::mail::mail::v1::user_mailbox::sender_models::{UserSenderFailedItem, UserSenderItem};
use openlark_core::api::{ApiRequest, ApiResponseTrait, ResponseFormat};
use openlark_core::config::Config;
use openlark_core::constants::AccessTokenType;
use openlark_core::http::Transport;
use openlark_core::req_option::RequestOption;
use openlark_core::{SDKResult, validate_required, validate_required_list};
use serde::{Deserialize, Serialize};

/// 批量创建拦截发件人请求。
#[derive(Debug, Clone)]
pub struct BatchCreateBlockedSenderRequest {
    config: Config,
    user_mailbox_id: String,
    items: Vec<UserSenderItem>,
}

/// 批量创建拦截发件人请求体。
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct BatchCreateBlockedSenderRequestBody {
    /// 待加入名单的发件人列表，单次最多 100 项。
    pub items: Vec<UserSenderItem>,
}

/// 批量创建拦截发件人响应数据。
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct BatchCreateBlockedSenderResponse {
    /// 部分失败的发件人列表；空列表表示全部成功。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub failed_items: Option<Vec<UserSenderFailedItem>>,
}

impl ApiResponseTrait for BatchCreateBlockedSenderResponse {
    fn data_format() -> ResponseFormat {
        ResponseFormat::Data
    }
}

impl BatchCreateBlockedSenderRequest {
    /// 创建请求。
    pub fn new(config: Config, user_mailbox_id: impl Into<String>) -> Self {
        Self {
            config,
            user_mailbox_id: user_mailbox_id.into(),
            items: Vec::new(),
        }
    }

    /// 设置发件人列表。
    pub fn items(mut self, items: Vec<UserSenderItem>) -> Self {
        self.items = items;
        self
    }

    /// 执行请求。
    pub async fn execute(self) -> SDKResult<BatchCreateBlockedSenderResponse> {
        self.execute_with_options(RequestOption::default()).await
    }

    /// 使用指定请求选项执行请求。
    pub async fn execute_with_options(
        self,
        option: RequestOption,
    ) -> SDKResult<BatchCreateBlockedSenderResponse> {
        validate_required!(self.user_mailbox_id, "user_mailbox_id 不能为空");
        validate_required_list!(self.items, 100, "items 不能为空且不能超过 100 项");
        let body = BatchCreateBlockedSenderRequestBody { items: self.items };
        let request = ApiRequest::<BatchCreateBlockedSenderResponse>::post(
            MailApiV1::UserMailboxBlockedSenderBatchCreate(self.user_mailbox_id).to_url(),
        )
        .with_supported_access_token_types(vec![AccessTokenType::User])
        .body(serde_json::to_value(&body)?);
        Transport::request_typed(request, &self.config, Some(option), "批量创建拦截发件人").await
    }
}
