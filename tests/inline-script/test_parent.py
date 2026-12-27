"""Portable controls for a signed study's launch metadata and Cargo output."""
import json
from pathlib import Path
from tempfile import TemporaryDirectory
import unittest

from channel import CheckError
from parent import OWNER, check_constraint, select_owner

PIN = "a0" * 20
BANNER = "Launch Constraints:\n\tHas Parent Launch Constraints\n"
FIELDS = [
    (1, "[Dict]"),
    (2, "[Key] ccat"), (2, "[Value]"), (3, "[Int] 0"),
    (2, "[Key] comp"), (2, "[Value]"), (3, "[Int] 1"),
    (2, "[Key] reqs"), (2, "[Value]"), (3, "[Dict]"),
    (4, "[Key] cdhash"), (4, "[Value]"), (5, "[Data] " + PIN),
    (4, "[Key] signing-identifier"), (4, "[Value]"), (5, "[String] " + OWNER),
    (2, "[Key] vers"), (2, "[Value]"), (3, "[Int] 1"),
]
DISPLAY = "\n".join("\t" * n + text for n, text in FIELDS)


class ParentTests(unittest.TestCase):
    def test_only_the_parent_slot_can_constrain_the_direct_launcher(self):
        check_constraint(BANNER, DISPLAY, PIN)
        alternate = FIELDS[:10] + FIELDS[13:16] + FIELDS[10:13] + FIELDS[16:]
        check_constraint(BANNER, "\n".join("\t" * n + text for n, text in alternate), PIN)
        for bad in ("", BANNER + BANNER, BANNER.replace("Parent", "Responsible")):
            with self.assertRaises(CheckError):
                check_constraint(bad, DISPLAY, PIN)

    def test_the_complete_rule_includes_the_exact_role_and_binary_hash(self):
        for bad in ("", DISPLAY * 2, DISPLAY.replace(OWNER, OWNER + ".copy"),
                    DISPLAY.replace(PIN, "b0" * 20), DISPLAY.replace(PIN, PIN[:-2]),
                    DISPLAY.replace("[Data]", "[String]"), DISPLAY.replace("cdhash", "other"),
                    DISPLAY + "\n\t[Dict]", DISPLAY.replace("reqs", "alternative")):
            with self.assertRaises(CheckError):
                check_constraint(BANNER, bad, PIN)

    def test_only_one_private_test_binary_is_eligible(self):
        with TemporaryDirectory() as folder:
            root = Path(folder).resolve()
            binary = root / "target/release/deps/inline_page-0123456789abcdef"
            binary.parent.mkdir(parents=True)
            binary.touch(mode=0o700)
            record = dict(reason="compiler-artifact", profile={"test": True},
                          target={"kind": ["bin"], "name": "inline-page"}, executable=str(binary))
            line = json.dumps(record)
            self.assertEqual(select_owner(root, [line]), binary)
            link = binary.with_name("inline_page-123456789abcdef0")
            link.symlink_to(binary)
            for rows in ([], [line, line], [json.dumps(dict(record, profile={"test": False}))],
                         [json.dumps(dict(record, executable=str(link)))],
                         [json.dumps(dict(record, executable="/bin/cat"))]):
                with self.assertRaises(CheckError):
                    select_owner(root, rows)


if __name__ == "__main__":
    unittest.main()
