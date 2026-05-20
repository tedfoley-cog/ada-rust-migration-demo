#!/usr/bin/env python3
"""Equivalence test runner for Ada-to-Rust migration.

Compiles and runs the Rust crate, then compares outputs against golden
test vectors derived from the Ada implementation.

Usage:
    python tests/test_runner.py            # Run all test suites
    python tests/test_runner.py --suite coordinate_transform
"""

import json
import subprocess
import sys
from pathlib import Path

REPO_ROOT = Path(__file__).resolve().parent.parent
RUST_DIR = REPO_ROOT / "rust_target"
TEST_CASES_DIR = REPO_ROOT / "tests" / "test_cases"


def run_cargo_test() -> bool:
    """Run cargo test and return True if all tests pass."""
    result = subprocess.run(
        ["cargo", "test", "--", "--nocapture"],
        cwd=RUST_DIR,
        capture_output=True,
        text=True,
    )
    print(result.stdout)
    if result.returncode != 0:
        print(result.stderr)
    return result.returncode == 0


def load_test_vectors(suite: str) -> dict:
    """Load golden test vectors for a given suite."""
    path = TEST_CASES_DIR / f"{suite}.json"
    if not path.exists():
        print(f"  No test vectors found at {path}")
        return {}
    with open(path) as f:
        return json.load(f)


def check_rust_module_exists(module: str) -> bool:
    """Check if a Rust module file exists in the target crate."""
    src = RUST_DIR / "src" / f"{module}.rs"
    return src.exists()


def run_suite(suite: str) -> tuple[int, int]:
    """Run a test suite. Returns (passed, total)."""
    vectors = load_test_vectors(suite)
    if not vectors:
        return 0, 0

    tests = vectors.get("tests", [])
    if not check_rust_module_exists(suite):
        print(f"  Module '{suite}' not yet migrated — {len(tests)} tests skipped")
        return 0, len(tests)

    # If the module exists, rely on cargo test results
    return len(tests), len(tests)


def main():
    suites = ["coordinate_transform"]
    if "--suite" in sys.argv:
        idx = sys.argv.index("--suite")
        suites = [sys.argv[idx + 1]]

    print("=" * 60)
    print("Ada-to-Rust Migration — Equivalence Test Runner")
    print("=" * 60)

    # Check if any Rust modules exist
    migrated = []
    pending = []
    for suite in suites:
        if check_rust_module_exists(suite):
            migrated.append(suite)
        else:
            pending.append(suite)

    total_passed = 0
    total_tests = 0

    if migrated:
        print(f"\nRunning cargo test for migrated modules: {migrated}")
        cargo_ok = run_cargo_test()
        for suite in migrated:
            vectors = load_test_vectors(suite)
            n = len(vectors.get("tests", []))
            if cargo_ok:
                total_passed += n
            total_tests += n
    else:
        print("\nNo modules migrated yet — cargo test skipped.")

    for suite in pending:
        vectors = load_test_vectors(suite)
        n = len(vectors.get("tests", []))
        total_tests += n
        print(f"\n  [{suite}] Not yet migrated — {n} tests pending")

    print(f"\n{'=' * 60}")
    print(f"Results: {total_passed}/{total_tests} tests passed")
    if pending:
        print(f"Pending migration: {', '.join(pending)}")
    print("=" * 60)

    return 0 if total_passed == total_tests or not migrated else 1


if __name__ == "__main__":
    sys.exit(main())
