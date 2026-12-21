/// 创建接口。
pub mod create;
/// 删除接口。
pub mod delete;
/// 列表接口。
pub mod list;
/// reorder 模块。
pub mod reorder;

use openlark_core::config::Config;
use std::sync::Arc;

/// 用户邮箱规则资源.
#[derive(Clone)]
pub struct Rule {
    config: Arc<Config>,
    mailbox_id: String,
}

impl Rule {
    /// 创建新的实例。
    pub fn new(config: Arc<Config>, mailbox_id: impl Into<String>) -> Self {
        Self {
            config,
            mailbox_id: mailbox_id.into(),
        }
    }

    /// 创建列表请求。
    pub fn list(&self) -> list::ListMailboxRuleRequest {
        list::ListMailboxRuleRequest::new(self.config.clone(), self.mailbox_id.clone())
    }

    /// 创建新建请求。
    pub fn create(&self) -> create::CreateMailboxRuleRequest {
        create::CreateMailboxRuleRequest::new(self.config.clone(), self.mailbox_id.clone())
    }

    /// 创建删除请求。
    pub fn delete(&self, rule_id: impl Into<String>) -> delete::DeleteMailboxRuleRequest {
        delete::DeleteMailboxRuleRequest::new(self.config.clone(), self.mailbox_id.clone(), rule_id)
    }

    /// 创建更新请求。
    pub fn update(&self, rule_id: impl Into<String>) -> update::UpdateMailboxRuleRequest {
        update::UpdateMailboxRuleRequest::new(self.config.clone(), self.mailbox_id.clone(), rule_id)
    }

    /// reorder。
    pub fn reorder(&self) -> reorder::ReorderMailboxRuleRequest {
        reorder::ReorderMailboxRuleRequest::new(self.config.clone(), self.mailbox_id.clone())
    }
}
pub mod update;

#[cfg(test)]
mod offline_forty_first_unit {
    use super::*;
    use std::sync::Arc;

    fn offline_arc_config() -> Arc<Config> {
        Arc::new(Config::builder().app_id("ci").app_secret("ci").build())
    }

    #[test]
    fn offline_rule_accessors() {
        let rule = Rule::new(offline_arc_config(), "mb");
        let _ = rule.list();
        let _ = rule.create();
        let _ = rule.delete("r1");
        let _ = rule.update("r1");
        let _ = rule.reorder();
    }
}
