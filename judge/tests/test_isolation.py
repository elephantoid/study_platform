"""The judge under its real limits (docs/AI_INTERVIEWER.md §7.2 "판정 격리"). Linux container only:

    docker run -d --name judge --network none --read-only --tmpfs /tmp:size=64m,nr_inodes=8192 --cap-drop ALL \
      --security-opt no-new-privileges --pids-limit 64 --memory 256m --restart unless-stopped --init \
      -v judge-sock:/run/judge study-judge
    docker run --rm --network none -v judge-sock:/run/judge --entrypoint python3 study-judge /app/tests/test_isolation.py

Talks to the running judge over its socket, like the server does.
"""

import json
import os
import socket
import sys
import time
import unittest
from pathlib import Path

SOCKET = os.environ.get("JUDGE_SOCKET", "/run/judge/judge.sock")
sys.path.insert(0, str(Path(__file__).resolve().parents[1]))  # /app in the image: child.landlock_abi
import child  # noqa: E402

LANDLOCK_ABI = child.landlock_abi()  # same kernel as the judge container
TESTS = Path(__file__).with_name("pair_sum_test.py").read_text()
GOOD = "def pair_sum(a, t):\n    lo, hi = 0, len(a) - 1\n    while lo < hi:\n        s = a[lo] + a[hi]\n        if s == t:\n            return [lo, hi]\n        lo, hi = (lo + 1, hi) if s < t else (lo, hi - 1)\n    return None\n"


def ask(code: str, wait: float = 0) -> dict:
    """One run. `wait` > 0 retries while the judge restarts (after it chose to exit)."""
    deadline = time.monotonic() + wait
    while True:
        try:
            return _ask(code)
        except (OSError, ValueError):
            if time.monotonic() > deadline:
                raise
            time.sleep(0.5)


def _ask(code: str) -> dict:
    with socket.socket(socket.AF_UNIX) as s:
        s.settimeout(30)
        s.connect(SOCKET)
        s.sendall(json.dumps({"code": code, "tests": TESTS}).encode() + b"\n")
        data = b""
        while chunk := s.recv(65536):
            data += chunk
    return json.loads(data)


def first_answer(code_body: str) -> dict:
    """Run `code_body` as the body of pair_sum and return the judge result."""
    body = "\n".join("    " + line for line in code_body.strip().splitlines())
    return ask(f"def pair_sum(a, t):\n{body}\n")["result"]


