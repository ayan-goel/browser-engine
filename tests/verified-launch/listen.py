"""Hold one loopback listener for the access probe and its single control."""
from pathlib import Path
import socket
import sys

with socket.socket() as listener:
    listener.bind(("127.0.0.1", 0))
    listener.listen()
    path = Path(sys.argv[1])
    staged = path.with_suffix(".new")
    staged.write_text(str(listener.getsockname()[1]))
    staged.rename(path)
    listener.accept()[0].close()
    # The unsandboxed control connects once. Any later connection means that
    # a sandboxed worker reached the network, so stop and let the run fail.
    listener.accept()[0].close()
    raise SystemExit("A worker reached the listener")
