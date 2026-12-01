//! 获取信任发件人列表。
//!
//! `GET /open-apis/mail/v1/user_mailboxes/:user_mailbox_id/allow_senders`，只接受 user access token。
//!
//! docPath: <https://open.feishu.cn/document/uAjLw4CM/ukTMukTMukTM/reference/mail-v1/user_mailbox-allow_sender/list>

use crate::common::api_endpoints::MailApiV1;
use crate::mail::mail::v1::user_mailbox::sender_models::UserSenderRecord;
use openlark_core::api::{ApiRequest, ApiResponseTrait, ResponseFormat};
use openlark_core::config::Config;
use openlark_core::constants::AccessTokenType;
use openlark_core::http::Transport;
use openlark_core::req_option::RequestOption;
use openlark_core::{SDKResult, validate_required};
use serde::{Deserialize, Serialize};

/// 获取信任发件人列表请求。
#[derive(Debug, Clone)]
pub struct ListAllowSenderRequest {
    config: Config,
    user_mailbox_id: String,
    keyword: Option<String>,
    page_size: Option<i32>,
    page_token: Option<String>,
}

/// 获取信任发件人列表响应数据。
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct ListAllowSenderResponse {
    /// 是否还有更多项。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub has_more: Option<bool>,
    /// 分页标记。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub page_token: Option<String>,
    /// 用户级名单条目列表，按创建时间倒序。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub items: Option<Vec<UserSenderRecord>>,
}

impl ApiResponseTrait for ListAllowSenderResponse {
    fn data_format() -> ResponseFormat {
        ResponseFormat::Data
    }
}

impl ListAllowSenderRequest {
    /// 创建请求。
    pub fn new(config: Config, user_mailbox_id: impl Into<String>) -> Self {
        Self {
            config,
            user_mailbox_id: user_mailbox_id.into(),
            keyword: None,
            page_size: None,
            page_token: None,
        }
    }

    /// 搜索关键词，按发件人地址或域名做前缀匹配。
    pub fn keyword(mut self, keyword: impl Into<String>) -> Self {
        self.keyword = Some(keyword.into());
        self
    }

    /// 每页返回的最大条数，取值范围 1-100，默认 20。
    pub fn page_size(mut self, page_size: i32) -> Self {
        self.page_size = Some(page_size);
        self
    }

    /// 分页标记。
    pub fn page_token(mut self, page_token: impl Into<String>) -> Self {
        self.page_token = Some(page_token.into());
        self
    }

    /// 执行请求。
    pub async fn execute(self) -> SDKResult<ListAllowSenderResponse> {
        self.execute_with_options(RequestOption::default()).await
    }

    /// 使用指定请求选项执行请求。
    pub async fn execute_with_options(
        self,
        option: RequestOption,
    ) -> SDKResult<ListAllowSenderResponse> {
        validate_required!(self.user_mailbox_id, "user_mailbox_id 不能为空");
        let request = ApiRequest::<ListAllowSenderResponse>::get(
            MailApiV1::UserMailboxAllowSenderList(self.user_mailbox_id).to_url(),
        )
        .with_supported_access_token_types(vec![AccessTokenType::User])
        .query_opt("keyword", self.keyword)
        .query_opt("page_size", self.page_size.map(|value| value.to_string()))
        .query_opt("page_token", self.page_token);
        Transport::request_typed(request, &self.config, Some(option), "获取信任发件人列表").await
    }
}
