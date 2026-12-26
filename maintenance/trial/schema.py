"""Show a kept CT schema or policy to a reviewer. Reads one private file, no network."""
import json
import os
from pathlib import Path
import pwd
import sys

# An isolated interpreter does not look beside the script for modules.
sys.path.insert(0, str(Path(__file__).resolve().parent))

from publishers import digest  # noqa: E402
from state import Refused, Store, unique  # noqa: E402


def text(raw):
    """Every string is escaped, so no byte can act on the terminal."""
    document = json.loads(raw, object_pairs_hook=unique)
    return json.dumps(document, indent=1, ensure_ascii=True)


def prose(raw):
    """The policy is Markdown. Escape everything but its line breaks."""
    return "\n".join(line.encode("unicode_escape").decode("ascii") for line in raw.decode("utf-8").split("\n"))


SHOWN = {(): ("schema", text), ("policy",): ("apple_policy", prose)}


def main():
    if tuple(sys.argv[1:]) not in SHOWN:
        raise SystemExit("Expected no arguments, or policy")
    key, show = SHOWN[tuple(sys.argv[1:])]
    home = Path(pwd.getpwuid(os.getuid()).pw_dir)
    folder = home / "Library/BrowserEngineTrialEvidence"
    if not folder.is_dir():
        # Opening the store would create it, and with it a first attempt.
        raise SystemExit("No batch has run")
    try:
        with Store(folder) as state:
            raw = state.kept(key)
        # Compare this line with the receipt before reading any further.
        print(key, len(raw), digest(raw))
        print(show(raw))
    except (Refused, ValueError, RecursionError) as error:
        reason = str(error) if isinstance(error, Refused) else type(error).__name__
        raise SystemExit("Nothing to review. " + reason) from None


if __name__ == "__main__":
    main()
