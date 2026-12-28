#!/usr/bin/env python3
"""Lists gaps, corners and paddings in src/ui that are off Spindle's scales.

See notes/design.md. It only reports and always exits 0: many of the lines are
Spotifast's, and changing one that looks right costs a conflict at a merge.
"""
import collections
import pathlib
import re

SPACE = {0, 1, 2, 4, 8, 12, 16, 20, 24, 32, 40, 48, 64}
CORNER = {0, 1, 2, 4, 6, 8, 12, 16, 127}
NUMBER = r"(\d+(?:\.\d+)?)"
RULES = [
    ("gap", re.compile(rf"\badd_space\({NUMBER}\)"), SPACE),
    ("corner", re.compile(rf"\bCornerRadius::same\({NUMBER}\)"), CORNER),
    ("corner", re.compile(rf"\.corner_radius\({NUMBER}\)"), CORNER),
    ("padding", re.compile(rf"\bMargin::same\({NUMBER}\)"), SPACE),
    ("padding", re.compile(rf"\bMargin::symmetric\({NUMBER}, {NUMBER}\)"), SPACE),
]

root = pathlib.Path(__file__).resolve().parent.parent
found = collections.Counter()
for path in sorted((root / "src" / "ui").glob("*.rs")):
    code = path.read_text(encoding="utf-8").split("#[cfg(test)]\nmod tests")[0]
    for line, text in enumerate(code.splitlines(), 1):
        for kind, pattern, scale in RULES:
            for match in pattern.finditer(text):
                off = [value for value in match.groups() if float(value) not in scale]
                if off:
                    found[kind] += 1
                    where = path.relative_to(root)
                    print(f"{where}:{line}: {kind} {', '.join(off)}: {text.strip()}")
print(", ".join(f"{count} {kind}s" for kind, count in found.items()) or "all on the scales")
