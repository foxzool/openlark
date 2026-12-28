//! AI 用量日志模块

use openlark_core::config::Config;

/// 查询 AI 用量日志接口。
pub mod query_list;

/// ai_usage_log 资源服务
#[derive(Debug, Clone)]
pub struct AiUsageLogService {
    config: Config,
}

impl AiUsageLogService {
    /// 创建新的 ai_usage_log 服务
    pub fn new(config: Config) -> Self {
        Self { config }
    }

    /// 查询 AI 用量日志
    pub fn query_list(&self) -> query_list::QueryListAiUsageLogRequestBuilder {
        query_list::QueryListAiUsageLogRequestBuilder::new(self.config.clone())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ai_usage_log_service_exposes_query_list_builder() {
        let service =
            AiUsageLogService::new(Config::builder().app_id("ci").app_secret("ci").build());
        let builder = service.query_list();
        assert!(format!("{builder:?}").contains("QueryListAiUsageLogRequestBuilder"));
    }
}
