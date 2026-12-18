"""Data-only facade for `app_notes.py`'s validation: how app names compare, the
shown-name hint, and the two checks the store makes before it writes.

`app_notes_source.py` is the live module, byte for byte. `running` is the
`(bundle file name, shown name)` pairs as lists. `AppNotesError` is a
`ValueError`; the flat surface raises that base class with the same message.
"""

from __future__ import annotations

from app_notes import app_notes_source as _src


def app_key_flat(name: str) -> str:
    """`app_key(name)`."""
    return _src.app_key(name)


def shown_name_hint_flat(app: str, running: list) -> str | None:
    """`shown_name_hint(app, running)`, the pairs as given (a list unpacks like a tuple)."""
    return _src.shown_name_hint(app, list(running))


def check_app_flat(name: str) -> str:
    """`_check_app(name)`."""
    try:
        return _src._check_app(name)
    except _src.AppNotesError as exc:
        raise ValueError(str(exc)) from None


def check_line_flat(line: str) -> str:
    """`_check_line(line)`."""
    try:
        return _src._check_line(line)
    except _src.AppNotesError as exc:
        raise ValueError(str(exc)) from None
