"""Record the upstream instant-command tests through the oracle module.

Every call the suite makes to `freefall.instant.match`, `plan`,
`pointer_in_frame`, `is_browser` or `resolve_platform` is replayed through the
oracle's verbatim copy and the result must agree. A `match` with `now` left to
the clock and a last scroll is not replayed (it is not data).

    PYTHONPATH=rust/oracles:rust/oracles/tools python -m pytest tests/test_instant*.py \\
        tests/test_platform.py -p instant_oracle_hook -q -p no:cacheprovider
"""

from __future__ import annotations

import dataclasses
import pathlib
import sys

import freefall.instant as live

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1]))
from instant import instant as facade  # noqa: E402

_real = {"match": live.match, "plan": live.plan, "pointer_in_frame": live.pointer_in_frame, "is_browser": live.is_browser, "resolve_platform": live.resolve_platform}


def _install() -> None:
    for mod in list(sys.modules.values()):
        if getattr(mod, "is_browser", None) is _real["is_browser"] and mod is not live:
            pass  # is_browser is called through freefall.instant only


def _match(text, *, last_scroll=None, now=None, platform=None, app=None):
    out = _real["match"](text, last_scroll=last_scroll, now=now, platform=platform, app=app)
    if last_scroll is not None and now is None:
        return out  # reads the clock: not data, not replayed
    ls = None if last_scroll is None else {"t": last_scroll[0], "dx": last_scroll[1], "dy": last_scroll[2]}
    flat = facade.match_flat(text, ls, now, platform, app)
    assert (None if out is None else dataclasses.asdict(out)) == flat, (text, out, flat)
    return out


def _plan(intent, width, height, pointer=None):
    try:
        out = _real["plan"](intent, width, height, pointer)
    except Exception as exc:  # noqa: BLE001
        try:
            facade.plan_lines(dataclasses.asdict(intent), width, height, None if pointer is None else list(pointer))
        except Exception as flat:  # noqa: BLE001
            # InstantError is a ValueError; the flat surface raises the plain ValueError.
            assert isinstance(flat, ValueError) and str(flat) == str(exc), (exc, flat)
        else:
            raise AssertionError(("oracle did not raise", exc))
        raise
    flat = facade.plan_lines(dataclasses.asdict(intent), width, height, None if pointer is None else list(pointer))
    assert out == flat, (intent, out, flat)
    return out


def _pointer(gx, gy, frame, displays):
    out = _real["pointer_in_frame"](gx, gy, frame, displays)
    flat = facade.pointer_in_frame_flat(gx, gy, {"meta": frame.meta, "width": frame.width, "height": frame.height}, displays)
    assert (None if out is None else [out[0], out[1]]) == flat, (gx, gy, frame.meta, displays, out, flat)
    return out


def _is_browser(app):
    out = _real["is_browser"](app)
    assert out == facade.is_browser(app), (app, out)
    return out


def _resolve(platform):
    out = _real["resolve_platform"](platform)
    assert out == facade.resolve_platform(platform), (platform, out)
    return out


live.match = _match
live.plan = _plan
live.pointer_in_frame = _pointer
live.is_browser = _is_browser
live.resolve_platform = _resolve
_install()


def pytest_collection_finish(session):
    _install()
