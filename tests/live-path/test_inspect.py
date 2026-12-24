"""Grant, identity and pin rules of the bundle inspection, without a build."""
from pathlib import Path
import unittest

import inspect_bundle as bundle

NAME = "local.browser-engine.livepath"


class Inspect(unittest.TestCase):
    def test_only_a_trial_broker_may_hold_the_network_grant(self):
        for child in ("replies", "sockets", "access"):
            for role, (_, _, name, grants) in bundle.roles(Path("a"), NAME, child, False).items():
                self.assertNotIn(bundle.CLIENT, grants, role)
                self.assertTrue(name.startswith(NAME))
        trial = bundle.roles(Path("a"), NAME, "sockets", True)
        self.assertEqual([role for role, row in trial.items() if bundle.CLIENT in row[3]], ["broker"])

    def test_every_extra_missing_or_false_grant_is_refused(self):
        fields = ["Identifier=x", "CodeDirectory flags=0x10002(adhoc,runtime)", "CDHash=" + "a" * 40]
        good = {bundle.SANDBOX: True}
        self.assertEqual(bundle.judge("app", good, fields, "x", {bundle.SANDBOX}), "a" * 40)
        for actual in ({}, {**good, bundle.CLIENT: True}, {bundle.SANDBOX: 1}, {bundle.SANDBOX: False},
                       {**good, "com.apple.security.network.server": True}):
            with self.assertRaises(SystemExit):
                bundle.judge("app", actual, fields, "x", {bundle.SANDBOX})
        for changed in (fields[1:], fields[:1] + fields[2:]):
            with self.assertRaises(SystemExit):
                bundle.judge("app", good, changed, "x", {bundle.SANDBOX})

    def test_each_parent_pins_its_child_and_build(self):
        hashes = {role: role * 2 for role in ("app", "broker", "child", "launcher", "raster")}
        infos = {"app": {"NestedCDHash": hashes["launcher"], "BrokerCDHash": hashes["broker"], "StudyBuild": "u"},
                 "launcher": {"NestedCDHash": hashes["raster"], "ClientBuild": "u"},
                 "broker": {"NestedCDHash": hashes["child"], "ClientBuild": "u"}}
        bundle.pins(infos, hashes)
        for role, key in [(role, key) for role in infos for key in infos[role]]:
            changed = {name: dict(info) for name, info in infos.items()}
            changed[role][key] = "other"
            with self.subTest(role=role, key=key), self.assertRaises(SystemExit):
                bundle.pins(changed, hashes)


if __name__ == "__main__":
    unittest.main()
