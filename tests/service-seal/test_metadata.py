"""Portable controls for recorded text and plist fields only."""
import unittest

from metadata import check_constraint, check_pair

CLIENT = "local.browser-engine.raster-416E11E1-6B48-426D-A635-AA35305E1B85"
BUILD = CLIENT.split("raster-")[1]
BANNER = "Launch Constraints:\n\tHas Responsible Launch Constraints\nCDHash="
# codesign --display --verbose=4 writes the decoded payload separately
# from the slot label. Neither stream is sufficient by itself.
DISPLAY = f"""\t[Dict]
\t\t[Key] ccat
\t\t[Value]
\t\t\t[Int] 0
\t\t[Key] comp
\t\t[Value]
\t\t\t[Int] 1
\t\t[Key] reqs
\t\t[Value]
\t\t\t[Dict]
\t\t\t\t[Key] signing-identifier
\t\t\t\t[Value]
\t\t\t\t\t[String] {CLIENT}
\t\t[Key] vers
\t\t[Value]
\t\t\t[Int] 1
"""


class Metadata(unittest.TestCase):
    def test_both_slots(self):
        check_constraint(BANNER, DISPLAY, "Responsible", CLIENT)
        for role in (".launcher", ".broker"):
            check_constraint(BANNER.replace("Responsible", "Parent"),
                             DISPLAY.replace(CLIENT, CLIENT + role), "Parent", CLIENT + role)

    def test_team_requires_both_exact_facts(self):
        team = "A1B2C3D4E5"
        field = "\t" * 4 + "[Key] team-identifier\n" + "\t" * 4 + "[Value]\n"
        field += "\t" * 5 + "[String] " + team + "\n"
        marker = "\t\t[Key] vers"
        signed = DISPLAY.replace(marker, field + marker)
        check_constraint(BANNER, signed, "Responsible", CLIENT, team)
        for invalid in (DISPLAY, signed.replace(team, "X1B2C3D4E5"), signed.replace(CLIENT, "other"),
                        signed.replace(marker, field + marker), signed.replace("team-identifier", "unknown")):
            with self.assertRaises(ValueError):
                check_constraint(BANNER, invalid, "Responsible", CLIENT, team)
        with self.assertRaises(ValueError):
            check_constraint(BANNER, signed, "Responsible", CLIENT)

    def test_unconfirmed_slot(self):
        for banner in ("", BANNER * 2, BANNER.replace("Responsible", "Parent")):
            with self.assertRaises(ValueError):
                check_constraint(banner, DISPLAY, "Responsible", CLIENT)

    def test_require_exact_payload(self):
        for payload in ("", DISPLAY * 2, DISPLAY.replace(CLIENT, CLIENT + ".broker"),
                        DISPLAY.replace("[String]", "[Data]"), DISPLAY + "\t[Dict]\n",
                        DISPLAY.replace("signing-identifier", "team-identifier")):
            with self.assertRaises(ValueError):
                check_constraint(BANNER, payload, "Responsible", CLIENT)

    def test_each_service_has_a_distinct_pin(self):
        host = dict(StudyBuild=BUILD, NestedCDHash="a" * 40, BrokerCDHash="b" * 40)
        service = dict(ClientBuild=BUILD, NestedCDHash="c" * 40)
        for role, digest in (("Launcher", "a" * 40), ("Broker", "b" * 40)):
            check_pair(BUILD, host, service, role, digest, "c" * 40)
            for app, nested in ((dict(host, StudyBuild=""), service),
                                (host, dict(service, ClientBuild="")),
                                (dict(host, BrokerCDHash="a" * 40, NestedCDHash="b" * 40), service),
                                (host, dict(service, NestedCDHash="d" * 40))):
                with self.assertRaises(ValueError):
                    check_pair(BUILD, app, nested, role, digest, "c" * 40)


if __name__ == "__main__":
    unittest.main()
