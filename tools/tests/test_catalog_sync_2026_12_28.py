"""#793 飞书 API 目录同步（2026-12-28）验收测试。

Seams（公开边界）:
1. 新增 Admin `ai_usage_log.query_list` Catalog Entry 的 id → name / bizTag / meta.* / fullPath / url，
   supportAppTypes 仅 custom、docPath 为空；全表 id 唯一且每行 19 列
2. checked-in catalog 行数与非 old 行数增至本周基线
3. 相邻既有 admin API 身份字段不变
4. 全表仍按 meta key 排序
5. 新增 Rust Contract Target Resolved 到精确 crate/路径，恰好一条已解析 POST 且原始路径与
   catalog 等值；token 元组仅 tenant；Body 5 键及必填集合；响应顶层 3 键
"""

from __future__ import annotations

import csv
import unittest
from pathlib import Path, PurePosixPath

from tools.api_contracts.official import load_api_identities, normalize_endpoint_path
from tools.api_contracts.rust_contract_resolution import Resolved, compose
from tools.api_contracts.rust_source import RustSourceContractAdapter
from tools.tests.catalog_row_count import (
    CURRENT_CATALOG_NON_OLD_ROW_COUNT,
    CURRENT_CATALOG_ROW_COUNT,
)

REPO_ROOT = Path(__file__).resolve().parents[2]
CSV_PATH = REPO_ROOT / "api_list_export.csv"

AI_USAGE_LOG_QUERY_LIST_ID = "7723073077562592219"
AI_USAGE_LOG_PATH = "/open-apis/admin/v1/ai_usage_log/query_list"
EXPECTED_TARGET = PurePosixPath(
    "crates/openlark-platform/src/admin/v1/ai_usage_log/query_list.rs"
)
EXPECTED_COLUMN_COUNT = 19

NEW_API_EXPECTATIONS = {
    AI_USAGE_LOG_QUERY_LIST_ID: {
        "name": "查询AI用量日志",
        "bizTag": "admin",
        "meta.Project": "admin",
        "meta.Version": "v1",
        "meta.Resource": "ai_usage_log",
        "meta.Name": "query_list",
        "fullPath": "/document/uAjLw4CM/ukTMukTMukTM/reference/admin-v1/ai_usage_log/query_list",
        "url": "POST:/open-apis/admin/v1/ai_usage_log/query_list",
        "supportAppTypes": '["custom"]',
        "docPath": "",
    },
}

EXISTING_EXPECTATIONS = {
    "6954303251601276955": {
        "name": "获取用户维度的用户活跃和功能使用数据",
        "url": "GET:/open-apis/admin/v1/admin_user_stats",
        "meta.Name": "list",
    },
    "6921713375245352988": {
        "name": "获取行为审计日志数据",
        "url": "GET:/open-apis/admin/v1/audit_infos",
        "meta.Name": "list",
    },
}

SORT_KEY_FIELDS = (
    "bizTag",
    "meta.Project",
    "meta.Version",
    "meta.Resource",
    "meta.Name",
    "id",
)


def _load_csv_rows() -> list[dict[str, str]]:
    with CSV_PATH.open("r", encoding="utf-8-sig", newline="") as file:
        return [row for row in csv.DictReader(file) if row.get("id")]


def _load_csv_by_id() -> dict[str, dict[str, str]]:
    return {row["id"]: row for row in _load_csv_rows()}


def _load_raw_rows() -> list[list[str]]:
    with CSV_PATH.open("r", encoding="utf-8-sig", newline="") as file:
        return list(csv.reader(file))


def _sort_key(row: dict[str, str]) -> tuple[str, ...]:
    return tuple(row.get(field, "") for field in SORT_KEY_FIELDS)


