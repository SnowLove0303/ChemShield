#!/usr/bin/env python3
"""Deterministically generate or verify schemas/manifest.json for L1 online sync."""

from __future__ import annotations

import argparse
import hashlib
import json
from datetime import datetime, timezone
from pathlib import Path


def ensure_lf(path: Path, check_only: bool) -> bytes:
    raw = path.read_bytes()
    if b"\r\n" in raw:
        if check_only:
            raise ValueError(f"CRLF line endings detected in {path} (must be LF to match GitHub Raw SHA-256)")
        raw = raw.replace(b"\r\n", b"\n")
        path.write_bytes(raw)
    return raw


def file_sha256(path: Path, check_only: bool = False) -> str:
    raw = ensure_lf(path, check_only=check_only)
    return hashlib.sha256(raw).hexdigest()


def build_manifest(root: Path, existing_generated_at: str | None = None, check_only: bool = False) -> dict:
    reg_dir = root / "schemas" / "regulations"
    reg_files = sorted(reg_dir.glob("*.json"))
    regulations = []

    for reg_path in reg_files:
        payload = json.loads(reg_path.read_text(encoding="utf-8"))
        reg = payload["regulation"]
        regulations.append(
            {
                "code": reg["code"],
                "name_zh": reg["name_zh"],
                "version": reg["version"],
                "rule_count": len(payload.get("rules", [])),
                "path": reg_path.relative_to(root).as_posix(),
                "sha256": file_sha256(reg_path, check_only=check_only),
            }
        )

    catalog_path = root / "schemas" / "catalogs" / "iecsc_cas_catalog.tsv"
    line_count = sum(1 for line in catalog_path.read_text(encoding="utf-8").splitlines() if line.strip())

    sources_dir = root / "schemas" / "sources"
    sources = []
    if sources_dir.is_dir():
        for src_path in sorted(sources_dir.glob("*.md")):
            sha = file_sha256(src_path, check_only=check_only)
            sources.append(
                {
                    "code": src_path.stem.upper(),
                    "path": src_path.relative_to(root).as_posix(),
                    "sha256": sha,
                    "bytes": src_path.stat().st_size,
                }
            )

    return {
        "schema_version": "1.0",
        "generated_at": existing_generated_at or datetime.now(timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ"),
        "catalog": {
            "path": catalog_path.relative_to(root).as_posix(),
            "sha256": file_sha256(catalog_path, check_only=check_only),
            "line_count": line_count,
        },
        "regulations": regulations,
        "sources": sources,
    }


def main() -> int:
    parser = argparse.ArgumentParser(description="Generate or check schemas/manifest.json")
    parser.add_argument("--check", action="store_true", help="Verify manifest matches files on disk")
    args = parser.parse_args()

    root = Path(__file__).resolve().parents[1]
    manifest_path = root / "schemas" / "manifest.json"

    if args.check:
        if not manifest_path.is_file():
            print("ERROR: schemas/manifest.json does not exist")
            return 1
        current = json.loads(manifest_path.read_text(encoding="utf-8"))
        expected = build_manifest(root, existing_generated_at=current.get("generated_at"), check_only=True)
        if (
            current.get("catalog") != expected["catalog"]
            or current.get("regulations") != expected["regulations"]
            or current.get("sources", []) != expected["sources"]
        ):
            print("ERROR: schemas/manifest.json is out of sync with schemas/ files. Re-run scripts/generate_manifest.py")
            return 1
        print(
            f"OK: manifest.json verified ({len(expected['regulations'])} regulations, "
            f"{len(expected['sources'])} source docs, catalog {expected['catalog']['line_count']} lines)"
        )
        return 0

    manifest = build_manifest(root)
    with manifest_path.open("w", encoding="utf-8", newline="\n") as fh:
        fh.write(json.dumps(manifest, ensure_ascii=False, indent=2) + "\n")
    print(
        f"Generated {manifest_path} ({len(manifest['regulations'])} regulations, "
        f"{len(manifest['sources'])} source docs, catalog {manifest['catalog']['line_count']} lines)"
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
