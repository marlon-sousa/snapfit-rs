"""Tests of gate.py, which the gate's `test` mode runs."""

import contextlib
import io
import os
import subprocess
import unittest
from unittest import mock

import gate


def cargo_test_environments(steps: list[gate.Step]) -> dict[str, dict[str, str]]:
    """The environment each `cargo test` of `steps` would get, by its command; none of them runs."""
    passed = subprocess.CompletedProcess(args=[], returncode=0)
    with mock.patch("gate.subprocess.run", return_value=passed) as run:
        with contextlib.redirect_stdout(io.StringIO()):
            for step in steps:
                step()
    environments = {" ".join(call.args[0]): call.kwargs["env"] for call in run.call_args_list}
    return {command: env for command, env in environments.items() if command.startswith("cargo test ")}


class FixtureRuns(unittest.TestCase):
    def test_every_cargo_test_turns_incremental_compilation_off(self) -> None:
        modes = {"test": gate.checks()["test"], "book": gate.book_steps()}
        environments = [("unset", {}), ("turned on by the contributor", {"CARGO_INCREMENTAL": "1"})]
        for mode, steps in modes.items():
            for case, environment in environments:
                with self.subTest(mode=mode, incremental=case), mock.patch.dict(os.environ, environment):
                    if not environment:
                        os.environ.pop("CARGO_INCREMENTAL", None)
                    cargo_tests = cargo_test_environments(steps)
                    self.assertTrue(cargo_tests)
                    for command, env in cargo_tests.items():
                        self.assertEqual(env.get("CARGO_INCREMENTAL"), "0", command)


if __name__ == "__main__":
    unittest.main()
