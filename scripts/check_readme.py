#!/usr/bin/env python3
"""Fail-closed README freshness checks for ACE."""
from __future__ import annotations

import json
import os
import re
import subprocess
import sys
import tomllib
import urllib.request
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
README = ROOT / "README.md"
CARGO = ROOT / "Cargo.toml"
BEGIN_PRODUCT = "<!-- BEGIN AUTO-PRODUCT -->"
END_PRODUCT = "<!-- END AUTO-PRODUCT -->"
BEGIN_RELEASE = "<!-- BEGIN AUTO-RELEASE -->"
END_RELEASE = "<!-- END AUTO-RELEASE -->"


def fail(message: str) -> None:
    print(f"README CHECK FAILED: {message}", file=sys.stderr)
    raise SystemExit(1)


def block(text: str, begin: str, end: str, label: str) -> str:
    if text.count(begin) != 1 or text.count(end) != 1:
        fail(f"{label}: expected exactly one matching marker pair")
    start = text.index(begin)
    finish = text.index(end)
    if finish <= start:
        fail(f"{label}: markers are out of order")
    return text[start : finish + len(end)]


def changed_files() -> set[str]:
    before = os.environ.get("BEFORE_SHA", "")
    after = os.environ.get("GITHUB_SHA", "")
    if not before or not after or set(before) == {"0"}:
        return set()
    result = subprocess.run(
        ["git", "diff", "--name-only", f"{before}...{after}"],
        cwd=ROOT, text=True, capture_output=True, check=False,
    )
    if result.returncode:
        fail(f"cannot inspect changed files: {result.stderr.strip()}")
    return {line.strip() for line in result.stdout.splitlines() if line.strip()}


def latest_release() -> dict:
    request = urllib.request.Request(
        "https://api.github.com/repos/angelicka444-gif/adaptive-copy-engine/releases/latest",
        headers={
            "Accept": "application/vnd.github+json",
            "X-GitHub-Api-Version": "2022-11-28",
            "User-Agent": "ACE-README-Freshness-Check",
        },
    )
    token = os.environ.get("GH_TOKEN")
    if token:
        request.add_header("Authorization", f"Bearer {token}")
    try:
        with urllib.request.urlopen(request, timeout=20) as response:
            return json.load(response)
    except Exception as exc:
        fail(f"GitHub latest Release API request failed: {exc}")


def main() -> None:
    try:
        manifest = tomllib.loads(CARGO.read_text(encoding="utf-8"))
        version = manifest["package"]["version"]
    except Exception as exc:
        fail(f"cannot read canonical Cargo version: {exc}")

    readme = README.read_text(encoding="utf-8")
    product = block(readme, BEGIN_PRODUCT, END_PRODUCT, "product block")
    release_block = block(readme, BEGIN_RELEASE, END_RELEASE, "release block")

    expected_version = f"**Версия исходников:** `{version}`"
    if expected_version not in product:
        fail(f"product block does not show Cargo.toml version {version}")

    required = [
        "stable Rust", "Windows Explorer", "GUI", "CLI",
        "ограниченным параллельным копированием",
        "Hosted Windows CI не заменяет",
    ]
    for phrase in required:
        if phrase not in readme:
            fail(f"README is missing required product/limitation statement: {phrase}")

    release = latest_release()
    tag = release.get("tag_name")
    url = release.get("html_url")
    if not tag or not url:
        fail("latest published Release has no tag or URL")
    if tag not in release_block or url not in release_block:
        fail(f"README release block does not match latest published Release {tag}")

    assets = release.get("assets") or []
    for asset in assets:
        asset_url = asset.get("browser_download_url")
        if asset_url and asset_url not in release_block:
            fail(f"README release block is missing real asset link: {asset.get('name')}")

    changed = changed_files()
    product_prefixes = (
        "src/", "tests/", "installer/", "assets/", ".github/workflows/",
        "scripts/", "Cargo.toml", "Cargo.lock", "build.rs",
    )
    product_changed = any(
        path.startswith(product_prefixes) for path in changed
    )
    if product_changed and "README.md" not in changed:
        fail("product/source/CI files changed without README.md in the same push")

    print(
        f"README freshness PASS: Cargo {version}; latest Release {tag}; "
        f"{len(assets)} real assets; {len(changed)} changed files."
    )


if __name__ == "__main__":
    main()
