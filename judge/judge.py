"""Hidden-test judge for hand-coding practice (docs/AI_INTERVIEWER.md §5.4 B2). Python 3.12, stdlib only.

    python3 judge/judge.py --socket /run/judge/judge.sock

Listens on a Unix socket only, never TCP: the compose service has no network at all
(`network_mode: none`) and the server reaches it through a shared volume. One request per
connection: a JSON line `{"code": str, "tests": str}` in, a JSON line out (`run()` below).

Trust split:
- The hidden test file (`content/judge/<cardId>/<slug>_test.py`, repo content sent by the server)
  runs here, in this process. It defines `ENTRY`, `CASES = [(args, expected), ...]` and
  optionally `compare(expected, actual) -> bool`.
- Candidate code runs only in a child (`child.py`) under rlimits, in an empty temp dir, with an
  empty environment. The child gets the inputs only and writes its outputs; this process compares
  them with the expected values. So the child can neither read the answers nor forge a pass:
  printing the right outputs is solving the problem.
- One run at a time. A request that arrives during a run is answered `busy` at once (so candidate
  code that connects to this socket cannot queue more runs). After every run, every process this
  process did not start is killed (`--reap-all`, container mode) or at least the child's group.
"""

from __future__ import annotations

import argparse
import json
import math
import os
import signal
import socketserver
import subprocess
import sys
import tempfile
import threading
import time
from pathlib import Path

CHILD = Path(__file__).with_name("child.py")
CPU_SECONDS = 5
WALL_SECONDS = 10
MEMORY_BYTES = 256 << 20
FILE_BYTES = 1 << 20
MAX_REQUEST_BYTES = 256 << 10
MAX_CODE_BYTES = 8192
MAX_CASES = 200
SHOW = 300  # characters of input/expected/actual shown for the first failure

_LOCK = threading.Lock()
_REAP_ALL = False


class JudgeError(Exception):
    """A request the judge refuses (bad hidden test, bad input). Reported, never crashes the server."""


def _jsonable(value, what: str):
    try:
        return json.loads(json.dumps(value, allow_nan=False))
    except (TypeError, ValueError) as e:
        raise JudgeError(f"{what} must be JSON data: {e}") from e


def load_tests(source: str):
    """(entry, [(args, expected)], compare) from a hidden test file."""
    ns: dict = {"__name__": "hidden_test", "close": close}  # `compare = close` for float answers
    try:
        exec(compile(source, "hidden_test.py", "exec"), ns)  # trusted repo content
    except Exception as e:  # noqa: BLE001 — reported as a broken hidden test
        raise JudgeError(f"hidden test does not load: {type(e).__name__}: {e}") from e
    entry, cases = ns.get("ENTRY"), ns.get("CASES")
    if not isinstance(entry, str) or not entry.isidentifier():
        raise JudgeError("hidden test needs ENTRY = '<function name>'")
    if not isinstance(cases, (list, tuple)) or not 1 <= len(cases) <= MAX_CASES:
        raise JudgeError(f"hidden test needs 1..{MAX_CASES} CASES")
    out = []
    for i, case in enumerate(cases):
        if not (isinstance(case, (list, tuple)) and len(case) == 2 and isinstance(case[0], (list, tuple))):
            raise JudgeError(f"CASES[{i}] must be (args tuple, expected)")
        out.append((_jsonable(list(case[0]), f"CASES[{i}] args"), _jsonable(case[1], f"CASES[{i}] expected")))
    compare = ns.get("compare", lambda expected, actual: expected == actual)
    if not callable(compare):
        raise JudgeError("compare must be a function")
    return entry, out, compare


def close(expected, actual, rel: float = 1e-9) -> bool:
    """Equality with float tolerance, for hidden tests to use as `compare = close`."""
    if isinstance(expected, float) or isinstance(actual, float):
        return isinstance(actual, (int, float)) and not isinstance(actual, bool) and math.isclose(expected, actual, rel_tol=rel, abs_tol=rel)
    if isinstance(expected, list) and isinstance(actual, list):
        return len(expected) == len(actual) and all(close(e, a, rel) for e, a in zip(expected, actual))
    if isinstance(expected, dict) and isinstance(actual, dict):
        return expected.keys() == actual.keys() and all(close(expected[k], actual[k], rel) for k in expected)
    return expected == actual


def _show(value) -> str:
    text = json.dumps(value, ensure_ascii=False)
    return text if len(text) <= SHOW else text[: SHOW - 1] + "…"


def _reap(child: subprocess.Popen) -> None:
    """Kill what the run left behind: the child's group, and in container mode every other process."""
    try:
        os.killpg(child.pid, signal.SIGKILL)
    except (ProcessLookupError, PermissionError):
        pass
    if _REAP_ALL:
        me = os.getpid()
        for entry in Path("/proc").iterdir():
            if entry.name.isdigit() and int(entry.name) not in (1, me):
                try:
                    os.kill(int(entry.name), signal.SIGKILL)
                except (ProcessLookupError, PermissionError):
                    pass
    try:
        child.wait(timeout=1)
    except subprocess.TimeoutExpired:
        pass


