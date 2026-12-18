"""Data-only facade for `tasks/routines.py`: the checks a recorded task passes
before it is saved, the plan and step readers, and the recording state machine.

`routines_source.py` is the live module, verbatim. A `Step` is its four fields
as a dict (`action`, `role`, `label`, `word`), a `Routine` its payload, a
`Recording` its four fields. A command is `{"verb", "args", "raw"}` — the
`Command` dataclass's fields the module reads. `RoutineError` is a
`ValueError`; the flat surface raises that base class with the same message.
`Step.resolve` stays in Python: it rebuilds a command line through `parse_line`
and `ElementTable`, which upstream's Rust lines crate already carries.
"""

from __future__ import annotations

from dataclasses import asdict

from freefall.commands import Command
from routines import routines_source as _src


def _recording(state: dict) -> _src.Recording:
    return _src.Recording(state["request"], state["target"], [_src.Step(**s) for s in state["steps"]], state["eligible"])


def _state(rec: _src.Recording) -> dict:
    return {"request": rec.request, "target": rec.target, "steps": [asdict(s) for s in rec.steps], "eligible": rec.eligible}


def public_line_flat(value: str, limit: int) -> bool:
    """`_public_line(value, limit)`."""
    return _src._public_line(value, limit)


def search_field_flat(el: dict) -> bool:
    """`_search_field(el)`."""
    return _src._search_field(el)


def word_flat(request: str, index) -> str:
    """`_word(request, index)`; a `ValueError` for a word it cannot use."""
    return _src._word(request, index)


def valid_goal_flat(request: str, target: str) -> bool:
    """`_valid_goal(request, target)`."""
    return _src._valid_goal(request, target)


def step_payload_flat(action: str, role: str, label: str, word: int | None) -> dict:
    """`Step(action, role, label, word).payload()`."""
    return _src.Step(action, role, label, word).payload()


def step_read_flat(data: dict, request: str, where_: str) -> dict:
    """`Step.read(data, request, where_)` as its fields."""
    try:
        return asdict(_src.Step.read(data, request, where_))
    except _src.RoutineError as exc:
        raise ValueError(str(exc)) from None


def routine_payload_flat(request: str, target: str, steps: list) -> dict:
    """`Routine(request, target, steps).payload()`."""
    return _src.Routine(request, target, tuple(_src.Step(**s) for s in steps)).payload()


def routine_read_flat(data: dict, where_: str) -> dict:
    """`Routine.read(data, where_)` as its payload."""
    try:
        return _src.Routine.read(data, where_).payload()
    except _src.RoutineError as exc:
        raise ValueError(str(exc)) from None


def recording_new_flat(request: str, target: str) -> dict:
    """`Recording(request, target)` as its fields."""
    return _state(_src.Recording(request, target))


def recording_acknowledge_flat(state: dict, cmd: dict, hit: dict | None) -> dict:
    """`Recording(...).acknowledge(Command(...), hit)`; the state afterwards."""
    rec = _recording(state)
    rec.acknowledge(Command(verb=cmd["verb"], args=cmd["args"], raw=cmd["raw"]), hit)
    return _state(rec)


def recording_candidate_flat(state: dict, status: str) -> dict | None:
    """`Recording(...).candidate(status)` as a payload, or None."""
    routine = _recording(state).candidate(status)
    return routine.payload() if routine is not None else None
