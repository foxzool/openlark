//! Sheets电子表格服务 v3
//!
//! 提供飞书电子表格 v3 版本的完整管理功能。

/// 范围类型。
pub type Range = String;

/// 电子表格令牌类型。
pub type SpreadsheetToken = String;

/// 工作表 ID 类型。
pub type SheetId = String;

use openlark_core::config::Config;

// pub mod charts; // Generated: Module file not found
// pub mod comments; // Generated: Module file not found
// pub mod conditional_format; // Generated: Module file not found
// pub mod data_filter; // Generated: Module file not found
// pub mod filter_views; // Generated: Module file not found
// pub mod find_replace; // 暂时注释
// pub mod float_images; // Generated: Module file not found
// pub mod macros; // Generated: Module file not found
/// Sheets v3 通用模型模块。
pub mod models;
// pub mod move_dimension; // 暂时注释
// pub mod pivot_tables; // Generated: Module file not found
// pub mod sheet; // Generated: Module file not found
// pub mod sheet_protection; // Generated: Module file not found
/// Sheets v3 电子表格模块。
pub mod spreadsheet;
// pub mod spreadsheet_create; // Generated: Module file not found
// pub mod spreadsheet_info; // Generated: Module file not found

/// 重新导出 Sheets v3 通用模型。
pub use models::{
    CellPosition, CellReference, FilterCondition, FilterInfo, FilterViewCondition, FilterViewId,
    FilterViewInfo, FloatImageId, FloatImageInfo, FloatImageToken, Locale, PagedResponse,
    ReplaceCellsRequest, ReplaceResult, SheetInfo, SheetProperty, SheetsResponse, TimeZone,
};
/// 重新导出电子表格相关类型。
pub use spreadsheet::{
    CreateFilterConditionRequest, CreateFilterConditionResponse, CreateFilterRequest,
    CreateFilterResponse, CreateFilterViewRequest, CreateFilterViewResponse,
    CreateFloatImageRequest, CreateFloatImageResponse, CreateSpreadsheetParams,
    CreateSpreadsheetResponse, CreatedSpreadsheet, DeleteFilterConditionResponse,
    DeleteFilterResponse, DeleteFilterViewResponse, DeleteFloatImageResponse, DimensionSource,
    FindCondition, FindParams, FindReplaceParams, FindReplaceResponse, FindResponse, FindResult,
    GetFilterConditionResponse, GetFilterResponse, GetFilterViewResponse, GetFloatImageResponse,
    GetSheetResponse, GetSpreadsheetResponse, GridProperties, MergeRange, MoveDimensionParams,
    MoveDimensionResponse, QueryFilterConditionsResponse, QueryFilterViewsResponse,
    QueryFloatImagesResponse, QuerySheetResponse, Sheet, SpreadsheetInfo,
    UpdateFilterConditionRequest, UpdateFilterConditionResponse, UpdateFilterRequest,
    UpdateFilterResponse, UpdateFilterViewRequest, UpdateFilterViewResponse,
    UpdateFloatImageRequest, UpdateFloatImageResponse, UpdateSpreadsheetParams,
    UpdateSpreadsheetResponse,
};

/// Sheets 服务主结构。
#[derive(Clone, Debug)]
pub struct SheetsService {
    /// 配置信息。
    config: Config,
}

impl SheetsService {
    /// 创建新的 Sheets 服务实例。
    pub fn new(config: Config) -> Self {
        Self { config }
    }

    /// 获取配置引用。
    pub fn config(&self) -> &Config {
        &self.config
    }
}

