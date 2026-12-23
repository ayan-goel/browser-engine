"""Compare public codesign display output with the build's expected roles."""

PINS = {"Launcher": "NestedCDHash", "Broker": "BrokerCDHash"}


def check_constraint(banner, display, slot, identifier):
    # INVARIANT: Check the signed output, including the direction and the
    # whole decoded dictionary. An extra alternative could weaken the rule.
    labels = [row.strip() for row in banner.splitlines() if "Constraints" in row]
    if labels != ["Launch Constraints:", f"Has {slot} Launch Constraints"]:
        raise ValueError("Unexpected launch constraint slot")
    expected = [
        (1, "[Dict]"),
        (2, "[Key] ccat"), (2, "[Value]"), (3, "[Int] 0"),
        (2, "[Key] comp"), (2, "[Value]"), (3, "[Int] 1"),
        (2, "[Key] reqs"), (2, "[Value]"), (3, "[Dict]"),
        (4, "[Key] signing-identifier"), (4, "[Value]"), (5, f"[String] {identifier}"),
        (2, "[Key] vers"), (2, "[Value]"), (3, "[Int] 1"),
    ]
    if display.splitlines() != ["\t" * level + text for level, text in expected]:
        raise ValueError("Unexpected embedded constraint or unsupported codesign display")


def check_pair(build, host, service, role, service_hash, tool_hash):
    # Compare each signed edge with the original build inputs. Two
    # internally consistent plists alone cannot identify this fixture.
    if host["StudyBuild"] != build or service["ClientBuild"] != build:
        raise ValueError("Unexpected caller build")
    if host[PINS[role]] != service_hash or service["NestedCDHash"] != tool_hash:
        raise ValueError("Unexpected nested pin")