class CatalogSync20261228Tests(unittest.TestCase):
    def test_checked_in_catalog_includes_ai_usage_log_api(self) -> None:
        rows = _load_csv_by_id()
        self.assertEqual(len(rows), CURRENT_CATALOG_ROW_COUNT)
        for api_id, expected in NEW_API_EXPECTATIONS.items():
            with self.subTest(api_id=api_id):
                self.assertIn(api_id, rows, f"缺少 API id={api_id}")
                row = rows[api_id]
                for field, value in expected.items():
                    self.assertEqual(row.get(field), value, f"id={api_id} field={field}")

    def test_catalog_ids_are_unique_and_every_row_has_19_columns(self) -> None:
        raw_rows = _load_raw_rows()
        self.assertEqual(len(raw_rows) - 1, CURRENT_CATALOG_ROW_COUNT)
        for index, raw in enumerate(raw_rows):
            self.assertEqual(len(raw), EXPECTED_COLUMN_COUNT, f"row {index}")
        ids = [raw[0] for raw in raw_rows[1:]]
        self.assertEqual(len(ids), len(set(ids)), "id 必须唯一")

    def test_adjacent_admin_apis_are_unchanged(self) -> None:
        rows = _load_csv_by_id()
        for api_id, expected in EXISTING_EXPECTATIONS.items():
            with self.subTest(api_id=api_id):
                self.assertIn(api_id, rows)
                row = rows[api_id]
                for field, value in expected.items():
                    self.assertEqual(row.get(field), value, f"id={api_id} field={field}")

    def test_catalog_row_counts_and_sorting(self) -> None:
        rows = _load_csv_rows()
        self.assertEqual(len(rows), CURRENT_CATALOG_ROW_COUNT)
        self.assertEqual(
            sum(1 for row in rows if row.get("meta.Version") != "old"),
            CURRENT_CATALOG_NON_OLD_ROW_COUNT,
        )
        keys = [_sort_key(row) for row in rows]
        self.assertEqual(keys, sorted(keys))

    def test_ai_usage_log_leaves_have_unit_tests(self) -> None:
        module_dir = REPO_ROOT / "crates/openlark-platform/src/admin/v1/ai_usage_log"
        for name in ("mod.rs", "query_list.rs"):
            path = module_dir / name
            self.assertTrue(path.is_file(), f"{path} 不存在")
            self.assertIn("#[cfg(test)]", path.read_text(encoding="utf-8"), name)
        chain = (REPO_ROOT / "crates/openlark-platform/src/admin/v1/mod.rs").read_text(
            encoding="utf-8"
        )
        self.assertIn("pub mod ai_usage_log;", chain)
        self.assertIn("api.ai_usage_log().query_list()", chain)

    def test_ai_usage_log_contract_target_is_resolved_with_frozen_shape(self) -> None:
        identities = {
            entry.api_id: entry
            for entry in load_api_identities(REPO_ROOT / "api_list_export.csv")
        }
        resolver = compose(repository_root=REPO_ROOT)
        adapter = RustSourceContractAdapter(REPO_ROOT)

        api_id = AI_USAGE_LOG_QUERY_LIST_ID
        self.assertIn(api_id, identities)
        entry = identities[api_id]
        result = resolver.resolve(entry)
        self.assertIsInstance(result, Resolved, f"id={api_id} 未 Resolved: {result}")
        assert isinstance(result, Resolved)

        # 精确目标 crate/路径
        self.assertEqual(result.target.crate_name, "openlark-platform")
        self.assertEqual(result.target.repository_path, EXPECTED_TARGET)

        contract = adapter.scan(result.target)

        # 恰好一条已解析 POST，原始路径等值（不经 normalize）
        self.assertEqual(len(contract.endpoint_calls), 1, contract.endpoint_calls)
        call = contract.endpoint_calls[0]
        self.assertEqual(call.method, "POST")
        self.assertTrue(call.is_resolved, call)
        self.assertEqual(call.resolved_path, AI_USAGE_LOG_PATH)
        self.assertEqual(call.resolved_path, entry.official_path)
        catalog_method, catalog_path = entry.url.split(":", 1)
        self.assertEqual(call.method, catalog_method)
        self.assertEqual(
            normalize_endpoint_path(call.resolved_path),
            normalize_endpoint_path(catalog_path),
        )

        # token 元组仅 tenant
        self.assertEqual(contract.access_token_types, ("tenant_access_token",))

        # Body 5 键及必填集合
        body = [f for f in contract.fields if f.struct_name == "QueryListAiUsageLogBody"]
        self.assertEqual(
            {f.serialized_name for f in body},
            {"date_start", "date_end", "page_size", "page_token", "locale"},
        )
        self.assertEqual(
            {f.serialized_name for f in body if not f.optional},
            {"date_start", "date_end"},
        )

        # 响应顶层 3 键
        response = [
            f
            for f in contract.response_fields
            if f.struct_name == "QueryListAiUsageLogResponse"
        ]
        self.assertEqual(
            {f.serialized_name for f in response},
            {"items", "has_more", "page_token"},
        )


if __name__ == "__main__":
    unittest.main()
