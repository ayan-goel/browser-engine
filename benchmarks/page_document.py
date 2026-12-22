"""Deterministic documentation pages and v4 packets for the page cost study."""
import struct

WORDS = ("the engine reads each value once and keeps it with its owner so that a caller "
         "can replace the buffer without another copy when several readers share a stream "
         "this method returns an error if the limit is zero or the range is out of order").split()
SECTIONS = ("nav", "sidebar", "content", "footer", "search", "toc", "banner", "table", "card", "hint")
PARTS = ("title", "body", "item", "link", "icon", "label", "row", "code", "meta", "group", "list", "note")


def sheet():
    """About 24 KiB of the selectors and properties a documentation theme uses."""
    rules = [":root{--fg:#1b1b1b;--accent:#0a58ca}",
             "*{box-sizing:border-box}",
             "body{margin:0;font:16px/1.6 serif;color:#1b1b1b;background:#fff}",
             ".layout{padding:0 24px}", "main{max-width:900px;margin:0 auto;width:900px}",
             "h1{font-size:2.2em;margin:.6em 0 .3em}",
             "h2{font-size:1.6em;border-bottom:1px solid #ddd;margin:1.4em 0 .5em}",
             "h3{font-size:1.25em;margin:1.2em 0 .4em}",
             "p{margin:0 0 1em}", "a{color:#0a58ca;text-decoration:none}", "a:hover{color:#063a86}",
             "code{font-family:monospace;font-size:.9em;background:#f3f4f6;padding:.1em .3em}",
             "pre{background:#f6f8fa;padding:12px;margin:0 0 1em;line-height:1.45}",
             "pre code{background:transparent;padding:0}",
             ".k{color:#a0111f}.s{color:#0a3069}.c{color:#57606a;font-style:italic}.f{color:#6639ba}",
             "ul li{margin:.2em 0}", ".note{border-left:4px solid #0a58ca;padding:8px 16px;background:#eef4ff}",
             "nav.sidebar ul>li a{display:block;padding:2px 0}", "table td{padding:4px 8px}",
             "@media (max-width:700px){main{width:auto}.sidebar{display:none}}"]
    for section in SECTIONS:
        for n, part in enumerate(PARTS):
            rules += [f".{section}-{part}{{padding:{n}px {n + 4}px;margin:0 0 {n}px;color:#33{n:02x}55}}",
                      f".{section} .{section}-{part}>a:focus{{outline:2px solid;display:flex}}",
                      f"main .{section}-{part} a.{part}{{font-weight:bold;border:1px solid #ccc}}"]
    return "\n".join(rules)


def words(seed, count):
    return " ".join(WORDS[(seed * 7 + n * 5 + n * n) % len(WORDS)] for n in range(count))


def section(n):
    code = "".join(
        f'<span class="k">let</span> <span class="f">value_{n}_{i}</span> = read(<span class="s">"key-{i}"</span>);'
        f' <span class="c">// {words(n + i, 4)}</span>\n' for i in range(5))
    rows = "".join(f'<tr class="table-row"><td><code>field_{i}</code></td><td>{words(n * i, 7)}</td></tr>'
                   for i in range(4))
    return (f'<section id="part-{n}" class="content"><h2 class="content-title">Reading part {n}</h2>'
            f'<p class="content-body">{words(n, 38)} <code>read_{n}()</code> {words(n + 1, 14)} '
            f'<a href="part-{n}.html" class="link">{words(n + 2, 3)}</a>. {words(n + 3, 22)}.</p>'
            f'<h3>Errors &amp; limits</h3><p>{words(n + 4, 30)} <em>{words(n, 3)}</em> '
            f'and <strong>{words(n + 5, 2)}</strong>, {words(n + 6, 18)}.</p>'
            f'<ul class="content-list"><li>{words(n, 9)}</li><li><a href="#part-{n}">{words(n + 1, 5)}</a></li>'
            f'<li>{words(n + 2, 12)}</li></ul><pre><code>{code}</code></pre>'
            f'<table class="table"><tbody>{rows}</tbody></table>'
            f'<div class="note"><p>{words(n + 7, 20)}.</p></div></section>\n')


def document(size):
    links = "".join(f'<li class="nav-item"><a href="page-{n}.html">{words(n, 3)}</a></li>' for n in range(40))
    head = ('<!doctype html><html lang="en"><head><meta charset="utf-8"><title>Reading streams</title>'
            '<link rel="stylesheet" href="theme.css"></head><body><div class="layout">'
            f'<nav class="sidebar"><ul>{links}</ul></nav><main><h1>Reading streams</h1>\n')
    parts, used, n = [head], len(head), 0
    while True:
        part = section(n)
        if used + len(part) > size - 32:
            break
        parts.append(part)
        used += len(part)
        n += 1
    tail = "</main></div></body></html>"
    # Pad to the exact size so each ceiling is measured at its boundary.
    text = "".join(parts)
    padding = size - len(text) - len(tail)
    return (text + ("x " * (padding // 2)) + " " * (padding % 2) + tail).encode()


def packet(html, mode, offset=0, width=1024, height=1800, css=None):
    """Mode is the v4 tag. Identifiers are fixed at 1, 1 and 3."""
    body = struct.pack("<HHIBI", width, height, offset, 0, len(html)) + html
    if css and mode != 1:
        name = b"theme.css"
        body += struct.pack("<BHI", 1, len(name), len(css)) + name + css
    return b"BE" + bytes([4, mode]) + struct.pack("<QQQI", 1, 1, 3, len(body)) + body
