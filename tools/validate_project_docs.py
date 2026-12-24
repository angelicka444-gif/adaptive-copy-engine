#!/usr/bin/env python3
"""Validate the minimum project-memory files required for safe handover."""

from pathlib import Path
import sys
from datetime import date

ROOT = Path(__file__).resolve().parents[1]
REQUIRED = (
    "README.md",
    "AGENTS.md",
    "AI_CONTEXT.md",
    "PROJECT_MEMORY.md",
    "REQUIREMENTS.md",
    "CURRENT_STATE.md",
    "ROADMAP.md",
    "DECISIONS.md",
    "WORK_LOG.md",
    "TESTING.md",
    "RELEASES.md",
    "SECURITY.md",
    "BACKUP_AND_RECOVERY.md",
)

def main() -> int:
    missing = []
    empty = []
    for relative in REQUIRED:
        path = ROOT / relative
        if not path.is_file():
            missing.append(relative)
        elif not path.read_text(encoding="utf-8").strip():
            empty.append(relative)

    if missing or empty:
        if missing:
            print("Missing required files:")
            for item in missing:
                print(f"  - {item}")
        if empty:
            print("Empty required files:")
            for item in empty:
                print(f"  - {item}")
        return 1

    context = (ROOT / "AI_CONTEXT.md").read_text(encoding="utf-8")
    state = (ROOT / "CURRENT_STATE.md").read_text(encoding="utf-8")
    if "adaptive-copy-engine" not in context:
        print("AI_CONTEXT.md does not identify the repository.")
        return 1
    date_line = next(
        (line for line in state.splitlines()
         if line.startswith("**Последняя актуализация:**")),
        None,
    )
    if date_line is None:
        print("CURRENT_STATE.md has no 'Последняя актуализация' date.")
        return 1
    date_text = date_line.partition(":**")[2].strip()
    try:
        date.fromisoformat(date_text)
    except ValueError:
        print("CURRENT_STATE.md contains an invalid update date.")
        return 1

    print(f"Project documentation OK ({len(REQUIRED)} required files).")
    return 0

if __name__ == "__main__":
    sys.exit(main())
