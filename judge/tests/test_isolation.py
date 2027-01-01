"""The judge under its real limits (docs/AI_INTERVIEWER.md §7.2 "판정 격리"). Linux container only:

    docker run -d --name judge --network none --read-only --tmpfs /tmp --cap-drop ALL \
      --security-opt no-new-privileges --pids-limit 64 --memory 256m -v judge-sock:/run/judge study-judge
    docker run --rm --network none -v judge-sock:/run/judge --entrypoint python3 study-judge /app/tests/test_isolation.py

Talks to the running judge over its socket, like the server does.
"""

import json
import os
import socket
import unittest
from pathlib import Path

SOCKET = os.environ.get("JUDGE_SOCKET", "/run/judge/judge.sock")
TESTS = Path(__file__).with_name("pair_sum_test.py").read_text()
GOOD = "def pair_sum(a, t):\n    lo, hi = 0, len(a) - 1\n    while lo < hi:\n        s = a[lo] + a[hi]\n        if s == t:\n            return [lo, hi]\n        lo, hi = (lo + 1, hi) if s < t else (lo, hi - 1)\n    return None\n"


def ask(code: str) -> dict:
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

    def test_candidate_code_cannot_queue_runs(self):
        r = first_answer(
            "import socket, json\n"
            "s = socket.socket(socket.AF_UNIX)\n"
            f"s.connect({SOCKET!r})\n"
            "s.sendall(json.dumps({'code': 'x', 'tests': 'x'}).encode() + b'\\n')\n"
            "return s.recv(1000).decode()"
        )
        self.assertIn("busy", r["firstFailure"]["actual"], r)


if __name__ == "__main__":
    unittest.main(verbosity=2)
