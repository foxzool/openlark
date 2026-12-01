//! 批量删除拦截发件人。
//!
//! `POST /open-apis/mail/v1/user_mailboxes/:user_mailbox_id/blocked_senders/batch_remove`，只接受 user access token。
//!
//! docPath: <https://open.feishu.cn/document/uAjLw4CM/ukTMukTMukTM/reference/mail-v1/user_mailbox-blocked_sender/batch_remove>

use crate::common::api_endpoints::MailApiV1;
use crate::mail::mail::v1::user_mailbox::sender_models::UserSenderFailedItem;
use openlark_core::api::{ApiRequest, ApiResponseTrait, ResponseFormat};
use openlark_core::config::Config;
use openlark_core::constants::AccessTokenType;
use openlark_core::http::Transport;
use openlark_core::req_option::RequestOption;
use openlark_core::{SDKResult, validate_required, validate_required_list};
use serde::{Deserialize, Serialize};

/// 批量删除拦截发件人请求。
#[derive(Debug, Clone)]
pub struct BatchRemoveBlockedSenderRequest {
    config: Config,
    user_mailbox_id: String,
    senders: Vec<String>,
}

/// 批量删除拦截发件人请求体。
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct BatchRemoveBlockedSenderRequestBody {
    /// 待删除的发件人列表，每项为邮箱地址或域名，单次最多 100 项。
    pub senders: Vec<String>,
}

/// 批量删除拦截发件人响应数据。
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct BatchRemoveBlockedSenderResponse {
    /// 部分失败的发件人列表。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub failed_items: Option<Vec<UserSenderFailedItem>>,
}

impl ApiResponseTrait for BatchRemoveBlockedSenderResponse {
    fn data_format() -> ResponseFormat {
        ResponseFormat::Data
    }
}

impl BatchRemoveBlockedSenderRequest {
    /// 创建请求。
    pub fn new(config: Config, user_mailbox_id: impl Into<String>) -> Self {
        Self {
            config,
            user_mailbox_id: user_mailbox_id.into(),
            senders: Vec::new(),
        }
    }

    /// 设置待删除的发件人列表。
    pub fn senders(mut self, senders: Vec<String>) -> Self {
        self.senders = senders;
        self
    }

    /// 执行请求。
    pub async fn execute(self) -> SDKResult<BatchRemoveBlockedSenderResponse> {
        self.execute_with_options(RequestOption::default()).await
    }

    /// 使用指定请求选项执行请求。
    pub async fn execute_with_options(
        self,
        option: RequestOption,
    ) -> SDKResult<BatchRemoveBlockedSenderResponse> {
        validate_required!(self.user_mailbox_id, "user_mailbox_id 不能为空");
        validate_required_list!(self.senders, 100, "senders 不能为空且不能超过 100 项");
        let body = BatchRemoveBlockedSenderRequestBody {
            senders: self.senders,
        };
        let request = ApiRequest::<BatchRemoveBlockedSenderResponse>::post(
            MailApiV1::UserMailboxBlockedSenderBatchRemove(self.user_mailbox_id).to_url(),
        )
        .with_supported_access_token_types(vec![AccessTokenType::User])
        .body(serde_json::to_value(&body)?);
        Transport::request_typed(request, &self.config, Some(option), "批量删除拦截发件人").await
    }
}
