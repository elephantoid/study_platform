#!/usr/bin/env python3
"""Stand-in for the ai-harness `ai` CLI in tests. Deterministic; never calls a model.

FAKE_AI_MODE: ok (default) | garbage | fail | flaky | samefamily | ratelimit (review only)
FAKE_AI_LOG:  file; one line per model call ("<role>")
Sentence markers: NOPE -> both unsupported; SPLIT -> review supported, plan partial; DROPME -> omitted.
"""
import json
import os
import re
import sys

args = sys.argv[1:]
mode = os.environ.get("FAKE_AI_MODE", "ok")
if args[:1] == ["doctor"]:
    sys.exit(0 if mode != "sick" else 1)
if args[:1] == ["stat"]:  # pools: FAKE_AI_STAT overrides; default every pool empty
    print(os.environ.get("FAKE_AI_STAT", "  agy-claude   5시간 0/24   주간 0/120\n  agy-gemini   5시간 0/60   주간 0/500\n"
                                         "  codex        5시간 0/40   주간 0/240\n  claude-max   5시간 0/16   주간 0/80"))
    sys.exit(0)
role = args[0]
prompt = sys.stdin.read()
log = os.environ.get("FAKE_AI_LOG")
if log:
    with open(log, "a") as f:
        f.write(role + "\n")
    n = sum(1 for _ in open(log))
else:
    n = 1
if mode == "ratelimit" and role == "review":
    sys.stderr.write("벤더 한도 rate limit\n")
    sys.exit(1)
if mode == "fail" or (mode == "flaky" and n % 2 == 1):
    sys.stderr.write("error backend timed out\n")
    sys.exit(1)
backend, model = {"review": ("antigravity", "gemini-4-carbon"), "plan": ("codex", "gpt-6.2-sol"),
                  "scout": ("codex", "gpt-6-luna")}[role]
if "--model" in args:
    m = args[args.index("--model") + 1]
    # ai-harness: agy model names on antigravity, gpt-* on codex; FAKE_AI_AGY_FULL moves claude to the claude backend
    backend = "codex" if m.startswith("gpt") else ("claude" if os.environ.get("FAKE_AI_AGY_FULL") else "antigravity")
    model = m
if mode == "samefamily":
    backend, model = "antigravity", "gemini-4-carbon"
if "You fix Korean study-note sentences" in prompt:  # repair
    out = []
    for sid, text in re.findall(r"^- id (\S+): (.*)$", prompt, re.M):
        block = prompt.split(f"- id {sid}:", 1)[1].split("\n- id ", 1)[0]
        cue = re.search(r"\[(c\d{4,}) ", block).group(1)
        out.append({"id": sid, "textKo": None if "NULL" in text else "고친 문장이다.", "cites": [{"from": cue, "to": cue}]})
    print(json.dumps({"text": json.dumps(out, ensure_ascii=False), "status": "SUCCESS", "backend": backend, "model": model, "callId": f"fake-{n}"}))
    sys.exit(0)
if "auditing Korean study-note" in prompt:  # labeler / verifier
    out = []
    for sid, text in re.findall(r"^- id (\S+): (.*)$", prompt, re.M):
        lab = "X" if "NOPE" in text or ("FLIP" in text and "sonnet" in model) else "O"
        out.append({"id": sid, "label": lab, "evidence": [], "confidence": 0.5 if "LOWC" in text else 0.9, "why": "t"})
    print(json.dumps({"text": json.dumps(out), "status": "SUCCESS", "backend": backend, "model": model, "callId": f"fake-{n}"}))
    sys.exit(0)
if "Korean study notes" in prompt:  # drafter
    cues = re.findall(r"^\[(c\d{4,}) ", prompt, re.M)
    if mode == "garbage":
        out = "sorry"
    else:
        out = json.dumps([
            {"kind": "summary", "textKo": "이 챕터는 구성 요소를 다룬다.", "cites": [{"from": cues[0], "to": cues[0]}]},
            {"kind": "note", "textKo": "에이전트 구성 요소는 다섯 가지다.", "cites": [{"from": cues[1], "to": cues[min(3, len(cues) - 1)]}]},
            {"kind": "note", "textKo": "NOPE 인용 없는 일반론이다.", "cites": []},
        ], ensure_ascii=False)
    print(json.dumps({"text": out, "status": "SUCCESS", "backend": backend, "model": model, "callId": f"fake-{n}"}))
    sys.exit(0)
items = []
# judge@3 quote: the first 5 words of the claim's first cited cue (BADQUOTE -> words not in the excerpt)
excerpt = prompt.split(":excerpt>>", 1)[-1]
for cid, first, text in re.findall(r"^- id (\S+) \(cites (c\d{4,})[^)]*\): (.*)$", prompt, re.M):
    ex = re.search(rf"^\[{first}\] (.*)$", excerpt, re.M)
    good_quote = " ".join((ex.group(1) if ex else "").split()[:5])
    if "DROPME" in text:
        continue
    v = "supported"
    if "NOPE" in text:
        v = "unsupported"
    elif "SPLIT" in text and role == "plan":
        v = "partial"
    quote = "made up words never said here" if "BADQUOTE" in text else good_quote
    items.append({"id": cid, "verdict": v, "why": "테스트", "quote": quote if v == "supported" else ""})
text = "not json at all" if mode == "garbage" else "```json\n" + json.dumps(items, ensure_ascii=False) + "\n```"
print(json.dumps({"text": text, "status": "SUCCESS", "backend": backend, "model": model, "callId": f"fake-{n}"}))
