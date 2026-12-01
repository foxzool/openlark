//! 用户邮箱拦截发件人管理。

pub mod batch_create;
pub mod batch_remove;
pub mod list;

use openlark_core::config::Config;
use std::sync::Arc;

/// 用户邮箱拦截发件人资源。
#[derive(Clone)]
pub struct BlockedSender {
    config: Arc<Config>,
    mailbox_id: String,
}

impl BlockedSender {
    /// 创建资源。
    pub fn new(config: Arc<Config>, mailbox_id: impl Into<String>) -> Self {
        Self {
            config,
            mailbox_id: mailbox_id.into(),
        }
    }

    /// 创建批量创建拦截发件人请求。
    pub fn batch_create(&self) -> batch_create::BatchCreateBlockedSenderRequest {
        batch_create::BatchCreateBlockedSenderRequest::new(
            (*self.config).clone(),
            self.mailbox_id.clone(),
        )
    }

    /// 创建批量删除拦截发件人请求。
    pub fn batch_remove(&self) -> batch_remove::BatchRemoveBlockedSenderRequest {
        batch_remove::BatchRemoveBlockedSenderRequest::new(
            (*self.config).clone(),
            self.mailbox_id.clone(),
        )
    }

    /// 创建获取拦截发件人列表请求。
    pub fn list(&self) -> list::ListBlockedSenderRequest {
        list::ListBlockedSenderRequest::new((*self.config).clone(), self.mailbox_id.clone())
    }
}
