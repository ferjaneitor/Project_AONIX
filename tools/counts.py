"""Set the test counts quoted in the docs: counts.py TOTAL UNIT INTEGRATION DOCTESTS. Run from the repo root."""
import re
import sys

total, unit, integration, doctests = sys.argv[1:5]


def sub(path, pattern, replacement):
    text = open(path, encoding="utf-8", newline="").read()
    new, count = re.subn(pattern, replacement, text)
    assert count == 1, (path, pattern, count)
    open(path, "w", encoding="utf-8", newline="").write(new)


T = "docs/desarrollo/tests-y-fixtures.md"
sub(T, r"\*\*\d+ tests\*\* = \d+ unitarios", f"**{total} tests** = {unit} unitarios")
sub(T, r"\+ \d+ de(\r?\n)integración", rf"+ {integration} de\g<1>integración")
sub(T, r"\+ \d+ doctests", f"+ {doctests} doctests")
sub("README.md", r"\(\d+ tests en verde", f"({total} tests en verde")
sub("docs/desarrollo/README.md", r"Ejecutar los tests \(\d+\):", f"Ejecutar los tests ({total}):")
P = "docs/proyecto/progreso.md"
sub(P, r"\(\*\*\d+ tests\*\* en verde", f"(**{total} tests** en verde")
sub(P, r"# \d+ tests, 0 fallos", f"# {total} tests, 0 fallos")
print("ok counts", total)
