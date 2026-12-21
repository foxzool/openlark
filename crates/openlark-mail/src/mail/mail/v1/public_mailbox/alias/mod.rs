//! 公共邮箱别名模块

pub mod create;
/// 删除接口。
pub mod delete;
/// 列表接口。
pub mod list;
/// 数据模型。
pub mod models;

use openlark_core::config::Config;
use std::sync::Arc;

/// Alias：公共邮箱别名资源
#[derive(Clone)]
pub struct Alias {
    config: Arc<Config>,
    mailbox_id: String,
}

impl Alias {
    /// 创建新的实例。
    pub fn new(config: Arc<Config>, mailbox_id: String) -> Self {
        Self { config, mailbox_id }
    }

    /// 创建别名
    pub fn create(&self) -> create::CreatePublicMailboxAliasRequest {
        create::CreatePublicMailboxAliasRequest::new(self.config.clone(), self.mailbox_id.clone())
    }

    /// 获取别名列表
    pub fn list(&self) -> list::PublicMailboxAliasListRequest {
        list::PublicMailboxAliasListRequest::new(self.config.clone(), self.mailbox_id.clone())
    }

    /// 删除别名
    pub fn delete(&self, alias_id: impl Into<String>) -> delete::DeletePublicMailboxAliasRequest {
        delete::DeletePublicMailboxAliasRequest::new(
            self.config.clone(),
            self.mailbox_id.clone(),
            alias_id.into(),
        )
    }
}

// 重新导出
pub use create::CreatePublicMailboxAliasRequest;
pub use delete::DeletePublicMailboxAliasRequest;
pub use list::PublicMailboxAliasListRequest;
pub use models::{
    CreatePublicMailboxAliasBody, CreatePublicMailboxAliasResponse,
    DeletePublicMailboxAliasResponse, PublicMailboxAliasItem, PublicMailboxAliasListResponse,
};

#[cfg(test)]
mod offline_forty_third_unit {
    use super::*;
    use std::sync::Arc;

    #[test]
    fn offline_public_mailbox_alias_accessors() {
        let alias = Alias::new(
            Arc::new(Config::builder().app_id("ci").app_secret("ci").build()),
            "mb_43".into(),
        );
        let _ = alias.create();
        let _ = alias.list();
        let _ = alias.delete("alias_43");
    }
}
