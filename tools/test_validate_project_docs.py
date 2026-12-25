"""Regression tests for CURRENT_STATE.md date formats."""

import unittest
from datetime import date

from validate_project_docs import extract_update_date


class UpdateDateTests(unittest.TestCase):
    def test_accepts_legacy_update_date(self):
        state = "**Последняя актуализация:** 2026-12-24"
        self.assertEqual(extract_update_date(state), date(2026, 12, 24))

    def test_accepts_current_snapshot_heading_with_following_prose(self):
        state = "> **Актуальный снимок на 2026-12-25.** Этот раздел — сводка."
        self.assertEqual(extract_update_date(state), date(2026, 12, 25))

    def test_accepts_current_quoted_update_date_with_following_prose(self):
        state = "> **Последняя актуализация: 2026-12-25.** Этот раздел — сводка."
        self.assertEqual(extract_update_date(state), date(2026, 12, 25))

    def test_rejects_missing_date(self):
        self.assertIsNone(extract_update_date("# Текущее состояние ACE"))

    def test_rejects_invalid_date(self):
        state = "> **Последняя актуализация: 2026-13-40.** пояснение"
        with self.assertRaises(ValueError):
            extract_update_date(state)


if __name__ == "__main__":
    unittest.main()
