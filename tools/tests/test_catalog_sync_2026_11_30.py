"""#783 飞书 API 目录同步（2026-11-30）验收测试。

Seams（公开边界）:
1. 12 个新增 CoreHR/Mail Catalog Entry 的 id → name / bizTag / meta.* / fullPath / url
2. 2 个官方下架 VC meeting subscription Entry 从 CSV 移除，但公开 SDK leaf 保留（#581/#679 先例）
3. checked-in catalog 行数和非 old 行数与本周基线一致，并仍按 meta key 排序
4. 12 个新增 Rust Contract Target 均 Resolved，且 HTTP method/path 与 catalog url 一致
"""

from __future__ import annotations

import csv
import tomllib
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

NEW_API_EXPECTATIONS = {
    "7711671141139844044": {
        "name": "获取入职流程列表",
        "bizTag": "feishu_people",
        "meta.Project": "corehr",
        "meta.Version": "v2",
        "meta.Resource": "onboarding_flow",
        "meta.Name": "list",
        "fullPath": "/document/uAjLw4CM/ukTMukTMukTM/corehr-v2/onboarding_flow/list",
        "url": "GET:/open-apis/corehr/v2/onboarding_flows",
    },
    "7649325964702632919": {
        "name": "加签/减签审批人",
        "bizTag": "feishu_people",
        "meta.Project": "corehr",
        "meta.Version": "v2",
        "meta.Resource": "pre_hire",
        "meta.Name": "add_or_remove_approver",
        "fullPath": "/document/uAjLw4CM/ukTMukTMukTM/corehr-v2/pre_hire/add_or_remove_approver",
        "url": "POST:/open-apis/corehr/v2/pre_hires/:pre_hire_id/add_or_remove_approver",
    },
    "7709381754305826087": {
        "name": "撤销被动解除补偿金业务单",
        "bizTag": "feishu_people",
        "meta.Project": "corehr",
        "meta.Version": "v2",
        "meta.Resource": "severance_pay",
        "meta.Name": "revoke",
        "fullPath": "/document/uAjLw4CM/ukTMukTMukTM/corehr-v2/severance_pay/revoke",
        "url": "POST:/open-apis/corehr/v2/severance_pays/revoke",
    },
    "7695747058686938325": {
        "name": "批量创建信任发件人",
        "bizTag": "mail",
        "meta.Project": "mail",
        "meta.Version": "v1",
        "meta.Resource": "user_mailbox.allow_sender",
        "meta.Name": "batch_create",
        "fullPath": "/document/uAjLw4CM/ukTMukTMukTM/reference/mail-v1/user_mailbox-allow_sender/batch_create",
        "url": "POST:/open-apis/mail/v1/user_mailboxes/:user_mailbox_id/allow_senders/batch_create",
    },
    "7695747058686987477": {
        "name": "批量删除信任发件人",
        "bizTag": "mail",
        "meta.Project": "mail",
        "meta.Version": "v1",
        "meta.Resource": "user_mailbox.allow_sender",
        "meta.Name": "batch_remove",
        "fullPath": "/document/uAjLw4CM/ukTMukTMukTM/reference/mail-v1/user_mailbox-allow_sender/batch_remove",
        "url": "POST:/open-apis/mail/v1/user_mailboxes/:user_mailbox_id/allow_senders/batch_remove",
    },
    "7695747058686921941": {
        "name": "获取信任发件人列表",
        "bizTag": "mail",
        "meta.Project": "mail",
        "meta.Version": "v1",
        "meta.Resource": "user_mailbox.allow_sender",
        "meta.Name": "list",
        "fullPath": "/document/uAjLw4CM/ukTMukTMukTM/reference/mail-v1/user_mailbox-allow_sender/list",
        "url": "GET:/open-apis/mail/v1/user_mailboxes/:user_mailbox_id/allow_senders",
    },
    "7695747058686971093": {
        "name": "批量创建拦截发件人",
        "bizTag": "mail",
        "meta.Project": "mail",
        "meta.Version": "v1",
        "meta.Resource": "user_mailbox.blocked_sender",
        "meta.Name": "batch_create",
        "fullPath": "/document/uAjLw4CM/ukTMukTMukTM/reference/mail-v1/user_mailbox-blocked_sender/batch_create",
        "url": "POST:/open-apis/mail/v1/user_mailboxes/:user_mailbox_id/blocked_senders/batch_create",
    },
    "7695747058686954709": {
        "name": "批量删除拦截发件人",
        "bizTag": "mail",
        "meta.Project": "mail",
        "meta.Version": "v1",
        "meta.Resource": "user_mailbox.blocked_sender",
        "meta.Name": "batch_remove",
        "fullPath": "/document/uAjLw4CM/ukTMukTMukTM/reference/mail-v1/user_mailbox-blocked_sender/batch_remove",
        "url": "POST:/open-apis/mail/v1/user_mailboxes/:user_mailbox_id/blocked_senders/batch_remove",
    },
    "7695747058686905557": {
        "name": "获取拦截发件人列表",
        "bizTag": "mail",
        "meta.Project": "mail",
        "meta.Version": "v1",
        "meta.Resource": "user_mailbox.blocked_sender",
        "meta.Name": "list",
        "fullPath": "/document/uAjLw4CM/ukTMukTMukTM/reference/mail-v1/user_mailbox-blocked_sender/list",
        "url": "GET:/open-apis/mail/v1/user_mailboxes/:user_mailbox_id/blocked_senders",
    },
    "7695747058687003861": {
        "name": "获取自动回复图片下载链接",
        "bizTag": "mail",
        "meta.Project": "mail",
        "meta.Version": "v1",
        "meta.Resource": "user_mailbox.setting",
        "meta.Name": "download_url_auto_reply_image",
        "fullPath": "/document/uAjLw4CM/ukTMukTMukTM/reference/mail-v1/user_mailbox-setting/download_url_auto_reply_image",
        "url": "GET:/open-apis/mail/v1/user_mailboxes/:user_mailbox_id/settings/auto_reply/images/download_url",
    },
    "7695747058687036629": {
        "name": "获取自动回复",
        "bizTag": "mail",
        "meta.Project": "mail",
        "meta.Version": "v1",
        "meta.Resource": "user_mailbox.setting",
        "meta.Name": "get_auto_reply",
        "fullPath": "/document/uAjLw4CM/ukTMukTMukTM/reference/mail-v1/user_mailbox-setting/get_auto_reply",
        "url": "GET:/open-apis/mail/v1/user_mailboxes/:user_mailbox_id/settings/auto_reply",
    },
    "7695747058687020245": {
        "name": "更新自动回复",
        "bizTag": "mail",
        "meta.Project": "mail",
        "meta.Version": "v1",
        "meta.Resource": "user_mailbox.setting",
        "meta.Name": "update_auto_reply",
        "fullPath": "/document/uAjLw4CM/ukTMukTMukTM/reference/mail-v1/user_mailbox-setting/update_auto_reply",
        "url": "PUT:/open-apis/mail/v1/user_mailboxes/:user_mailbox_id/settings/auto_reply",
    },
}

