"""Validate repository-local references and the D0 evidence tables."""
import re
from pathlib import Path

documents = [Path(name) for name in ("README.md", "SPEC.md", "AGENTS.md")]
documents.extend(sorted(Path("docs").rglob("*.md")))
documents.extend(sorted(Path("benchmarks").glob("*.md")))
documents.extend(sorted(Path("tests/compat").glob("*.md")))
errors = []


def headings(path):
    names = re.findall(r"^#+ (.*)$", path.read_text(), re.M)
    return {re.sub(r"[^\w -]", "", name.lower()).replace(" ", "-") for name in names}


def tables(path, source):
    # Treat each contiguous table as one unit. A valid row separated from
    # its header by unrelated source text will otherwise pass a pipe count.
    for match in re.finditer(r"(?:^\|.*\|[ \t]*(?:\n|$))+", source, re.M):
        lines = match.group().splitlines()
        if len(lines) < 2 or not re.fullmatch(r"\|(?: *:?-{3,}:? *\|)+", lines[1]):
            errors.append(f"{path} has an orphaned table near {lines[0][:50]}")
        elif any(line.count("|") != lines[0].count("|") for line in lines):
            errors.append(f"{path} has inconsistent columns near {lines[0][:50]}")


for doc in documents:
    source = doc.read_text()
    tables(doc, source)
    for link in re.findall(r"\]\(([^)]+)\)", source):
        if "://" in link:
            continue
        name, _, anchor = link.partition("#")
        target = doc.parent / name if name else doc
        if not target.exists() or (anchor and anchor not in headings(target)):
            errors.append(f"{doc} has a broken reference to {link}")

spec = Path("SPEC.md").read_text()
start, separator, history = spec.partition("## Revision record")
if not separator or re.search(r"^\| [0-9]+\.", start, re.M):
    errors.append("Keep revision rows under the revision record heading.")
if not re.search(r"^\| [0-9]+\.", history, re.M):
    errors.append("The revision record needs at least one entry.")
index = Path("docs/decisions/README.md").read_text()
for decision in Path("docs/decisions").glob("[0-9]*.md"):
    if f"]({decision.name})" not in index:
        errors.append(f"{decision} is missing from the decision index.")
if errors:
    raise SystemExit("\n".join(errors))
print(f"Validated {len(documents)} documents.")
