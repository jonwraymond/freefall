"""pytest plugin: route the real test flow through the rust-anything oracle wrappers.

`rust-anything record --from-tests` captures calls to the functions *defined in
the unit's directory* (`rust/oracles/app_notes/`), so the live tests must call
the oracle. Tests only call the live functions; the tracer then records the
exact arguments the tests produced.

    PYTHONPATH=rust/oracles:rust/oracles/tools pytest -p app_notes_oracle_hook tests/test_app_notes.py

Every wrapped call runs the live function first, then the flat oracle on the
same arguments, and asserts the results agree — a raised `AppNotesError`'s
message included (the flat surface raises its base class, `ValueError`).
"""

from __future__ import annotations

import freefall.app_notes as _live
from app_notes import app_notes as _oracle

LIVE = {"app_key": _live.app_key, "shown_name_hint": _live.shown_name_hint, "check_app": _live._check_app, "check_line": _live._check_line}


def _both(flat, live):
    try:
        got = live()
    except ValueError as exc:
        try:
            flat_got = flat()
        except ValueError as flat_exc:
            assert str(flat_exc) == str(exc), (exc, flat_exc)
        else:
            raise AssertionError(f"oracle returned {flat_got!r} where the live module raises: {exc}") from exc
        raise exc
    flat_got = flat()
    assert flat_got == got, (got, flat_got)
    return got


def wrap_app_key(name):
    return _both(lambda: _oracle.app_key_flat(name), lambda: LIVE["app_key"](name))


def wrap_shown_name_hint(app, running):
    pairs = [list(pair) for pair in running]
    return _both(lambda: _oracle.shown_name_hint_flat(app, pairs), lambda: LIVE["shown_name_hint"](app, running))


def wrap_check_app(name):
    return _both(lambda: _oracle.check_app_flat(name), lambda: LIVE["check_app"](name))


def wrap_check_line(line):
    return _both(lambda: _oracle.check_line_flat(line), lambda: LIVE["check_line"](line))


def pytest_configure(config):  # noqa: ANN001
    _live.app_key = wrap_app_key
    _live.shown_name_hint = wrap_shown_name_hint
    _live._check_app = wrap_check_app
    _live._check_line = wrap_check_line
