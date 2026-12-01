"""Claims ledger (lecture-claims@1): load, validate, and the rules JSON Schema cannot express."""

import json
from functools import lru_cache
from pathlib import Path

import jsonschema

from ..config import ROOT

SCHEMA_PATH = ROOT / "pipeline" / "schemas" / "lecture-claims.schema.json"
VERSION = "lecture-claims@1"


@lru_cache(maxsize=1)
def _validator() -> jsonschema.Draft202012Validator:
    return jsonschema.Draft202012Validator(json.loads(SCHEMA_PATH.read_text()))


def validate(ledger: dict) -> list[str]:
    errors = [f"{'/'.join(map(str, e.absolute_path)) or '<root>'}: {e.message}" for e in _validator().iter_errors(ledger)]
    if errors:
        return errors
    seen: set[str] = set()
    lid = ledger["lectureId"]
    for c in ledger["claims"]:
        if c["id"] in seen:
            errors.append(f"claim {c['id']}: duplicate id")
        seen.add(c["id"])
        if not c["id"].startswith(lid + "-"):
            errors.append(f"claim {c['id']}: id is not under lecture {lid}")
        if c["segmentId"] and not c["segmentId"].startswith(lid + "-s"):
            errors.append(f"claim {c['id']}: segment {c['segmentId']} is not in lecture {lid}")
        if c["status"] == "kept":
            # Owner decision 2: two judges of *different* families, both supported.
            fams = {j["family"] for j in c.get("judges") or [] if j["verdict"] == "supported"}
            if len(fams) < 2:
                errors.append(f"claim {c['id']}: kept needs supported verdicts from two different model families")
            if c["kind"] == "lecture" and not any("from" in x for x in c["cites"]):
                errors.append(f"claim {c['id']}: kept lecture claim has no cue citation")
    return errors


def load(path: Path) -> dict:
    ledger = json.loads(path.read_text())
    if errs := validate(ledger):
        raise ValueError(f"{path}: invalid ledger:\n  " + "\n  ".join(errs[:20]))
    return ledger


def dump(ledger: dict) -> str:
    return json.dumps(ledger, ensure_ascii=False, indent=1, sort_keys=True) + "\n"
