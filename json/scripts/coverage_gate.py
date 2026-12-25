"""Enforce the tinyjson 100% line-coverage rule.

Reads the per-line report produced by `cargo llvm-cov --all-targets --text`
-- llvm-cov's own line coverage, computed exactly the way its HTML and
summary views render it -- and fails when any source line of `src/` shows a
zero execution count, i.e. when no test binary executed it. Blank count
columns (lines outside all regions) and `#[derive]`-generated rows past the
end of a source file are measurement metadata, not source lines, and stay
out of the metric. See AGENTS.md ("Coverage") for the rule and for how
provably-unreachable code must be annotated.

Exit status: 0 when every instrumented source line ran, 1 otherwise
(printing the offending file, line and source text).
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

THRESHOLD = 100  # percent of instrumented lines required to have executed


def fail(msg: str) -> None:
    print(f"coverage gate: FAIL: {msg}")
    sys.exit(1)


def parse(report_path: str) -> tuple[dict[str, dict[int, int]], dict[str, int]]:
    """Parse `llvm-cov --text` output into per-file {line: hits} tables.

    Returns (per-file counts, per-file instrumented line bookkeeping). Lines
    llvm-cov attributes past the end of a source file are compiler-generated
    expansions (#[derive] impl bodies, ...) with no writable source line; they
    are counted but never fail the gate, and the derived-region rows are
    reported for transparency.
    """
    counts: dict[str, dict[int, int]] = {}

    with open(report_path, encoding="utf-8") as report:
        for raw in report:
            line = raw.rstrip("\n")
            if line.endswith(".rs:") and "|" not in line:
                current = line[:-1]
                continue

            m = re.match(r"^\s*(\d+)\|([^|]*)\|(.*)$", line)
            if current is None or m is None:
                continue
            hits_field = m.group(2).strip()
            if not hits_field:
                # llvm-cov leaves the count column empty for lines that are
                # not part of any region (comments, blank lines); they are
                # not instrumented and cannot fail the rule
                continue
            number = int(m.group(1))
            counts.setdefault(current, {})[number] = to_hits(hits_field)

    return counts


def main(argv: list[str]) -> None:
    if len(argv) != 2:
        fail(f"usage: {argv[0]} <llvm-cov-text-report>")

    counts = parse(argv[1])
    if not counts:
        fail("no source files found in the report")

    instrumented = 0
    missed: list[tuple[str, int]] = []
    derived = 0
    for path, lines in sorted(counts.items()):
        source_lines = len(open(path, encoding="utf-8").read().splitlines())
        for number in sorted(lines):
            if number > source_lines:
                # llvm-cov attributes #[derive(...)]-generated code to virtual
                # line numbers past the end of the source file; those rows
                # have no writable source line, so the rule does not measure
                # them
                derived += 1
                continue
            instrumented += 1
            if lines[number] == 0:
                missed.append((path, number))

    executed = instrumented - len(missed)
    percent = 100.0 * executed / instrumented if instrumented else 0.0
    print(
        f"coverage gate: {executed}/{instrumented} instrumented source lines ran "
        f"({percent:.2f}%); requirement is {THRESHOLD}%"
    )
    if derived:
        print(f"coverage gate: {derived} derive-generated virtual rows skipped")
    if percent < THRESHOLD:
        for path, number in missed:
            source = open(path, encoding="utf-8").read().splitlines()
            text = source[number - 1].strip() if number - 1 < len(source) else "?"
            short = path.split("/src/")[-1]
            print(f"  uncovered: {short}:{number}: {text}")
        fail(
            "uncovered lines remain: every instrumented line of src/ must run "
            "in at least one test; if a line provably cannot run, restructure "
            "it away or annotate it (see AGENTS.md, Coverage)"
        )
    print("coverage gate: OK")


if __name__ == "__main__":
    main(sys.argv)
