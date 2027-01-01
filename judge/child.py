"""Runs candidate code for judge.py in a throwaway process. Started as `python3 -I -S -B child.py <limits>`
in an empty temp dir with an empty environment.

Reads `input.json` ({code, entry, inputs}), lowers its own rlimits first (they cannot be raised
again), runs the code, calls `entry(*args)` for every input and writes one JSON line per input to
the fd the judge passed (`out`): {"ok": value} or {"error": "..."}, or a single
{"compileError": "..."}. It never sees the expected values. Candidate prints go to /dev/null.

With `sandbox` (container mode) it applies Landlock before the candidate code runs: read and
execute anywhere, write only inside its temp dir, and on ABI 6+ no signals or abstract-socket
connects outside its own domain. If that fails it exits with SANDBOX_FAILED and runs nothing.
"""

import copy
import ctypes
import json
import os
import platform
import resource
import signal
import sys
import traceback

SANDBOX_FAILED = 3

# linux/landlock.h. The syscall numbers are the same on x86_64 and aarch64.
_SYS_CREATE, _SYS_ADD_RULE, _SYS_RESTRICT = 444, 445, 446
_RULE_PATH_BENEATH = 1
_FS_EXECUTE, _FS_READ_FILE, _FS_READ_DIR = 1 << 0, 1 << 2, 1 << 3
_FS_ABI = {1: (1 << 13) - 1, 2: (1 << 14) - 1, 3: (1 << 15) - 1, 4: (1 << 15) - 1, 5: (1 << 16) - 1}
_NET_TCP = 0b11  # BIND_TCP | CONNECT_TCP (ABI 4)
_SCOPE = 0b11  # ABSTRACT_UNIX_SOCKET | SIGNAL (ABI 6)


class _RulesetAttr(ctypes.Structure):
    _fields_ = [("fs", ctypes.c_uint64), ("net", ctypes.c_uint64), ("scoped", ctypes.c_uint64)]


class _PathBeneath(ctypes.Structure):
    _pack_ = 1
    _fields_ = [("allowed", ctypes.c_uint64), ("parent_fd", ctypes.c_int32)]


def _libc():
    return ctypes.CDLL(None, use_errno=True)


def landlock_abi() -> int:
    """The kernel's Landlock ABI version, or 0 when there is none (not Linux, disabled, filtered)."""
    if platform.system() != "Linux" or platform.machine() not in ("x86_64", "aarch64"):
        return 0
    abi = _libc().syscall(_SYS_CREATE, None, ctypes.c_size_t(0), ctypes.c_uint32(1))
    return max(abi, 0)


def sandbox(work: str) -> None:
    """Landlock this process: reads anywhere, writes only under `work`. Raises OSError on failure."""
    abi = landlock_abi()
    if abi < 1:
        raise OSError("Landlock unavailable")
    libc = _libc()
    fs = _FS_ABI.get(abi, (1 << 16) - 1)
    attr = _RulesetAttr(fs, _NET_TCP if abi >= 4 else 0, _SCOPE if abi >= 6 else 0)
    size = 24 if abi >= 6 else 16 if abi >= 4 else 8
    ruleset = libc.syscall(_SYS_CREATE, ctypes.byref(attr), ctypes.c_size_t(size), ctypes.c_uint32(0))
    if ruleset < 0:
        raise OSError(ctypes.get_errno(), "landlock_create_ruleset")
    try:
        for path, allowed in (("/", _FS_EXECUTE | _FS_READ_FILE | _FS_READ_DIR), (work, fs)):
            fd = os.open(path, os.O_PATH | os.O_CLOEXEC)
            try:
                rule = _PathBeneath(allowed, fd)
                if libc.syscall(_SYS_ADD_RULE, ruleset, _RULE_PATH_BENEATH, ctypes.byref(rule), ctypes.c_uint32(0)) < 0:
                    raise OSError(ctypes.get_errno(), f"landlock_add_rule {path}")
            finally:
                os.close(fd)
        if libc.prctl(38, 1, 0, 0, 0) < 0:  # PR_SET_NO_NEW_PRIVS
            raise OSError(ctypes.get_errno(), "PR_SET_NO_NEW_PRIVS")
        if libc.syscall(_SYS_RESTRICT, ruleset, ctypes.c_uint32(0)) < 0:
            raise OSError(ctypes.get_errno(), "landlock_restrict_self")
    finally:
        os.close(ruleset)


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
    out = os.fdopen(limits["out"], "w", encoding="utf-8", buffering=1)  # noqa: SIM115 — kept open for the run
    null = open(os.devnull, "w")  # noqa: SIM115
    sys.stdout = null
    sys.stdin = open(os.devnull)  # noqa: SIM115
    if limits.get("sandbox"):
        try:
            sandbox(os.getcwd())
        except OSError:
            os._exit(SANDBOX_FAILED)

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
