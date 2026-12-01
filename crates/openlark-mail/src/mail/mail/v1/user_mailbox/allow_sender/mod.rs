//! 用户邮箱信任发件人管理。

pub mod batch_create;
pub mod batch_remove;
pub mod list;

use openlark_core::config::Config;
use std::sync::Arc;

/// 用户邮箱信任发件人资源。
#[derive(Clone)]
pub struct AllowSender {
    config: Arc<Config>,
    mailbox_id: String,
}

impl AllowSender {
    /// 创建资源。
    pub fn new(config: Arc<Config>, mailbox_id: impl Into<String>) -> Self {
        Self {
            config,
            mailbox_id: mailbox_id.into(),
        }
    }

    /// 创建批量创建信任发件人请求。
    pub fn batch_create(&self) -> batch_create::BatchCreateAllowSenderRequest {
        batch_create::BatchCreateAllowSenderRequest::new(
            (*self.config).clone(),
            self.mailbox_id.clone(),
        )
    }

    /// 创建批量删除信任发件人请求。
    pub fn batch_remove(&self) -> batch_remove::BatchRemoveAllowSenderRequest {
        batch_remove::BatchRemoveAllowSenderRequest::new(
            (*self.config).clone(),
            self.mailbox_id.clone(),
        )
    }

    /// 创建获取信任发件人列表请求。
    pub fn list(&self) -> list::ListAllowSenderRequest {
        list::ListAllowSenderRequest::new((*self.config).clone(), self.mailbox_id.clone())
    }
}
