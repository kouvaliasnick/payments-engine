"""Check simple inline local Markdown links and heading fragments in discovery notes."""
import argparse
import re
from pathlib import Path
from urllib.parse import unquote, urlsplit


def anchors(path):
    names = set()
    for title in re.findall(r"^#{1,6}\s+(.+)$", path.read_text(encoding="utf-8"), re.M):
        base = re.sub(r"[^\w -]", "", title.strip().lower()).replace(" ", "-")
        name = base
        suffix = 0
        while name in names:
            suffix += 1
            name = f"{base}-{suffix}"
        names.add(name)
    return names


def check(root):
    count = errors = skipped = 0
    files = sorted(root.rglob("*.md"))
    if not files:
        raise SystemExit("No Markdown files found")
    for path in files:
        if root not in path.resolve().parents:
            raise SystemExit(f"Outside workspace: {path}")
        fenced = False
        for line_no, line in enumerate(path.read_text(encoding="utf-8").splitlines(), 1):
            if line.lstrip().startswith(("```", "~~~")):
                fenced = not fenced
                continue
            if fenced:
                continue
            for raw in re.findall(r"\]\(([^\s()]+)\)", re.sub(r"`[^`]*`", "", line)):
                link = urlsplit(raw)
                location = f"{path.relative_to(root)}:{line_no}"
                target = (path.parent / unquote(link.path)).resolve() if link.path else path.resolve()
                if link.scheme or link.netloc or (target != root and root not in target.parents):
                    print(f"{location} review external link manually")
                    skipped += 1
                    continue
                count += 1
                if not target.exists():
                    print(f"{location} missing target {raw}")
                    errors += 1
                elif link.fragment:
                    if target.suffix != ".md" or not target.is_file():
                        print(f"{location} review fragment manually: {raw}")
                        skipped += 1
                    elif unquote(link.fragment) not in anchors(target):
                        print(f"{location} missing heading {raw}")
                        errors += 1
    print(f"{len(files)} documents, {count} local links, {errors} errors, {skipped} manual checks")
    return int(errors > 0)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("workspace", type=Path)
    raise SystemExit(check(parser.parse_args().workspace.resolve()))
