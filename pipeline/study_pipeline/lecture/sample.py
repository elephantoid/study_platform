"""Owner label sheet (decision 5): stratified sample of judged claims, and the metrics from the labels.

Strata (design report §6.2):
  kept       random 150 (all if fewer)
  disagree   every claim the two judges split on (one supported) — always all
  dropped    random 60 of the other judge-dropped claims (all if fewer)
Deterministic: the sample depends only on the input ledgers and the seed.

The sheet never shows the pipeline's verdicts, the stratum or the judges' reasons: a label anchored
on the model's answer measures nothing (GRADER R1). The owner sees the Korean sentence, the cited
transcript lines and a video link, and writes O / X / P:
  O  the cited lines state it      X  they do not (or contradict it)      P  partly
P counts as "not supported" for precision, the same bar as the judges.

Files (RAW_DIR/work/labels/<name>/, never committed: the sheet quotes the transcript):
  sheet.md   one card per item with a "판정:" line to fill in (O/X/P)
  sheet.csv  the same items, `label` column empty, for a spreadsheet
  key.json   sampleId -> claim id, stratum, status, population sizes (do not open while labelling)
Labels are read back from either filled file.
"""

import csv
import hashlib
import io
import json
import math
import random
import re
from pathlib import Path

from .. import config
from .pack import cue_index

N_KEPT = 150
N_DROPPED = 60
LABELS = {"O", "X", "P"}


def _stratum(c: dict) -> str | None:
    if c["status"] == "kept":
        return "kept"
    if c["status"] == "dropped" and c.get("judges"):
        return "disagree" if "judges-disagree" in c.get("dropReasons", []) else "dropped"
    return None


def build(items: list[tuple[dict, dict]], n_kept: int = N_KEPT, n_dropped: int = N_DROPPED, seed: int = 0) -> dict:
    """items: [(judged ledger, pack)]. Returns {"rows": [...], "key": {...}}."""
    pool: dict[str, list] = {"kept": [], "disagree": [], "dropped": []}
    for led, pk in items:
        for c in led["claims"]:
            if (s := _stratum(c)) is not None:
                pool[s].append((led, pk, c))
    rng = random.Random(seed)
    for v in pool.values():
        v.sort(key=lambda x: x[2]["id"])
    chosen = (
        [("kept", x) for x in rng.sample(pool["kept"], min(n_kept, len(pool["kept"])))]
        + [("disagree", x) for x in pool["disagree"]]
        + [("dropped", x) for x in rng.sample(pool["dropped"], min(n_dropped, len(pool["dropped"])))]
    )
    rng.shuffle(chosen)  # strata mixed so position gives nothing away
    rows, key = [], {}
    for n, (stratum, (led, pk, c)) in enumerate(chosen, 1):
        sid = f"S{n:03d}"
        rows.append({"sampleId": sid, "lectureId": led["lectureId"], "textKo": c["textKo"],
                     "evidence": evidence(pk, c), "link": link(pk, c), "label": ""})
        key[sid] = {"claimId": c["id"], "lectureId": led["lectureId"], "stratum": stratum, "status": c["status"]}
    population = {k: len(v) for k, v in pool.items()}
    return {"rows": rows, "key": {"items": key, "population": population, "seed": seed}}


def evidence(pk: dict, c: dict) -> str:
    lines = []
    for x in c["cites"]:
        if "from" not in x:
            continue
        i, j = cue_index(x["from"]), cue_index(x["to"])
        if i and j and 1 <= i <= j <= len(pk["cues"]):
            lines += [f"[{q['id']} {int(q['s']) // 60:02d}:{int(q['s']) % 60:02d}] {q['t']}" for q in pk["cues"][i - 1:j]]
    return "\n".join(lines)


def link(pk: dict, c: dict) -> str:
    x = next((x for x in c["cites"] if "from" in x), None)
    i = cue_index(x["from"]) if x else None
    t = int(pk["cues"][i - 1]["s"]) if i and 1 <= i <= len(pk["cues"]) else 0
    return f"https://www.youtube.com/watch?v={pk.get('videoId')}&t={t}s" if pk.get("videoId") else ""


