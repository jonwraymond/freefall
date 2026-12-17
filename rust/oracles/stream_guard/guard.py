"""Data-only surface of `freefall.brain.stream_guard.StreamGuard` (the module
next to this file, verbatim): the guard's state as a dict, so `feed` is a pure
function of (state, chunk) and every call can be recorded and replayed.

A chunk is a plain `str` (passes through, as in the source) or a `Delta` as a
dict: `{"text": ..., "offset": ..., "attempt": ...}`. Offsets are Python `str`
offsets: code points, not bytes. `pending` is a list of `[offset, text]`
pairs (JSON object keys would be strings).
"""

from __future__ import annotations

from freefall.providers.base import Delta as LiveDelta

from .stream_guard import MAX_PENDING, StreamGuard, Delta


def initial() -> dict:
    """A new guard's state."""
    return {
        "text": "",
        "attempt": 0,
        "got": "",
        "pending": [],
        "repeats": 0,
        "reordered": 0,
        "restarts": 0,
        "diverged": None,
    }


def _restore(state: dict) -> StreamGuard:
    g = StreamGuard()
    g.text = state["text"]
    g.attempt = state["attempt"]
    g._got = state["got"]
    g._pending = {int(o): s for o, s in state["pending"]}
    g.repeats = state["repeats"]
    g.reordered = state["reordered"]
    g.restarts = state["restarts"]
    g.diverged = state["diverged"]
    return g


def _save(g: StreamGuard) -> dict:
    return {
        "text": g.text,
        "attempt": g.attempt,
        "got": g._got,
        "pending": [[o, s] for o, s in g._pending.items()],
        "repeats": g.repeats,
        "reordered": g.reordered,
        "restarts": g.restarts,
        "diverged": g.diverged,
    }


def feed(state: dict, chunk) -> dict:
    """`StreamGuard.feed`: the new state, with the text to pass on as `emit`."""
    g = _restore(state)
    if isinstance(chunk, LiveDelta):
        # The module here is a verbatim copy, so its `isinstance(chunk, Delta)`
        # is against the copy's class: a live Delta is rebuilt as one.
        chunk = {"text": str(chunk), "offset": chunk.offset, "attempt": chunk.attempt}
    if isinstance(chunk, dict):
        chunk = Delta(chunk["text"], chunk["offset"], chunk["attempt"])
    emit = g.feed(chunk)
    out = _save(g)
    out["emit"] = emit
    return out


def missing(state: dict) -> int:
    """`StreamGuard.missing`: chunks still waiting for a gap that never filled."""
    return _restore(state).missing


def max_pending() -> int:
    """`stream_guard.MAX_PENDING`."""
    return MAX_PENDING
