"""The data-only surface of `freefall.instant` (the module next to this file,
verbatim): `Intent` as a dict, `frame` as a dict, tuples as lists. `is_browser`
and `resolve_platform` are exported from the modules themselves.
"""

from __future__ import annotations

import dataclasses
import types

from . import instant_source as _src
from .instant_source import is_browser  # noqa: F401
from .platforms_source import resolve_platform  # noqa: F401


def match_flat(text: str, last_scroll: dict | None = None, now: float | None = None, platform: str | None = None, app: str | None = None) -> dict | None:
    """`instant.match(...)`: the Intent as its fields, or None (send it to the model).
    `last_scroll` is {"t": time, "dx": int, "dy": int} or None."""
    ls = None if last_scroll is None else (last_scroll["t"], last_scroll["dx"], last_scroll["dy"])
    out = _src.match(text, last_scroll=ls, now=now, platform=platform, app=app)
    return None if out is None else dataclasses.asdict(out)


def plan_lines(intent: dict, width: int, height: int, pointer: list | None = None) -> list[str]:
    """`instant.plan(...)`: the command lines for an Intent given as its fields.

    `InstantError` (a ValueError) is raised as a plain ValueError carrying the
    same message: the message is the user-facing contract, and the bridge can
    only raise the built-in exception classes."""
    try:
        return _src.plan(_src.Intent(**intent), width, height, None if pointer is None else (pointer[0], pointer[1]))
    except _src.InstantError as exc:
        raise ValueError(str(exc)) from None


def pointer_in_frame_flat(gx, gy, frame: dict, displays: dict) -> list[int] | None:
    """`instant.pointer_in_frame(gx, gy, frame, displays)` with `frame` as
    {"meta": {...}, "width": w, "height": h}."""
    f = types.SimpleNamespace(meta=frame["meta"], width=frame["width"], height=frame["height"])
    out = _src.pointer_in_frame(gx, gy, f, displays)
    return None if out is None else [out[0], out[1]]
