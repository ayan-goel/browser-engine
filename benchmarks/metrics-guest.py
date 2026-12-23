"""Compare fixed v4 text workloads with native replies under ordinary guest limits."""
import subprocess
import sys

from page_document import packet


def reply(command, data):
    return subprocess.run([*command, "--page"], input=data, env={}, capture_output=True,
                          check=True, timeout=5).stdout


def check(worker, reference, name, text, width, size=16, reject=False):
    html = f"<style>body{{margin:0;font-size:{size}px}}</style><a href=next>{text}</a>"
    data = packet(html.encode(), 3, width=width, height=480)
    guest = reply([worker, "1", "1", "3"], data)
    native = reply([reference], data)
    if guest != native:
        raise ValueError(f"{name} {width}: replies differ")
    # Equality alone could accept a shared failure. Require the entire
    # frame or the exact empty v4 layout rejection on the original operation.
    if reject:
        if guest != b"BE\x04\x08" + data[4:28] + bytes(4):
            raise ValueError("expected a layout refusal without pixels")
    elif guest[:4] != b"BE\x04\x06" or len(guest) < 46 + width * 480 * 4:
        raise ValueError(f"{name} {width}: missing frame")
    print(name, width, len(guest))


def main(worker, reference):
    for width in (320, 2048):
        check(worker, reference, "marks", "e\u0301 AV □ 😀 " * 100, width)
        check(worker, reference, "stack", "A\u0308\u0301 To q\u0300\u0304 😀\u036fAV " * 30, width)
        check(worker, reference, "plain", "A Very Tall wall. To AV Words fly. " * 60, width)
    # Count the input scalars before Latin composition. Keep this one
    # indivisible word at 1 px to isolate admission from large masks.
    for count in (4095, 4096, 4097):
        text = ("e\u0301" * 2049)[:count]
        check(worker, reference, f"scalars-{count}", text, 320, 1, count > 4096)


if __name__ == "__main__":
    main(*sys.argv[1:])
