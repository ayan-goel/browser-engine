"""Check signer test admission without needing access to a signing identity."""
import unittest

from pins import check_pins, check_receipt, ZERO


class Pins(unittest.TestCase):
    def setUp(self):
        self.leaf = "1" * 40
        self.roles = {name: {"DevelopmentLeaf": self.leaf, "DevelopmentTeam": "A1B2C3D4E5"}
                      for name in ("Broker", "Launcher")}

    def test_one_changed_role(self):
        check_pins(self.roles, self.leaf, None)
        for role in self.roles:
            self.roles[role]["DevelopmentLeaf"] = ZERO
            check_pins(self.roles, self.leaf, role)
            with self.assertRaises(ValueError):
                check_pins(self.roles, self.leaf, None)
            self.roles[role]["DevelopmentLeaf"] = self.leaf

    def test_ambiguous_identity(self):
        for pin in [ZERO, "-", "A"*39, "B"*41, "a"*40, "C"*40]:
            with self.assertRaises(ValueError):
                check_pins(self.roles, pin, None)
        self.roles["Broker"]["DevelopmentTeam"] = "F6G7H8I9J0"
        with self.assertRaises(ValueError):
            check_pins(self.roles, self.leaf, None)
        for role in self.roles.values():
            role["DevelopmentLeaf"] = ZERO
        with self.assertRaises(ValueError):
            check_pins(self.roles, self.leaf, "Broker")

    def test_exact_receipt(self):
        line = b"Broker rejected caller before commit\n"
        check_receipt("Broker", 0, line)
        for status, output in [(-9, line), (1, line), (0, b""), (0, line * 2),
                               (0, line.replace(b"Broker", b"Launcher"))]:
            with self.assertRaises(ValueError):
                check_receipt("Broker", status, output)


if __name__ == "__main__":
    unittest.main()
