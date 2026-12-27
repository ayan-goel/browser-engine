"""Check the reserved target and dependency rules on synthetic Cargo records."""
from pathlib import Path
import unittest
from unittest.mock import patch

import isolation_roles as roles


class InlineTests(unittest.TestCase):
    def test_the_only_worker_target_requires_the_reserved_vm(self):
        target = {"name": "inline-page", "kind": ["bin"],
                  "src_path": str(Path("crates/script/src/inline_page.rs").resolve()),
                  "required-features": ["reserved-vm"]}

        def package(*targets):
            return {"name": "script", "targets": targets}

        roles.check_inline_target([package(target)])
        for change in ({"name": "renamed"}, {"kind": ["example"]}, {"src_path": "other.rs"},
                       {"required-features": []}, {"required-features": ["sandbox-test"]}):
            with self.subTest(change=change), self.assertRaises(SystemExit):
                roles.check_inline_target([package({**target, **change})])
        for packages in ([], [package(target, target)], [{**package(target), "name": "browser"}]):
            with self.assertRaises(SystemExit):
                roles.check_inline_target(packages)

    def test_default_features_and_script_dependencies_are_checked_separately(self):
        for graph in [[("script", "reserved-vm")], [("browser", ""), ("rquickjs-core", "")]]:
            name = graph[0][0]
            with patch.object(roles, "graph", return_value=graph), self.assertRaises(SystemExit):
                roles.check_graph({name}, name, name)


if __name__ == "__main__":
    unittest.main()
