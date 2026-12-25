"""List uncovered source lines from a `cargo llvm-cov --all-targets --text`
report: the lines llvm-cov reports with a zero execution count. Derived-code
rows beyond the end of the source file are listed separately.
"""
import re
import sys


import re
import sys


def to_hits(field: str) -> int:
    """llvm-cov renders counts as `123`, `1.27k`, `18.4E`, `3.09M`..."""
    field = field.strip()
    multipliers = {"G": 1_000_000_000, "M": 1_000_000, "E": 1_000_000_000_000,
                   "k": 1000}
    if field and field[-1] in multipliers:
        return int(float(field[:-1]) * multipliers[field[-1]])
    return int(field)


def main(argv: list[str]) -> None:
    if len(argv) != 2:
        print(f"usage: {argv[0]} <llvm-cov-text-report>", file=sys.stderr)
        sys.exit(2)

    current = None
    counts: dict[str, dict[int, int]] = {}
    for raw in open(argv[1], encoding="utf-8"):
        line = raw.rstrip("\n")
        if line.endswith(".rs:") and "|" not in line:
            current = line[:-1]
            continue
        m = re.match(r"^\s*(\d+)\|([^|]*)\|", line)
        if current is None or m is None:
            continue
        hits_field = m.group(2).strip()
        if not hits_field:
            # blank count column: not instrumented
            continue
        counts.setdefault(current, {})[int(m.group(1))] = to_hits(hits_field)

    total = 0
    for path in sorted(counts):
        source = open(path, encoding="utf-8").read().splitlines()
        missed = []
        derived = 0
        for number, hits in sorted(counts[path].items()):
            if hits:
                continue
            if number > len(source):
                derived += 1
                continue
            missed.append(number)
        total += len(missed)
        if missed:
            print(f"{path}  ({len(missed)} uncovered of {len(counts[path])})")
            groups = []
            cur = [missed[0]]
            for n in missed[1:]:
                if n == cur[-1] + 1:
                    cur.append(n)
                else:
                    groups.append(cur)
                    cur = [n]
            groups.append(cur)
            for g in groups:
                if len(g) > 12:
                    print(f"    {g[0]}..{g[-1]}")
                else:
                    for n in g:
                        text = source[n - 1].strip() if n - 1 < len(source) else "?"
                        print(f"    {n}: {text[:110]}")
        if derived:
            print(f"{path}: {derived} derive-generated virtual rows skipped")
    print(f"TOTAL: {total} uncovered source lines")


if __name__ == "__main__":
    main(sys.argv)
