"""Print the Chinese copy of one scene: every Phrase::new("...", "...") in order.

Usage: py -3 tools/dump_copy.py scene/edit.rs [--line]
"""
import re
import sys

path = sys.argv[1]
with open(path, encoding="utf-8") as f:
    lines = f.readlines()
src = "".join(lines)

pattern = re.compile(r'Phrase::new\(\s*\n?\s*"((?:[^"\\]|\\.)*)"', re.S)

# Map offsets to line numbers for context.
starts = []
acc = 0
for line in lines:
    starts.append(acc)
    acc += len(line)

def line_of(offset):
    lo, hi = 0, len(starts) - 1
    while lo < hi:
        mid = (lo + hi + 1) // 2
        if starts[mid] <= offset:
            lo = mid
        else:
            hi = mid - 1
    return lo + 1

for m in pattern.finditer(src):
    text = m.group(1).replace("\\n", " / ")
    ln = line_of(m.start())
    print(f"[{ln:4d}] {text}")
