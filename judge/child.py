"""Runs candidate code for judge.py in a throwaway process. Started as `python3 -I -S -B child.py <limits>`
in an empty temp dir with an empty environment.

Reads `input.json` ({code, entry, inputs}), lowers its own rlimits first (they cannot be raised
again), runs the code, calls `entry(*args)` for every input and writes one JSON line per input to
`result.jsonl`: {"ok": value} or {"error": "..."}, or a single {"compileError": "..."}. It never
sees the expected values. Candidate prints go to /dev/null.
"""

import copy
import json
import os
import resource
import signal
import sys
import traceback


def _limit(name: str, value: int) -> None:
    kind = getattr(resource, name, None)
    if kind is None:
        return
    try:
        resource.setrlimit(kind, (value, value))
    except (ValueError, OSError):
        pass  # macOS dev runs cannot set some limits; the container can


def _describe(e: BaseException) -> str:
    line = next((f.lineno for f in reversed(traceback.extract_tb(e.__traceback__)) if f.filename == "solution.py"), None)
    where = f" ({line}번째 줄)" if line else ""
    return f"{type(e).__name__}: {e}{where}"[:300]


def main() -> None:
    limits = json.loads(sys.argv[1])
    _limit("RLIMIT_CPU", limits["cpu"])
    _limit("RLIMIT_AS", limits["memory"])
    _limit("RLIMIT_FSIZE", limits["file"])
    _limit("RLIMIT_NOFILE", 32)
    _limit("RLIMIT_CORE", 0)
    # Writes past the file limit raise OSError instead of killing the process.
    signal.signal(signal.SIGXFSZ, signal.SIG_IGN)
    with open("input.json", encoding="utf-8") as f:
        job = json.load(f)
    os.remove("input.json")
    out = open("result.jsonl", "w", encoding="utf-8", buffering=1)  # noqa: SIM115 — kept open for the run
    null = open(os.devnull, "w")  # noqa: SIM115
    sys.stdout = null
    sys.stdin = open(os.devnull)  # noqa: SIM115

    ns = {"__name__": "solution"}
    try:
        exec(compile(job["code"], "solution.py", "exec"), ns)
    except BaseException as e:  # noqa: BLE001 — SyntaxError, SystemExit, anything at import time
        out.write(json.dumps({"compileError": _describe(e)}, ensure_ascii=False) + "\n")
        return
    fn = ns.get(job["entry"])
    if not callable(fn):
        out.write(json.dumps({"compileError": f"{job['entry']} 함수가 없습니다"}, ensure_ascii=False) + "\n")
        return
    for args in job["inputs"]:
        try:
            value = fn(*copy.deepcopy(args))
            line = json.dumps({"ok": value}, ensure_ascii=False, allow_nan=False)
        except (TypeError, ValueError) as e:
            # Either the call failed or the value is not JSON data (a set, a custom object).
            line = json.dumps({"error": _describe(e)}, ensure_ascii=False)
        except BaseException as e:  # noqa: BLE001 — RecursionError, MemoryError, SystemExit
            line = json.dumps({"error": _describe(e)}, ensure_ascii=False)
        try:
            out.write(line + "\n")
        except OSError:
            return  # file limit reached


if __name__ == "__main__":
    main()
