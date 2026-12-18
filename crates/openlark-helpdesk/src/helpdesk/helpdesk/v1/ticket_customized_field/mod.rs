//! 工单自定义字段模块
//!
//! 提供工单自定义字段相关的 API。

/// 创建接口。
pub mod create;
/// 删除接口。
pub mod delete;
/// 获取接口。
pub mod get;
pub mod list;
/// 工单自定义字段共享模型。
pub mod models;
/// 更新接口。
pub mod patch;

use openlark_core::config::Config;
use std::sync::Arc;

/// 工单自定义字段服务
#[derive(Clone)]
pub struct TicketCustomizedField {
    config: Arc<Config>,
}

impl TicketCustomizedField {
    /// 创建新的工单自定义字段服务实例
    pub fn new(config: Arc<Config>) -> Self {
        Self { config }
    }

    /// 获取工单自定义字段列表
    pub fn list(&self) -> list::ListTicketCustomizedFieldRequest {
        list::ListTicketCustomizedFieldRequest::new(self.config.clone())
    }

    /// 创建工单自定义字段
    pub fn create(&self) -> create::CreateTicketCustomizedFieldRequest {
        create::CreateTicketCustomizedFieldRequest::new(self.config.clone())
    }

    /// 获取指定工单自定义字段
    pub fn get(&self, id: impl Into<String>) -> get::GetTicketCustomizedFieldRequest {
        get::GetTicketCustomizedFieldRequest::new(self.config.clone(), id.into())
    }

    /// 更新指定工单自定义字段
    pub fn patch(&self, id: impl Into<String>) -> patch::PatchTicketCustomizedFieldRequest {
        patch::PatchTicketCustomizedFieldRequest::new(self.config.clone(), id.into())
    }

    /// 删除指定工单自定义字段
    pub fn delete(&self, id: impl Into<String>) -> delete::DeleteTicketCustomizedFieldRequest {
        delete::DeleteTicketCustomizedFieldRequest::new(self.config.clone(), id.into())
    }
}

pub use create::{CreateTicketCustomizedFieldRequest, CreateTicketCustomizedFieldRequestBuilder};
pub use delete::{DeleteTicketCustomizedFieldRequest, DeleteTicketCustomizedFieldRequestBuilder};
pub use get::{GetTicketCustomizedFieldRequest, GetTicketCustomizedFieldRequestBuilder};
pub use list::ListTicketCustomizedFieldRequestBody;
pub use list::{ListTicketCustomizedFieldRequest, ListTicketCustomizedFieldRequestBuilder};
// 注：完整字段模型 TicketCustomizedField 与本模块服务结构体同名，
// 经 `models::TicketCustomizedField` 访问，不再在此 re-export。
pub use models::{
    TicketCustomizedFieldDropdownOption, TicketCustomizedFieldDropdownOptions, TicketUser,
};
pub use patch::{PatchTicketCustomizedFieldRequest, PatchTicketCustomizedFieldRequestBuilder};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn offline_accessor_coverage() {
        let config = Arc::new(
            Config::builder()
                .app_id("ci_app_id")
                .app_secret("ci_app_secret")
                .build(),
        );
        let r = TicketCustomizedField::new(config);
        let _ = r.list();
        let _ = r.create();
        let _ = r.get("id_1");
        let _ = r.patch("id_1");
        let _ = r.delete("id_1");
    }
}
