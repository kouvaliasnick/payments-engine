"""Create missing discovery notes without replacing local work."""
import argparse
from pathlib import Path


def start(destination):
    templates = Path(__file__).resolve().parents[1] / "assets" / "workspace"
    if not (templates / "SYNC.md").is_file():
        raise SystemExit("Missing workspace templates")
    root = destination.absolute()
    files = sorted(p for p in templates.rglob("*") if p.is_file())
    targets = [(p, root / p.relative_to(templates)) for p in files]
    for _, target in targets:
        for folder in target.parents:
            if folder.is_symlink() or (folder.exists() and not folder.is_dir()):
                raise SystemExit(f"Unsafe or conflicting directory: {folder}")
            if folder == root:
                break
        if target.is_symlink() or (target.exists() and not target.is_file()):
            raise SystemExit(f"Unsafe or conflicting file: {target}")
    for source, target in targets:
        target.parent.mkdir(parents=True, exist_ok=True)
        try:
            with target.open("xb") as output:
                output.write(source.read_bytes())
        except FileExistsError:
            print("Kept", target)
        else:
            print("Created", target)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("destination", type=Path)
    start(parser.parse_args().destination)
