#!/usr/bin/env python3
"""Add #[instrument] to functions listed in tracing-instrument.checklist.md."""

from __future__ import annotations

import re
import sys
from collections import defaultdict
from dataclasses import dataclass
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
CHECKLIST = ROOT / "verif/quality/tracing-instrument.checklist.md"

ITEM_RE = re.compile(
    r"^- \[ \] `([^`]+)` — `(src/[^`]+\.rs):(\d+)`"
)

SKIP_PARAM_NAMES = frozenset(
    {
        "binary_entry_files",
        "build",
        "cache",
        "conn",
        "connection",
        "ctx",
        "data",
        "err",
        "error",
        "file",
        "findings",
        "formatter",
        "inventory",
        "items",
        "key",
        "kind",
        "manifest",
        "msg",
        "options",
        "path",
        "report",
        "self",
        "snapshots",
        "source",
        "syntax",
        "ui",
        "workspace",
    }
)


@dataclass(frozen=True)
class Gap:
    qualified_name: str
    rel_path: str
    line: int


def parse_checklist(path: Path) -> list[Gap]:
    gaps: list[Gap] = []
    for raw in path.read_text(encoding="utf-8").splitlines():
        match = ITEM_RE.match(raw.strip())
        if not match:
            continue
        gaps.append(Gap(match.group(1), match.group(2), int(match.group(3))))
    return gaps


def local_fn_name(qualified_name: str) -> str:
    return qualified_name.rsplit("::", 1)[-1]


def find_fn_line(lines: list[str], target_line: int, qualified_name: str = "") -> int | None:
    idx = target_line - 1
    start = max(0, idx - 12)
    end = min(len(lines), idx + 12)
    expected_name = local_fn_name(qualified_name) if qualified_name else None
    candidates: list[tuple[int, bool, int]] = []

    for i in range(start, end):
        line = lines[i]
        stripped = line.strip()
        if stripped.startswith("//"):
            continue
        match = re.search(r"\bfn\s+([A-Za-z_]\w*)\s*(\(|<)", line)
        if not match:
            continue
        name_matches = expected_name is not None and match.group(1) == expected_name
        candidates.append((abs(i - idx), not name_matches, i))

    if not candidates:
        return None

    candidates.sort()
    return candidates[0][2]


def collect_attr_indices(lines: list[str], fn_idx: int) -> list[int]:
    indices: list[int] = []
    i = fn_idx - 1
    while i >= 0:
        stripped = lines[i].strip()
        if stripped.startswith("#["):
            indices.insert(0, i)
            i -= 1
            continue
        if stripped == "" or stripped.startswith("///") or stripped.startswith("//"):
            i -= 1
            continue
        break
    return indices


def has_instrument(lines: list[str], fn_idx: int) -> bool:
    for idx in collect_attr_indices(lines, fn_idx):
        if "instrument" in lines[idx]:
            return True
    return False


def signature_text(lines: list[str], fn_idx: int) -> str:
    chunks: list[str] = []
    for i in range(fn_idx, min(fn_idx + 24, len(lines))):
        chunks.append(lines[i])
        joined = " ".join(chunks)
        if "{" in lines[i] or joined.count("(") <= joined.count(")"):
            if "(" in joined and ")" in joined:
                return joined
    return " ".join(chunks)


def extract_fn_param_blob(signature: str) -> str | None:
    match = re.search(r"\bfn\s+[A-Za-z_]\w*\s*\(", signature)
    if not match:
        return None
    start = match.end()
    depth = 1
    i = start
    while i < len(signature) and depth > 0:
        ch = signature[i]
        if ch == "(":
            depth += 1
        elif ch == ")":
            depth -= 1
        i += 1
    if depth != 0:
        return None
    return signature[start : i - 1]


def parse_param_names(signature: str) -> list[str]:
    params_blob = extract_fn_param_blob(signature)
    if params_blob is None:
        return []
    names: list[str] = []
    for raw_param in split_params(params_blob):
        param = " ".join(raw_param.split())
        if not param:
            continue
        if param in {"&self", "&mut self", "self"} or param.endswith(" self"):
            names.append("self")
            continue
        name_match = re.match(r"(?:mut\s+)?([A-Za-z_]\w*)\s*:", param)
        if name_match:
            names.append(name_match.group(1))
    return names


