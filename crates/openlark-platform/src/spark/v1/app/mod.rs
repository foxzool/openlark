/// analytics_overview 模块。
pub mod analytics_overview;
/// available_scope 模块。
pub mod available_scope;
/// create 模块。
pub mod create;
/// credit_usage 模块。
pub mod credit_usage;
/// enum 模块。
pub mod r#enum;
/// export 模块。
pub mod export;
/// get_app_visibility 模块。
pub mod get_app_visibility;
/// icon 模块。
pub mod icon;
/// list 模块。
pub mod list;
/// patch 模块。
pub mod patch;
/// query_analytics_data 模块。
pub mod query_analytics_data;
/// release 模块。
pub mod release;
/// search_logs 模块。
pub mod search_logs;
/// sql_commands 模块。
pub mod sql_commands;
/// storage 模块。
pub mod storage;
/// table 模块。
pub mod table;
/// update_app_visibility 模块。
pub mod update_app_visibility;
/// upload_html_code_and_release 模块。
pub mod upload_html_code_and_release;
/// view 模块。
pub mod view;

use crate::PlatformConfig;
use std::sync::Arc;

pub use analytics_overview::GetSparkAppAnalyticsOverviewRequest;
pub use available_scope::{GetMiaodaAvailableScopeRequest, UpdateMiaodaAvailableScopeRequest};
pub use create::CreateSparkAppRequest;
pub use credit_usage::GetSparkAppCreditUsageRequest;
pub use export::ExportSparkAppRequest;
pub use get_app_visibility::GetSparkAppVisibilityRequest;
pub use icon::UploadSparkAppIconRequest;
pub use list::ListSparkAppsRequest;
pub use patch::PatchSparkAppRequest;
pub use query_analytics_data::QuerySparkAppAnalyticsDataRequest;
pub use release::UpdateSparkAppReleaseRequest;
pub use search_logs::SearchSparkAppLogsRequest;
pub use update_app_visibility::UpdateSparkAppVisibilityRequest;
pub use upload_html_code_and_release::UploadHtmlCodeAndReleaseRequest;

/// 妙搭应用资源服务。
#[derive(Debug, Clone)]
pub struct SparkAppService {
    config: Arc<PlatformConfig>,
}

impl SparkAppService {
    /// 创建新的妙搭应用资源服务。
    pub fn new(config: Arc<PlatformConfig>) -> Self {
        Self { config }
    }

    /// 创建妙搭应用。
    pub fn create(&self) -> CreateSparkAppRequest {
        CreateSparkAppRequest::new(self.config.clone())
    }

    /// 批量获取妙搭应用。
    pub fn list(&self) -> ListSparkAppsRequest {
        ListSparkAppsRequest::new(self.config.clone())
    }

    /// 更新妙搭应用信息。
    pub fn patch(&self, app_id: impl Into<String>) -> PatchSparkAppRequest {
        PatchSparkAppRequest::new(self.config.clone(), app_id)
    }

    /// 上传妙搭应用图标。
    pub fn icon(&self) -> UploadSparkAppIconRequest {
        UploadSparkAppIconRequest::new(self.config.clone())
    }

    /// 获取妙搭应用可用范围。
    pub fn get_app_visibility(&self, app_id: impl Into<String>) -> GetSparkAppVisibilityRequest {
        GetSparkAppVisibilityRequest::new(self.config.clone(), app_id)
    }

    /// 更新妙搭应用可用范围。
    pub fn update_app_visibility(
        &self,
        app_id: impl Into<String>,
    ) -> UpdateSparkAppVisibilityRequest {
        UpdateSparkAppVisibilityRequest::new(self.config.clone(), app_id)
    }

    /// 上传 HTML 代码并发布。
    pub fn upload_html_code_and_release(
        &self,
        app_id: impl Into<String>,
    ) -> UploadHtmlCodeAndReleaseRequest {
        UploadHtmlCodeAndReleaseRequest::new(self.config.clone(), app_id)
    }

    /// 获取妙搭应用运营数据总览。
    pub fn analytics_overview(
        &self,
        app_id: impl Into<String>,
    ) -> GetSparkAppAnalyticsOverviewRequest {
        GetSparkAppAnalyticsOverviewRequest::new(self.config.clone(), app_id)
    }

    /// 获取妙搭应用消耗 AI 额度。
    pub fn credit_usage(&self, app_id: impl Into<String>) -> GetSparkAppCreditUsageRequest {
        GetSparkAppCreditUsageRequest::new(self.config.clone(), app_id)
    }

    /// 获取妙搭应用运营数据趋势。
    pub fn query_analytics_data(
        &self,
        app_id: impl Into<String>,
    ) -> QuerySparkAppAnalyticsDataRequest {
        QuerySparkAppAnalyticsDataRequest::new(self.config.clone(), app_id)
    }

    /// 查询应用日志。
    pub fn search_logs(&self, app_id: impl Into<String>) -> SearchSparkAppLogsRequest {
        SearchSparkAppLogsRequest::new(self.config.clone(), app_id)
    }

    /// 获取妙搭产品使用权限。
    pub fn get_available_scope(&self) -> GetMiaodaAvailableScopeRequest {
        GetMiaodaAvailableScopeRequest::new(self.config.clone())
    }

    /// 修改妙搭产品使用权限。
    pub fn update_available_scope(&self) -> UpdateMiaodaAvailableScopeRequest {
        UpdateMiaodaAvailableScopeRequest::new(self.config.clone())
    }

    /// 导出妙搭应用代码包。
    pub fn export(&self) -> ExportSparkAppRequest {
        ExportSparkAppRequest::new(self.config.clone())
    }

    /// 回写发布节点状态。
    pub fn update_release(
        &self,
        app_id: impl Into<String>,
        release_id: impl Into<String>,
    ) -> UpdateSparkAppReleaseRequest {
        UpdateSparkAppReleaseRequest::new(self.config.clone(), app_id, release_id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::PlatformConfig;

    #[test]
    fn spark_app_service_accessors_build_requests() {
        let config = Arc::new(
            PlatformConfig::builder()
                .app_id("ci_app_id")
                .app_secret("ci_app_secret")
                .build(),
        );
        let service = SparkAppService::new(config);
        let _ = service.create();
        let _ = service.list();
        let _ = service.patch("app_1");
        let _ = service.icon();
        let _ = service.get_app_visibility("app_1");
        let _ = service.update_app_visibility("app_1");
        let _ = service.upload_html_code_and_release("app_1");
        let _ = service.analytics_overview("app_1");
        let _ = service.credit_usage("app_1");
        let _ = service.query_analytics_data("app_1");
        let _ = service.search_logs("app_1");
        let _ = service.get_available_scope();
        let _ = service.update_available_scope();
        let _ = service.export();
        let _ = service.update_release("app_1", "rel_1");
    }
}