DELISTED_VC_IDS = {
    "7644841241633967051": "订阅会议变更事件",
    "7644841241633983435": "取消订阅会议变更事件",
}

VC_SDK_FILES = [
    REPO_ROOT / "crates" / "openlark-meeting" / "src" / "vc" / "vc" / "v1" / "meeting" / "subscription.rs",
    REPO_ROOT / "crates" / "openlark-meeting" / "src" / "vc" / "vc" / "v1" / "meeting" / "unsubscription.rs",
]

USER_MAILBOX_SENDER_LEAF_FILES = [
    REPO_ROOT / "crates" / "openlark-mail" / "src" / "mail" / "mail" / "v1" / "user_mailbox" / "allow_sender" / "batch_remove.rs",
    REPO_ROOT / "crates" / "openlark-mail" / "src" / "mail" / "mail" / "v1" / "user_mailbox" / "allow_sender" / "list.rs",
    REPO_ROOT / "crates" / "openlark-mail" / "src" / "mail" / "mail" / "v1" / "user_mailbox" / "blocked_sender" / "batch_create.rs",
    REPO_ROOT / "crates" / "openlark-mail" / "src" / "mail" / "mail" / "v1" / "user_mailbox" / "blocked_sender" / "batch_remove.rs",
]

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


class CatalogSync20261130Tests(unittest.TestCase):
    def test_checked_in_catalog_includes_new_corehr_and_mail_apis(self) -> None:
        rows = _load_csv_by_id()
        self.assertEqual(len(rows), CURRENT_CATALOG_ROW_COUNT)
        for api_id, expected in NEW_API_EXPECTATIONS.items():
            with self.subTest(api_id=api_id):
                self.assertIn(api_id, rows, f"缺少 API id={api_id}")
                row = rows[api_id]
                for field, value in expected.items():
                    self.assertEqual(row.get(field), value, f"id={api_id} field={field}")

    def test_delisted_vc_apis_are_removed_from_catalog_only(self) -> None:
        rows = _load_csv_by_id()
        for api_id, name in DELISTED_VC_IDS.items():
            with self.subTest(api_id=api_id):
                self.assertNotIn(api_id, rows, f"已下架 API 仍在 CSV: {name}")
        for path in VC_SDK_FILES:
            with self.subTest(path=str(path.relative_to(REPO_ROOT))):
                self.assertTrue(path.is_file(), f"公开 SDK leaf 不应删除: {path}")
                self.assertIn("Request", path.read_text(encoding="utf-8"))

    def test_catalog_row_counts_and_sorting(self) -> None:
        rows = _load_csv_rows()
        self.assertEqual(len(rows), CURRENT_CATALOG_ROW_COUNT)
        self.assertEqual(
            sum(1 for row in rows if row.get("meta.Version") != "old"),
            CURRENT_CATALOG_NON_OLD_ROW_COUNT,
        )
        keys = [_sort_key(row) for row in rows]
        self.assertEqual(keys, sorted(keys))

    def test_new_user_mailbox_sender_leaves_have_unit_tests(self) -> None:
        for path in USER_MAILBOX_SENDER_LEAF_FILES:
            with self.subTest(path=str(path.relative_to(REPO_ROOT))):
                self.assertTrue(path.is_file(), f"缺少公开 API leaf: {path}")
                self.assertIn(
                    "#[cfg(test)]",
                    path.read_text(encoding="utf-8"),
                    "新增公开 API leaf 必须自带单元测试",
                )

    def test_coverage_documentation_counts_match_catalog(self) -> None:
        rows = _load_csv_rows()
        coverage = tomllib.loads((REPO_ROOT / "tools" / "api_coverage.toml").read_text(encoding="utf-8"))
        crate_counts = {
            crate: sum(
                1
                for row in rows
                if row.get("meta.Version") != "old" and row.get("bizTag") in set(config["biz_tags"])
            )
            for crate, config in coverage["crates"].items()
        }
        biz_counts = {
            biz_tag: sum(
                1
                for row in rows
                if row.get("meta.Version") != "old" and row.get("bizTag") == biz_tag
            )
            for biz_tag in {"ccm", "base", "baike", "minutes"}
        }

        readme = (REPO_ROOT / "README.md").read_text(encoding="utf-8")
        agents = (REPO_ROOT / "AGENTS.md").read_text(encoding="utf-8")
        docs_agents = (REPO_ROOT / "crates" / "openlark-docs" / "AGENTS.md").read_text(encoding="utf-8")

        for crate in ("openlark-docs", "openlark-platform", "openlark-bot"):
            with self.subTest(crate=crate):
                self.assertIn(f"| {crate} | ✅ 完成 | {crate_counts[crate]} |", readme)
        self.assertIn(f"openlark-docs {crate_counts['openlark-docs']} 个 API", readme)
        self.assertIn(
            f"openlark-docs/        # 云文档和表格（{crate_counts['openlark-docs']} APIs，排除 old）",
            agents,
        )
        self.assertIn(f"**APIs**: {crate_counts['openlark-docs']} 个", docs_agents)
        self.assertIn(f"minutes/                  # 会议纪要 ({biz_counts['minutes']} APIs)", docs_agents)

    def test_new_contract_targets_are_resolved(self) -> None:
        identities = {
            entry.api_id: entry
            for entry in load_api_identities(REPO_ROOT / "api_list_export.csv")
        }
        resolver = compose(repository_root=REPO_ROOT)
        adapter = RustSourceContractAdapter(REPO_ROOT)

        for api_id in NEW_API_EXPECTATIONS:
            with self.subTest(api_id=api_id):
                self.assertIn(api_id, identities, f"catalog 缺少 API id={api_id}")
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