impl Default for SheetsService {
    fn default() -> Self {
        Self::new(Config::default())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use openlark_core::api::{ApiResponseTrait, ResponseFormat};

    #[test]
    fn test_sheets_service_creation() {
        let config = Config::default();
        let service = SheetsService::new(config);
        assert!(!service.config.base_url().is_empty());
    }

    #[test]
    fn test_type_aliases() {
        let range: Range = "A1:B10".to_string();
        let token: SpreadsheetToken = "sheet_token_123".to_string();
        let sheet_id: SheetId = "sheet_id_456".to_string();

        assert_eq!(range, "A1:B10");
        assert_eq!(token, "sheet_token_123");
        assert_eq!(sheet_id, "sheet_id_456");
    }

    #[test]
    fn test_sheets_service_default() {
        let service = SheetsService::default();
        assert!(!service.config.base_url().is_empty());
    }

    #[tokio::test]
    async fn sheets_v3_leaf_execute_and_data_format() {
        use super::spreadsheet::{
            create::create_spreadsheet,
            get::get_spreadsheet,
            patch::update_spreadsheet,
            sheet::{
                find::find_cells, get::get_sheet, move_dimension::move_dimension,
                query::query_sheets, replace::replace_cells,
            },
        };
        use serde_json::json;
        use wiremock::matchers::{method, path};
        use wiremock::{Mock, MockServer, ResponseTemplate};

        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/open-apis/sheets/v3/spreadsheets"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "code": 0,
                "msg": "success",
                "data": {
                    "spreadsheet": {
                        "title": "周报",
                        "url": "https://example.com/sht",
                        "spreadsheet_token": "sht_1"
                    }
                }
            })))
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .and(path("/open-apis/sheets/v3/spreadsheets/sht_1"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "code": 0,
                "msg": "success",
                "data": {
                    "spreadsheet": {
                        "title": "周报",
                        "owner_id": "ou_1",
                        "token": "sht_1",
                        "url": "https://example.com/sht"
                    }
                }
            })))
            .mount(&server)
            .await;
        Mock::given(method("PATCH"))
            .and(path("/open-apis/sheets/v3/spreadsheets/sht_1"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "code": 0, "msg": "success", "data": {}
            })))
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .and(path("/open-apis/sheets/v3/spreadsheets/sht_1/sheets/query"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "code": 0,
                "msg": "success",
                "data": {
                    "sheets": [{
                        "sheet_id": "sheet_1",
                        "title": "汇总",
                        "index": 0,
                        "hidden": false,
                        "resource_type": "sheet",
                        "grid_properties": {
                            "frozen_row_count": 0,
                            "frozen_column_count": 0,
                            "row_count": 10,
                            "column_count": 4
                        }
                    }]
                }
            })))
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .and(path(
                "/open-apis/sheets/v3/spreadsheets/sht_1/sheets/sheet_1",
            ))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "code": 0,
                "msg": "success",
                "data": {
                    "sheet": {
                        "sheet_id": "sheet_1",
                        "title": "汇总",
                        "index": 0,
                        "hidden": false,
                        "resource_type": "sheet",
                        "grid_properties": {
                            "frozen_row_count": 0,
                            "frozen_column_count": 0,
                            "row_count": 10,
                            "column_count": 4
                        }
                    }
                }
            })))
            .mount(&server)
            .await;
        for suffix in ["move_dimension", "find", "replace"] {
            Mock::given(method("POST"))
                .and(path(format!(
                    "/open-apis/sheets/v3/spreadsheets/sht_1/sheets/sheet_1/{suffix}"
                )))
                .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                    "code": 0,
                    "msg": "success",
                    "data": {
                        "find_result": {
                            "matched_cells": ["A1"],
                            "matched_formula_cells": [],
                            "rows_count": 1
                        },
                        "replace_result": {
                            "matched_cells": ["A1"],
                            "matched_formula_cells": [],
                            "rows_count": 1
                        }
                    }
                })))
                .mount(&server)
                .await;
        }

        let config = Config::builder()
            .app_id("ci_app_id")
            .app_secret("ci_app_secret")
            .base_url(server.uri())
            .enable_token_cache(false)
            .build();
        let service = SheetsService::new(config.clone());
        assert_eq!(service.config().app_id(), "ci_app_id");

        create_spreadsheet(
            &config,
            CreateSpreadsheetParams {
                title: Some("周报".into()),
                folder_token: None,
            },
        )
        .await
        .expect("create");
        get_spreadsheet(&config, "sht_1").await.expect("get");
        update_spreadsheet(
            &config,
            "sht_1",
            UpdateSpreadsheetParams {
                title: Some("周报2".into()),
            },
        )
        .await
        .expect("patch");
        query_sheets(&config, "sht_1").await.expect("query");
        get_sheet(&config, "sht_1", "sheet_1").await.expect("sheet");
        move_dimension(
            &config,
            "sht_1",
            "sheet_1",
            MoveDimensionParams {
                source: DimensionSource {
                    major_dimension: "ROWS".into(),
                    start_index: 0,
                    end_index: 1,
                },
                destination_index: 3,
            },
        )
        .await
        .expect("move");
        let condition = FindCondition {
            range: "sheet_1!A1:A1".into(),
            match_case: false,
            match_entire_cell: false,
            search_by_regex: false,
            include_formulas: false,
        };
        find_cells(
            &config,
            "sht_1",
            "sheet_1",
            FindParams {
                find_condition: condition.clone(),
                find: "a".into(),
            },
        )
        .await
        .expect("find");
        replace_cells(
            &config,
            "sht_1",
            "sheet_1",
            FindReplaceParams {
                find_condition: condition,
                find: "a".into(),
                replacement: "b".into(),
            },
        )
        .await
        .expect("replace");

        assert_eq!(
            CreateSpreadsheetResponse::data_format(),
            ResponseFormat::Data
        );
        assert_eq!(GetSpreadsheetResponse::data_format(), ResponseFormat::Data);
        assert_eq!(
            UpdateSpreadsheetResponse::data_format(),
            ResponseFormat::Data
        );
        assert_eq!(QuerySheetResponse::data_format(), ResponseFormat::Data);
        assert_eq!(GetSheetResponse::data_format(), ResponseFormat::Data);
        assert_eq!(MoveDimensionResponse::data_format(), ResponseFormat::Data);
        assert_eq!(FindResponse::data_format(), ResponseFormat::Data);
        assert_eq!(FindReplaceResponse::data_format(), ResponseFormat::Data);
    }
}
