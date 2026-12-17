"""Prints what differs between two locks of packages: lock_changes.py <old> <new>."""

import sys
from pathlib import Path


def read(file: str) -> dict[str, str]:
    """Version by package; both kinds of locks have them in the same columns."""
    path = Path(file)
    lines = path.read_text().splitlines() if path.exists() else []
    rows = [l.split("\t") for l in lines if l.strip() and not l.startswith("#")]
    return {row[1]: row[3] for row in rows}


old, new = read(sys.argv[1]), read(sys.argv[2])
changes = [f"  {n}: {old.get(n, 'nový')} → {new.get(n, 'odebraný')}" for n in sorted(old | new) if old.get(n) != new.get(n)]
print("\n".join(changes) or "  beze změny")
