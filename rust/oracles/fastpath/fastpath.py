"""Data-only facade for the safety gate's fast path: `fast_name_ok`, the field
names it reads (`SENSITIVE_FIELD`), `SafetyGate.fast_field`, and the three
element helpers in `commands.py` it stands on.

`gate_source.py` and `commands_source.py` are the live modules, verbatim.
`fast_field` reads nothing of the gate object it is a method of, so it is
called unbound. Elements are the dicts the brain builds.
"""

from __future__ import annotations

from fastpath import commands_source as _cmd
from fastpath import gate_source as _gate


def fast_name_ok_flat(text: str) -> bool:
    """`gate.fast_name_ok(text)`."""
    return _gate.fast_name_ok(text)


def sensitive_field_flat(text: str) -> bool:
    """`bool(gate.SENSITIVE_FIELD.search(text))`."""
    return bool(_gate.SENSITIVE_FIELD.search(text))


def element_name_flat(el: dict) -> str:
    """`commands.element_name(el)`."""
    return _cmd.element_name(el)


def element_names_flat(el: dict) -> list:
    """`commands.element_names(el)`."""
    return _cmd.element_names(el)


def element_dialog_flat(el: dict) -> str:
    """`commands.element_dialog(el)`."""
    return _cmd.element_dialog(el)


def fast_field_flat(el: dict) -> bool:
    """`SafetyGate.fast_field(el)` (a staticmethod)."""
    return _gate.SafetyGate.fast_field(el)