class Isolation(unittest.TestCase):
    def assert_still_judges(self):
        self.assertEqual(ask(GOOD)["result"]["passed"], 4)

    def test_infinite_loop_times_out(self):
        r = first_answer("while True:\n    pass")
        self.assertTrue(r["timedOut"], r)
        self.assert_still_judges()

    def test_no_network_at_all(self):
        r = first_answer(
            "import socket\n"
            "out = []\n"
            "for host in [('1.1.1.1', 80), ('server', 8080), ('host.docker.internal', 11434)]:\n"
            "    try:\n"
            "        socket.create_connection(host, timeout=2)\n"
            "        out.append('connected')\n"
            "    except OSError as e:\n"
            "        out.append(type(e).__name__)\n"
            "return out"
        )
        self.assertNotIn("connected", r["firstFailure"]["actual"], r)

    def test_a_large_file_write_fails(self):
        r = first_answer("with open('big', 'wb') as f:\n    f.write(b'x' * (8 << 20))\nreturn 'wrote'")
        self.assertIn("OSError", r["firstFailure"]["error"], r)

    def test_read_only_outside_the_temp_dir(self):
        r = first_answer("open('/app/evil.py', 'w')\nreturn 'wrote'")
        self.assertIn("Error", r["firstFailure"]["error"], r)

    def test_memory_bomb_is_a_memory_error(self):
        r = first_answer("x = bytearray(1 << 30)\nreturn len(x)")
        self.assertIn("MemoryError", r["firstFailure"]["error"], r)
        self.assert_still_judges()

    def test_fork_bomb_is_contained(self):
        r = first_answer("import os\nwhile True:\n    try:\n        os.fork()\n    except OSError:\n        pass")
        self.assertEqual(r["passed"], 0, r)
        self.assert_still_judges()  # the judge survived and reaped the forks

    def test_the_judge_memory_is_not_readable(self):
        r = first_answer(
            "import os\n"
            "try:\n"
            "    open(f'/proc/{os.getppid()}/mem', 'rb').read(1)\n"
            "    return 'read'\n"
            "except OSError as e:\n"
            "    return type(e).__name__"
        )
        self.assertNotEqual(r["firstFailure"]["actual"], '"read"', r)

    def test_the_socket_cannot_be_removed_or_replaced(self):
        # Same uid as the judge, so only Landlock stops this (writes are allowed only in the temp dir).
        r = first_answer(
            "import os, socket\n"
            "out = []\n"
            "for act in (lambda: os.unlink(%r), lambda: socket.socket(socket.AF_UNIX).bind('/run/judge/x.sock'),\n"
            "            lambda: open('/tmp/x', 'w')):\n"
            "    try:\n"
            "        act()\n"
            "        out.append('done')\n"
            "    except OSError as e:\n"
            "        out.append(type(e).__name__)\n"
            "return out" % SOCKET
        )
        self.assertNotIn("done", r["firstFailure"]["actual"], r)
        self.assert_still_judges()

    def test_a_chmod_of_the_socket_or_its_directory_is_undone(self):
        # Landlock does not cover chmod; the judge restores the modes after every run.
        r = first_answer(
            "import os\n"
            "out = []\n"
            "for p in (%r, '/run/judge'):\n"
            "    try:\n"
            "        os.chmod(p, 0)\n"
            "        out.append('chmod')\n"
            "    except OSError as e:\n"
            "        out.append(type(e).__name__)\n"
            "return out" % SOCKET
        )
        self.assertIn("passed", r)
        self.assert_still_judges()

    @unittest.skipUnless(LANDLOCK_ABI >= 6, "signal scoping needs Landlock ABI 6 (Linux 6.12+)")
    def test_the_judge_cannot_be_signalled(self):
        r = first_answer(
            "import os, signal\n"
            "try:\n"
            "    os.kill(os.getppid(), signal.SIGKILL)\n"
            "    return 'sent'\n"
            "except OSError as e:\n"
            "    return type(e).__name__"
        )
        self.assertNotEqual(r["firstFailure"]["actual"], '"sent"', r)
        self.assert_still_judges()

    def test_candidate_code_cannot_talk_to_the_judge(self):
        # A peer inside the judge's PID namespace is dropped before a byte is read: neither a
        # full request (would queue a run) nor a half one (would run its "tests" after this run,
        # outside the sandbox) gets anywhere.
        r = first_answer(
            "import socket, json\n"
            "out = []\n"
            "for tail in (b'\\n', b''):\n"
            "    s = socket.socket(socket.AF_UNIX)\n"
            f"    s.connect({SOCKET!r})\n"
            "    try:\n"
            "        s.sendall(json.dumps({'code': 'x', 'tests': 'ENTRY = 1'}).encode() + tail)\n"
            "        out.append(s.recv(1000).decode() or 'closed')\n"
            "    except OSError:\n"
            "        out.append('closed')\n"
            "return out"
        )
        self.assertEqual(r["firstFailure"]["actual"], '["closed", "closed"]', r)
        self.assert_still_judges()

    def test_deep_leftovers_do_not_stop_the_judge(self):
        # If rmtree ever fails on what a run left, the judge exits and the restart policy gives
        # it a fresh tmpfs; either way the next run works.
        first_answer("import os\nfor _ in range(1500):\n    os.mkdir('d')\n    os.chdir('d')\nreturn 'deep'")
        self.assertEqual(ask(GOOD, wait=30)["result"]["passed"], 4)


if __name__ == "__main__":
    unittest.main(verbosity=2)
