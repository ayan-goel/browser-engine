"""Connect the reserved VM to the disposable script worker study."""
from pathlib import Path
import sys

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "crates/script/reserve"))
from vm import change, patch

if __name__ == "__main__":
    # The offline document study reuses the same patched private tree.
    patch()
    from worker import install
    install(change)
