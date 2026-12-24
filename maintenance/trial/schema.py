"""Show the kept CT schema to a reviewer. Reads one private file, no network."""
import json
import os
from pathlib import Path
import pwd
import sys

from publishers import digest
from state import Refused, Store, unique


def text(raw):
    """Every string is escaped, so no byte can act on the terminal."""
    document = json.loads(raw, object_pairs_hook=unique)
    return json.dumps(document, indent=1, ensure_ascii=True)


def main():
    if len(sys.argv) != 1:
        raise SystemExit("Expected no arguments")
    home = Path(pwd.getpwuid(os.getuid()).pw_dir)
    folder = home / "Library/BrowserEngineTrialEvidence"
    if not folder.is_dir():
        # Opening the store would create it, and with it a first attempt.
        raise SystemExit("No batch has run")
    try:
        with Store(folder) as state:
            raw = state.schema()
        # Compare this line with the receipt before reading any further.
        print("schema", len(raw), digest(raw))
        print(text(raw))
    except (Refused, ValueError, RecursionError) as error:
        reason = str(error) if isinstance(error, Refused) else type(error).__name__
        raise SystemExit("No schema to review. " + reason) from None


if __name__ == "__main__":
    main()
