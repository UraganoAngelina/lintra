"""The SQLite qualifier accepts only the whole matrix that was requested."""
import copy
import importlib.util
from pathlib import Path
import unittest

SPEC = importlib.util.spec_from_file_location(
    "qualify_sqlite", Path(__file__).parents[1] / "qualify_sqlite.py"
)
qualify = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(qualify)


def report(volumes, mode="qualification", **facts):
    measurement = {name: 1 for name in (
        "prepare_seconds", "commit_seconds", "lookup_p50_ns", "lookup_p95_ns", "lookup_max_ns",
        "peak_bytes_total", "database_bytes", "indexed_sql_mean_seconds", "unindexed_sql_mean_seconds",
        "contention_reject_seconds", "contention_retry_commit_seconds")}
    measurement["lookup_plan"] = ["SEARCH s USING INDEX"]
    measurement["restart"] = {"reopen_seconds": 1, "peak_bytes": 1, "recovered_samples": 3}
    return {"mode": mode, "optimized": True, "debug_assertions": False, **facts,
            "measurements": [{**copy.deepcopy(measurement), "identities": count} for count in volumes]}


FULL = [10_000, 100_000, 300_000]


class QualifySqliteTests(unittest.TestCase):
    def test_the_whole_matrix_and_the_explicit_smoke_pass(self):
        qualify.check(report(FULL), smoke=False)
        # Assertions do not reduce an optimized build: the matrix decides.
        qualify.check(report(FULL, debug_assertions=True), smoke=False)
        qualify.check(report([1000], "smoke", optimized=False), smoke=True)

    def test_a_reduced_or_mislabelled_matrix_is_refused(self):
        for bad in (report([1000]), report([1000], "smoke"), report(FULL[:2]), report(FULL, "smoke"),
                    report(FULL + [300_000]), report([]), {}, report(FULL, optimized=False),
                    {key: value for key, value in report(FULL).items() if key != "optimized"}):
            with self.assertRaises(RuntimeError):
                qualify.check(bad, smoke=False)
        with self.assertRaises(RuntimeError):
            qualify.check(report(FULL), smoke=True)

    def test_an_incomplete_measurement_is_refused(self):
        for name in ("commit_seconds", "lookup_p95_ns", "lookup_plan", "restart"):
            for value in (None, "absent"):
                bad = report(FULL)
                if value is None:
                    bad["measurements"][2][name] = None
                else:
                    del bad["measurements"][2][name]
                with self.assertRaisesRegex(RuntimeError, "missing for 300000"):
                    qualify.check(bad, smoke=False)


if __name__ == "__main__":
    unittest.main()