def split_params(blob: str) -> list[str]:
    parts: list[str] = []
    current: list[str] = []
    depth_angle = 0
    depth_paren = 0
    for ch in blob:
        if ch == "<":
            depth_angle += 1
        elif ch == ">":
            depth_angle = max(0, depth_angle - 1)
        elif ch == "(":
            depth_paren += 1
        elif ch == ")":
            depth_paren = max(0, depth_paren - 1)
        elif ch == "," and depth_angle == 0 and depth_paren == 0:
            parts.append("".join(current))
            current = []
            continue
        current.append(ch)
    if current:
        parts.append("".join(current))
    return parts


def build_instrument_line(param_names: list[str], indent: str) -> str:
    skip = [name for name in param_names if name in SKIP_PARAM_NAMES]
    if skip:
        return f"{indent}#[instrument(skip({', '.join(skip)}))]"
    return f"{indent}#[instrument]"


def insert_after_track_caller(lines: list[str], attr_indices: list[int]) -> int:
    for idx in reversed(attr_indices):
        if "track_caller" in lines[idx]:
            return idx + 1
    if attr_indices:
        return attr_indices[0]
    return -1


def ensure_use_instrument(lines: list[str]) -> list[str]:
    joined = "\n".join(lines)
    if re.search(r"\buse\s+tracing::instrument\s*;", joined) or "#[tracing::instrument" in joined:
        return lines

    insert_at = 0
    i = 0
    while i < len(lines):
        stripped = lines[i].strip()
        if stripped.startswith("#!") or stripped.startswith("//!") or stripped == "":
            insert_at = i + 1
            i += 1
            continue
        if stripped.startswith("#["):
            insert_at = i + 1
            i += 1
            continue
        if stripped.startswith("use "):
            while i < len(lines) and ";" not in lines[i]:
                i += 1
            insert_at = i + 1
            i += 1
            continue
        break

    return lines[:insert_at] + ["use tracing::instrument;"] + lines[insert_at:]


def apply_gap(lines: list[str], gap: Gap) -> bool:
    fn_idx = find_fn_line(lines, gap.line, gap.qualified_name)
    if fn_idx is None:
        print(f"WARN: no fn near {gap.rel_path}:{gap.line} ({gap.qualified_name})", file=sys.stderr)
        return False
    if has_instrument(lines, fn_idx):
        return False

    attr_indices = collect_attr_indices(lines, fn_idx)
    indent = re.match(r"^(\s*)", lines[fn_idx]).group(1)
    if attr_indices:
        indent = re.match(r"^(\s*)", lines[attr_indices[0]]).group(1)

    param_names = parse_param_names(signature_text(lines, fn_idx))
    instrument_line = build_instrument_line(param_names, indent)

    insert_at = insert_after_track_caller(lines, attr_indices)
    if insert_at < 0:
        insert_at = fn_idx

    lines.insert(insert_at, instrument_line)
    return True


def main() -> int:
    gaps = parse_checklist(CHECKLIST)
    if not gaps:
        print("No open checklist items found.", file=sys.stderr)
        return 1

    by_file: dict[str, list[Gap]] = defaultdict(list)
    for gap in gaps:
        by_file[gap.rel_path].append(gap)

    changed_files = 0
    changed_fns = 0
    for rel_path, file_gaps in sorted(by_file.items()):
        path = ROOT / rel_path
        lines = path.read_text(encoding="utf-8").splitlines()
        file_gaps_sorted = sorted(file_gaps, key=lambda gap: gap.line, reverse=True)
        file_changed = False
        for gap in file_gaps_sorted:
            if apply_gap(lines, gap):
                changed_fns += 1
                file_changed = True
        if file_changed:
            lines = ensure_use_instrument(lines)
            path.write_text("\n".join(lines) + "\n", encoding="utf-8")
            changed_files += 1

    print(f"Updated {changed_fns} functions across {changed_files} files.")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