def write(sheet: dict, name: str, root: Path | None = None) -> Path:
    if not re.fullmatch(r"[a-z0-9][a-z0-9-]{0,60}", name):
        raise ValueError(f"bad sheet name {name!r}")
    d = (root or config.RAW_DIR) / "work" / "labels" / name
    d.mkdir(parents=True, exist_ok=True)
    md = ["# 강의 문장 라벨 시트",
          "",
          "각 카드의 한국어 문장이 아래 자막 줄(인용 구간)에 **말해졌는지**만 본다. 맞는 말이어도 자막에 없으면 X.",
          "`판정:` 뒤에 O(자막이 말함) / X(말하지 않음·반대) / P(일부만) 중 하나를 적는다. 비워 두면 미라벨.",
          ""]
    for r in sheet["rows"]:
        ev = "\n".join(f"    {ln}" for ln in r["evidence"].splitlines()) or "    (인용 없음)"
        md += [f"## {r['sampleId']} · {r['lectureId']}", "", f"> {r['textKo']}", "", ev, "",
               f"영상: {r['link']}", "", "판정: ", ""]
    (d / "sheet.md").write_text("\n".join(md))
    buf = io.StringIO()
    w = csv.DictWriter(buf, fieldnames=["sampleId", "lectureId", "textKo", "evidence", "link", "label"])
    w.writeheader()
    w.writerows(sheet["rows"])
    (d / "sheet.csv").write_text(buf.getvalue())
    (d / "key.json").write_text(json.dumps(sheet["key"], ensure_ascii=False, indent=1, sort_keys=True) + "\n")
    return d


def read_labels(path: Path) -> dict[str, str]:
    """sampleId -> O/X/P from a filled sheet.md or sheet.csv. Blank or unknown values are skipped."""
    text = path.read_text()
    out = {}
    if path.suffix == ".csv":
        for row in csv.DictReader(io.StringIO(text)):
            v = (row.get("label") or "").strip().upper()
            if v in LABELS:
                out[row["sampleId"]] = v
        return out
    current = None
    for line in text.splitlines():
        if m := re.match(r"^## ([SA]\d{3,})\b", line):
            current = m.group(1)
        elif current and (m := re.match(r"^판정\s*[:：]\s*([OXPoxp])\s*$", line.strip())):
            out[current] = m.group(1).upper()
    return out


def wilson(k: int, n: int, z: float = 1.96) -> tuple[float, float]:
    if n == 0:
        return (0.0, 1.0)
    p = k / n
    d = 1 + z * z / n
    c = (p + z * z / (2 * n)) / d
    h = z * math.sqrt(p * (1 - p) / n + z * z / (4 * n * n)) / d
    return (max(0.0, c - h), min(1.0, c + h))


def metrics(key: dict, labels: dict[str, str]) -> dict:
    """Precision of kept, over-drop of dropped, and unsupported-detection recall (population-weighted)."""
    by: dict[str, list[str]] = {"kept": [], "disagree": [], "dropped": []}
    for sid, item in key["items"].items():
        if sid in labels:
            by[item["stratum"]].append(labels[sid])
    pop = key["population"]

    def rate(vals, good):
        k, n = sum(v in good for v in vals), len(vals)
        lo, hi = wilson(k, n)
        return {"k": k, "n": n, "rate": round(k / n, 4) if n else None, "ci95": [round(lo, 4), round(hi, 4)]}

    kept_ok = rate(by["kept"], {"O"})
    dropped_all = by["disagree"] + by["dropped"]
    over_drop = rate(dropped_all, {"O"})
    # Estimated count of unsupported claims in each population, from the sampled rate.
    def est_bad(vals, size):
        return (sum(v != "O" for v in vals) / len(vals)) * size if vals else None
    bad_kept = est_bad(by["kept"], pop["kept"])
    bad_dis = est_bad(by["disagree"], pop["disagree"])
    bad_drop = est_bad(by["dropped"], pop["dropped"])
    recall = None
    if None not in (bad_kept, bad_drop) and (bad_kept + bad_drop + (bad_dis or 0)) > 0:
        caught = bad_drop + (bad_dis or 0)
        recall = round(caught / (caught + bad_kept), 4)
    return {
        "labelled": sum(len(v) for v in by.values()), "sampled": len(key["items"]), "population": pop,
        "keptPrecision": kept_ok, "overDrop": over_drop, "disagreeSupported": rate(by["disagree"], {"O"}),
        "unsupportedRecall": recall,
        "target": {"keptPrecisionLowerBound": 0.97, "unsupportedRecall": 0.95, "overDrop": 0.20},
    }


def sheet_name(paths: list[Path]) -> str:
    return "s-" + hashlib.sha256("\n".join(sorted(str(p) for p in paths)).encode()).hexdigest()[:10]
