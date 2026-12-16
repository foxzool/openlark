"""#788 飞书 API 目录同步（2026-12-14）验收测试。

Seams（公开边界）:
1. 新增 Spark `search_logs` Catalog Entry 的 id → name / bizTag / meta.* / fullPath / url
2. checked-in catalog 行数与非 old 行数增至本周基线
3. 相邻既有 spark app API 身份字段不变
4. 全表仍按 meta key 排序
5. 新增 Rust Contract Target Resolved，且 HTTP method/path 与 catalog url 一致
"""

from __future__ import annotations

import csv
import unittest
from pathlib import Path

from tools.api_contracts.official import load_api_identities, normalize_endpoint_path
from tools.api_contracts.rust_contract_resolution import Resolved, compose
from tools.api_contracts.rust_source import RustSourceContractAdapter
from tools.tests.catalog_row_count import (
    CURRENT_CATALOG_NON_OLD_ROW_COUNT,
    CURRENT_CATALOG_ROW_COUNT,
)

REPO_ROOT = Path(__file__).resolve().parents[2]
CSV_PATH = REPO_ROOT / "api_list_export.csv"

SEARCH_LOGS_ID = "7716970738935679993"

NEW_API_EXPECTATIONS = {
    SEARCH_LOGS_ID: {
        "name": "查询应用日志",
        "bizTag": "spark",
        "meta.Project": "spark",
        "meta.Version": "v1",
        "meta.Resource": "app",
        "meta.Name": "search_logs",
        "fullPath": "/document/uAjLw4CM/ukTMukTMukTM/spark-v1/app/search_logs",
        "url": "POST:/open-apis/spark/v1/apps/:app_id/search_logs",
    },
}

EXISTING_EXPECTATIONS = {
    "7679858182358010822": {
        "name": "获取妙搭应用运营数据趋势",
        "url": "POST:/open-apis/spark/v1/apps/:app_id/query_analytics_data",
        "meta.Name": "query_analytics_data",
    },
    "7620858064161852623": {
        "name": "执行 SQL",
        "url": "POST:/open-apis/spark/v1/apps/:app_id/sql_commands",
        "meta.Name": "sql_commands",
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


def _sort_key(row: dict[str, str]) -> tuple[str, ...]:
    return tuple(row.get(field, "") for field in SORT_KEY_FIELDS)


class CatalogSync20261214Tests(unittest.TestCase):
    def test_checked_in_catalog_includes_search_logs_api(self) -> None:
        rows = _load_csv_by_id()
        self.assertEqual(len(rows), CURRENT_CATALOG_ROW_COUNT)
        for api_id, expected in NEW_API_EXPECTATIONS.items():
            with self.subTest(api_id=api_id):
                self.assertIn(api_id, rows, f"缺少 API id={api_id}")
                row = rows[api_id]
                for field, value in expected.items():
                    self.assertEqual(row.get(field), value, f"id={api_id} field={field}")

    def test_adjacent_spark_app_apis_are_unchanged(self) -> None:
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

    def test_search_logs_leaf_has_unit_tests(self) -> None:
        path = REPO_ROOT / "crates/openlark-platform/src/spark/v1/app/search_logs.rs"
        self.assertTrue(path.is_file())
        self.assertIn("#[cfg(test)]", path.read_text(encoding="utf-8"))

    def test_search_logs_contract_target_is_resolved(self) -> None:
        identities = {
            entry.api_id: entry
            for entry in load_api_identities(REPO_ROOT / "api_list_export.csv")
        }
        resolver = compose(repository_root=REPO_ROOT)
        adapter = RustSourceContractAdapter(REPO_ROOT)

        api_id = SEARCH_LOGS_ID
        self.assertIn(api_id, identities)
        entry = identities[api_id]
        result = resolver.resolve(entry)
        self.assertIsInstance(result, Resolved, f"id={api_id} 未 Resolved: {result}")
        assert isinstance(result, Resolved)
        contract = adapter.scan(result.target)
        resolved = [call for call in contract.endpoint_calls if call.resolved_path]
        self.assertGreaterEqual(len(resolved), 1, contract.endpoint_calls)
        call = resolved[0]
        catalog_method, catalog_path = entry.url.split(":", 1)
        self.assertEqual(call.method, catalog_method)
        self.assertEqual(
            normalize_endpoint_path(call.resolved_path),
            normalize_endpoint_path(catalog_path),
        )


if __name__ == "__main__":
    unittest.main()