def run(code: str, tests: str) -> dict:
    """Run candidate `code` against a hidden test file. Result keys: passed, total, timedOut,
    and at most one of compileError / firstFailure."""
    if not isinstance(code, str) or not code.strip() or len(code.encode()) > MAX_CODE_BYTES:
        raise JudgeError(f"code must be 1..{MAX_CODE_BYTES} bytes")
    entry, cases, compare = load_tests(tests)
    total = len(cases)
    with tempfile.TemporaryDirectory(prefix="judge-") as work:
        Path(work, "input.json").write_text(json.dumps({"code": code, "entry": entry, "inputs": [a for a, _ in cases]}))
        env = {"PATH": "/usr/bin:/bin", "PYTHONHASHSEED": "0", "HOME": work, "TMPDIR": work, "LANG": "C.UTF-8"}
        limits = json.dumps({"cpu": CPU_SECONDS, "memory": MEMORY_BYTES, "file": FILE_BYTES})
        started = time.monotonic()
        with open(Path(work, "stderr.txt"), "wb") as err:
            child = subprocess.Popen(
                [sys.executable, "-I", "-S", "-B", str(CHILD), limits],
                stdin=subprocess.DEVNULL, stdout=subprocess.DEVNULL, stderr=err,
                cwd=work, env=env, start_new_session=True, close_fds=True,
            )
            timed_out = False
            try:
                child.wait(timeout=WALL_SECONDS)
            except subprocess.TimeoutExpired:
                timed_out = True
            finally:
                _reap(child)
        elapsed = time.monotonic() - started
        # A CPU-limit kill (SIGXCPU/SIGKILL) is a timeout too.
        if child.returncode in (-signal.SIGXCPU, -signal.SIGKILL):
            timed_out = True
        results, compile_error = [], None
        try:
            lines = Path(work, "result.jsonl").read_text(errors="replace").splitlines()
        except FileNotFoundError:
            lines = []
        for line in lines:
            try:
                item = json.loads(line)
            except ValueError:
                item = {"error": "출력을 읽지 못했습니다"}
            if not isinstance(item, dict):
                item = {"error": "출력을 읽지 못했습니다"}
            if "compileError" in item:
                compile_error = str(item["compileError"])[:SHOW]
                break
            results.append(item)
            if len(results) == total:
                break
    out: dict = {"passed": 0, "total": total, "timedOut": timed_out, "elapsedMs": int(elapsed * 1000)}
    if compile_error is not None:
        out["compileError"] = compile_error
        return out
    first = None
    for i, (args, expected) in enumerate(cases):
        res = results[i] if i < len(results) else None
        ok = False
        if res is not None and "ok" in res:
            try:
                ok = bool(compare(expected, res["ok"]))
            except Exception:  # noqa: BLE001 — a compare that throws is a mismatch
                ok = False
        if ok:
            out["passed"] += 1
        elif first is None:
            fail = {"index": i, "input": _show(args), "expected": _show(expected)}
            if res is None:
                fail["error"] = "시간 초과" if timed_out else "프로그램이 도중에 끝났습니다"
            elif "ok" in res:
                fail["actual"] = _show(res["ok"])
            else:
                fail["error"] = str(res.get("error", "알 수 없는 오류"))[:SHOW]
            first = fail
    if first is not None:
        out["firstFailure"] = first
    return out


class _Handler(socketserver.StreamRequestHandler):
    def handle(self) -> None:
        line = self.rfile.readline(MAX_REQUEST_BYTES + 1)
        if not line.strip():
            return  # a bare connect (health check)
        if not _LOCK.acquire(blocking=False):
            return self._reply({"error": "busy"})
        try:
            if len(line) > MAX_REQUEST_BYTES:
                raise JudgeError("request too large")
            try:
                req = json.loads(line)
            except ValueError as e:
                raise JudgeError("request must be one JSON line") from e
            if not isinstance(req, dict) or not isinstance(req.get("tests"), str):
                raise JudgeError('request must be {"code": str, "tests": str}')
            self._reply({"result": run(req.get("code"), req["tests"])})
        except JudgeError as e:
            self._reply({"error": str(e)})
        finally:
            _LOCK.release()

    def _reply(self, obj: dict) -> None:
        try:
            self.wfile.write(json.dumps(obj, ensure_ascii=False).encode() + b"\n")
        except OSError:
            pass


class _Server(socketserver.ThreadingMixIn, socketserver.UnixStreamServer):
    daemon_threads = True


def main() -> None:
    global _REAP_ALL
    p = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    p.add_argument("--socket", required=True, help="Unix socket path (the directory must exist)")
    p.add_argument("--reap-all", action="store_true", help="after each run kill every other process (container only)")
    args = p.parse_args()
    _REAP_ALL = args.reap_all
    if _REAP_ALL:
        # Same uid as the child: without this the child could read the expected values from
        # /proc/<this pid>/mem. Not dumpable = only CAP_SYS_PTRACE may (the container drops all caps).
        import ctypes

        ctypes.CDLL(None, use_errno=True).prctl(4, 0, 0, 0, 0)  # PR_SET_DUMPABLE, 0
    path = Path(args.socket)
    path.unlink(missing_ok=True)
    old = os.umask(0o177)  # socket 0600: only this uid (the server runs as the same uid)
    server = _Server(str(path), _Handler)
    os.umask(old)
    print(f"judge listening on {path}", flush=True)
    server.serve_forever()


if __name__ == "__main__":
    main()
