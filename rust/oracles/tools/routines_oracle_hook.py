"""pytest plugin: route the real test flow through the rust-anything oracle wrappers.

`rust-anything record --from-tests` captures calls to the functions *defined in
the unit's directory* (`rust/oracles/routines/`), so the live tests must call
the oracle. Tests only call the live classes and functions; the tracer then
records the exact arguments the tests produced.

    PYTHONPATH=rust/oracles:rust/oracles/tools pytest -p routines_oracle_hook tests/test_routines.py ...

Every wrapped call runs the live code first, then the flat oracle on the same
data (a recording's state before the call, a command as its fields), and
asserts the results agree — a raised `RoutineError`'s message included (the
flat surface raises its base class, `ValueError`).
"""

from __future__ import annotations

from dataclasses import asdict, is_dataclass

import freefall.tasks.routines as _live
from routines import routines as _oracle


def _state(rec) -> dict:
    return {"request": rec.request, "target": rec.target, "steps": [asdict(s) for s in rec.steps], "eligible": rec.eligible}


def _cmd(cmd) -> dict:
    return {"verb": cmd.verb, "args": cmd.args, "raw": cmd.raw}


def _compare(flat, live):
    """Run both; a `ValueError` on either side must meet the same message on the other."""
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
    if isinstance(got, _live.Routine):
        expected = got.payload()
    else:
        expected = asdict(got) if is_dataclass(got) else got  # a Step: the oracle returns its fields
    assert flat_got == expected, (expected, flat_got)
    return got


LIVE_ACK = _live.Recording.acknowledge
LIVE_CANDIDATE = _live.Recording.candidate
LIVE_STEP_READ = _live.Step.read.__func__
LIVE_ROUTINE_READ = _live.Routine.read.__func__
LIVE_FNS = {name: getattr(_live, name) for name in ("_public_line", "_search_field", "_word", "_valid_goal")}


def _acknowledge(self, cmd, hit=None):
    before = _state(self)
    LIVE_ACK(self, cmd, hit)
    after = _state(self)
    flat = _oracle.recording_acknowledge_flat(before, _cmd(cmd), hit)
    assert flat == after, (after, flat)
    return None


def _candidate(self, status):
    got = LIVE_CANDIDATE(self, status)
    flat = _oracle.recording_candidate_flat(_state(self), status)
    assert flat == (got.payload() if got is not None else None), (got, flat)
    return got


def _routine_read(data, where="routine"):
    return _compare(lambda: _oracle.routine_read_flat(data, where), lambda: LIVE_ROUTINE_READ(data, where))


def pytest_configure(config):  # noqa: ANN001
    _live.Recording.acknowledge = _acknowledge
    _live.Recording.candidate = _candidate
    _live.Step.read = classmethod(lambda cls, data, request, where="routine step": _compare(
        lambda: _oracle.step_read_flat(data, request, where), lambda: LIVE_STEP_READ(cls, data, request, where)))
    _live.Routine.read = classmethod(lambda cls, data, where="routine": _compare(
        lambda: _oracle.routine_read_flat(data, where), lambda: LIVE_ROUTINE_READ(cls, data, where)))
    wrapped = {
        "_public_line": lambda value, limit: _compare(lambda: _oracle.public_line_flat(value, limit), lambda: LIVE_FNS["_public_line"](value, limit)),
        "_search_field": lambda el: _compare(lambda: _oracle.search_field_flat(el), lambda: LIVE_FNS["_search_field"](el)),
        "_word": lambda request, index: _compare(lambda: _oracle.word_flat(request, index), lambda: LIVE_FNS["_word"](request, index)),
        "_valid_goal": lambda request, target: _compare(lambda: _oracle.valid_goal_flat(request, target), lambda: LIVE_FNS["_valid_goal"](request, target)),
    }
    for name, fn in wrapped.items():
        setattr(_live, name, fn)
