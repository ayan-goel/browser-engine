"""Grant, identity and pin rules of the bundle inspection, without a build."""
from pathlib import Path
import unittest

import inspect_bundle as bundle

NAME = "local.browser-engine.livepath"


class Inspect(unittest.TestCase):
    def test_system_certificate_checks_are_exclusive_and_complete(self):
        name = "local.browser-engine.https"
        ordinary = {"_malloc"}
        imports = ordinary | bundle.TRUST
        bundle.check_trust("child", name, imports)
        for entry in bundle.TRUST:
            with self.assertRaises(SystemExit):
                bundle.check_trust("child", name, imports - {entry})
        for role in ["app", "launcher", "broker", "raster"]:
            bundle.check_trust(role, name, ordinary)
            with self.assertRaises(SystemExit):
                bundle.check_trust(role, name, imports)
        for bad in ["_SecTrustSetAnchorCertificates", "_SecTrustSetExceptions"]:
            with self.assertRaises(SystemExit):
                bundle.check_trust("child", name, imports | {bad})
        with self.assertRaises(SystemExit):
            bundle.check_trust("child", NAME, imports)

    def test_static_roles_refuse_either_worker_binding(self):
        markers = bundle.inline_payload.MARKERS
        bundle.inline_payload.require_worker(b"".join(markers))
        for i, marker in enumerate(markers):
            with self.assertRaises(SystemExit):
                bundle.inline_payload.require_worker(b"".join(markers[:i] + markers[i + 1:]))
            for child in ("replies", "sockets", "access"):
                for role in bundle.roles(Path("a"), NAME, child, False):
                    data = bundle.MARK if role == "child" and child == "sockets" else b""
                    bundle.check_code(role, child, data)
                    with self.subTest(role=role, child=child, i=i), self.assertRaises(SystemExit):
                        bundle.check_code(role, child, data + marker)

    def test_page_scripts_run_in_one_program_without_socket_code(self):
        whole = b"".join(bundle.PAGE_SCRIPTS)
        table = bundle.roles(Path("a"), NAME, "sockets", False, True)
        self.assertEqual(table["script"][2:], (NAME + ".launcher.script", {bundle.SANDBOX, bundle.INHERIT}))
        self.assertNotIn("script", bundle.roles(Path("a"), NAME, "sockets", False))
        bundle.check_code("script", "sockets", whole)
        for data in (b"", bundle.PAGE_SCRIPTS[0], whole + bundle.MARK):
            with self.assertRaises(SystemExit):
                bundle.check_code("script", "sockets", data)
        for role in set(table) - {"script"}:
            for part in bundle.PAGE_SCRIPTS:
                data = bundle.MARK if role == "child" else b""
                with self.subTest(role=role), self.assertRaises(SystemExit):
                    bundle.check_code(role, "sockets", data + part)

    def test_socket_code_stays_exclusive_to_the_selected_child(self):
        for role in bundle.roles(Path("a"), NAME, "sockets", True):
            wrong = b"" if role == "child" else bundle.MARK
            with self.assertRaises(SystemExit):
                bundle.check_code(role, "sockets", wrong)

    def test_reusable_browser_has_its_own_identity_and_only_one_grant(self):
        name = "local.browser-engine.https"
        for other, child, options in [(NAME, "sockets", ["--browser"]), (name, "replies", ["--browser"]),
                                      (name, "replies", ["--scripts"]), (NAME, "sockets", ["--scripts"]),
                                      (name, "sockets", ["--trial"]), (name, "sockets", [])]:
            with self.assertRaises(SystemExit):
                bundle.online(other, child, options)
        active = bundle.online(name, "sockets", ["--browser"])
        roles = bundle.roles(Path("a"), name, "sockets", active)
        self.assertEqual([role for role, row in roles.items() if bundle.CLIENT in row[3]], ["broker"])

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

    def test_approval_names_the_full_signed_code_directory(self):
        full = "12" * 20 + "ab" * 12
        fields = ["Hash type=sha256 size=32", "CDHash=" + full[:40],
                  "CandidateCDHash sha256=" + full[:40], "CandidateCDHashFull sha256=" + full]
        self.assertEqual(bundle.approval_digest(fields), full)
        for bad in [
            fields[:-1], fields[1:], fields + [fields[-1]], fields + [fields[1]],
            ["Hash type=sha1 size=20", *fields[1:]], [fields[0], *fields[2:]],
            [*fields[:-1], fields[-1][:-1]], [*fields[:-1], fields[-1] + "0"],
            [*fields[:-1], fields[-1][:-1] + "z"], [*fields[:-1], fields[-1].replace("12", "34")],
            [*fields[:-1], fields[-1].replace("sha256=", "sha1=")],
            [*fields, "Hash type=sha1 size=20"],
        ]:
            with self.subTest(fields=bad), self.assertRaises(SystemExit):
                bundle.approval_digest(bad)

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

        hashes["script"] = "s"
        with self.assertRaises(SystemExit):
            bundle.pins(infos, hashes)
        infos["launcher"]["ScriptCDHash"] = "s"
        bundle.pins(infos, hashes)
        del hashes["script"]
        with self.assertRaises(SystemExit):
            bundle.pins(infos, hashes)


if __name__ == "__main__":
    unittest.main()
