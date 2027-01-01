"""judge.run() logic (any OS): `python3 -m unittest discover -s judge/tests`.

Isolation under the real limits is test_isolation.py (Linux container only).
"""

import os
import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import judge  # noqa: E402

TESTS = (Path(__file__).with_name("pair_sum_test.py")).read_text()
GOOD = """
def pair_sum(a, target):
    lo, hi = 0, len(a) - 1
    while lo < hi:
        s = a[lo] + a[hi]
        if s == target:
            return [lo, hi]
        if s < target:
            lo += 1
        else:
            hi -= 1
    return None
"""


class Run(unittest.TestCase):
    def test_a_correct_solution_passes_every_case(self):
        r = judge.run(GOOD, TESTS)
        self.assertEqual((r["passed"], r["total"], r["timedOut"]), (4, 4, False), r)
        self.assertNotIn("firstFailure", r)

    def test_the_first_failure_shows_input_expected_actual(self):
        r = judge.run(GOOD.replace("return None", "return []"), TESTS)
        self.assertEqual(r["passed"], 3)
        self.assertEqual(r["firstFailure"], {"index": 3, "input": "[[1, 2, 3], 7]", "expected": "null", "actual": "[]"})

    def test_an_exception_names_the_solution_line(self):
        r = judge.run("def pair_sum(a, t):\n    return a[99]\n", TESTS)
        self.assertEqual(r["passed"], 0)
        self.assertEqual(r["firstFailure"]["error"], "IndexError: list index out of range (2번째 줄)")

    def test_a_syntax_error_or_missing_function_is_a_compile_error(self):
        self.assertIn("SyntaxError", judge.run("def pair_sum(:\n", TESTS)["compileError"])
        self.assertEqual(judge.run("def other(): pass\n", TESTS)["compileError"], "pair_sum 함수가 없습니다")

    def test_the_child_never_sees_the_expected_values(self):
        # The candidate writes everything it can see into its answer.
        spy = "import os, json\ndef pair_sum(a, t):\n    return [sorted(os.listdir('.')), dict(os.environ)]\n"
        r = judge.run(spy, TESTS)
        seen = r["firstFailure"]["actual"]
        self.assertNotIn("CASES", seen)
        # input.json is removed before the candidate runs; results go to an fd the judge opened elsewhere.
        self.assertTrue(seen.startswith("[[], "), seen)

    def test_a_fifo_in_the_temp_dir_cannot_stall_the_judge(self):
        # The judge never re-opens a path the child could swap: it reads its own (unlinked) file.
        r = judge.run("import os\nos.mkfifo('result.jsonl')\ndef pair_sum(a, t):\n    return None\n", TESTS)
        self.assertEqual(r["passed"], 1)

    def test_a_line_separator_in_a_value_keeps_cases_aligned(self):
        # json.dumps(ensure_ascii=False) leaves U+2028 raw; str.splitlines() would split on it.
        tests = "ENTRY = 'f'\nCASES = [((0,), 'a\u2028b'), ((1,), 'c')]\n"
        r = judge.run("def f(i):\n    return ['a\u2028b', 'c'][i]\n", tests)
        self.assertEqual((r["passed"], r["total"]), (2, 2), r)

    def test_compare_gets_expected_then_actual(self):
        tests = "ENTRY = 'f'\nCASES = [((), 10)]\ndef compare(expected, actual):\n    return actual <= expected\n"
        self.assertEqual(judge.run("def f():\n    return 3\n", tests)["passed"], 1)
        self.assertEqual(judge.run("def f():\n    return 30\n", tests)["passed"], 0)

    def test_printing_does_not_reach_the_result(self):
        r = judge.run('def pair_sum(a, t):\n    print(\'{"ok": [1, 3]}\')\n    return None\n', TESTS)
        self.assertEqual(r["passed"], 1)  # only the case whose answer really is None

    def test_a_set_result_is_an_error_not_a_crash(self):
        r = judge.run("def pair_sum(a, t):\n    return {1, 3}\n", TESTS)
        self.assertEqual(r["passed"], 0)
        self.assertIn("TypeError", r["firstFailure"]["error"])

    def test_an_infinite_loop_times_out(self):
        r = judge.run("def pair_sum(a, t):\n    while True:\n        pass\n", TESTS)
        self.assertTrue(r["timedOut"], r)
        self.assertEqual(r["passed"], 0)
        self.assertEqual(r["firstFailure"]["error"], "시간 초과")

    def test_bad_hidden_tests_and_code_are_refused(self):
        for tests in ["ENTRY = 1\nCASES = [((1,), 1)]", "ENTRY = 'f'\nCASES = []", "ENTRY = 'f'\nCASES = [((set(),), 1)]", "raise ValueError"]:
            with self.assertRaises(judge.JudgeError, msg=tests):
                judge.run(GOOD, tests)
        with self.assertRaises(judge.JudgeError):
            judge.run("x" * 9000, TESTS)

    def test_close_compares_floats_with_tolerance(self):
        self.assertTrue(judge.close([0.1 + 0.2, {"a": 1.0}], [0.3, {"a": 1}]))
        self.assertFalse(judge.close([0.3], [0.31]))
        self.assertFalse(judge.close(1.0, True))


if __name__ == "__main__":
    unittest.main()


class Reap(unittest.TestCase):
    def test_reap_all_stops_when_only_unsignalable_processes_remain(self):
        # A `docker exec` healthcheck mid-setup makes kill(-1) fail with EPERM; that must not
        # crash the request (seen in CI: the reply was empty).
        import signal
        import subprocess
        from unittest import mock

        child = subprocess.Popen([sys.executable, "-c", "pass"], start_new_session=True)
        child.wait()
        real_kill = os.kill

        def kill(pid, sig):
            if pid == -1:
                raise PermissionError(1, "Operation not permitted")
            return real_kill(pid, sig)

        with (
            mock.patch.object(judge, "_REAP_ALL", True),
            mock.patch.object(judge, "_others", return_value=[99999]),
            mock.patch.object(judge.os, "kill", side_effect=kill) as patched,
        ):
            judge._reap(child)
        self.assertEqual(patched.call_args_list.count(mock.call(-1, signal.SIGKILL)), 1)
