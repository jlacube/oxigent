"""Normalisation helpers for checks that compare model-written text (C001-T-097; SW-C-14).

Each check that compares text the model wrote uses these, and is proven on at least 3 solved
variants in different accepted forms and 1 wrong answer, kept beside the check
(eval/FORMAT.md, "Proof rule").
"""

from __future__ import annotations

import re

_THOUSANDS = re.compile(r"(?<=\d)[,_ ](?=\d{3}\b)")
_TRAILING_ZEROS = re.compile(r"\b(\d+)\.0+\b")


def lines(text: str) -> str:
    """Line endings to LF, trailing white space of each line removed, outer blank lines removed."""
    text = text.replace("\r\n", "\n").replace("\r", "\n")
    return "\n".join(line.rstrip() for line in text.split("\n")).strip("\n")


def number_formats(text: str) -> str:
    """Thousands separators removed ("1,000", "1 000", "1_000" become "1000") and trailing zero
    decimals dropped ("3.0" becomes "3")."""
    return _TRAILING_ZEROS.sub(r"\1", _THOUSANDS.sub("", text))


def normalise(text: str, *, case: bool = False, numbers: bool = False) -> str:
    """The comparison form of `text`: `lines`, then optionally letter case folded (only where the
    scenario allows it) and number formats unified."""
    out = lines(text)
    if numbers:
        out = number_formats(out)
    if case:
        out = out.casefold()
    return out


def same(a: str, b: str, **kwargs: bool) -> bool:
    """Whether `a` and `b` are equal after `normalise` with the same options."""
    return normalise(a, **kwargs) == normalise(b, **kwargs)
