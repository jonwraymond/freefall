"""pytest plugin: route the real test flow through the rust-anything oracle wrappers.

`rust-anything record --from-tests` captures calls to the functions *defined in
the unit's directory* (`rust/oracles/prompt/`), so the live tests must call the
oracle. Tests only call the live functions; the tracer then records the exact
arguments the tests produced.

    PYTHONPATH=rust/oracles:rust/oracles/tools pytest -p prompt_oracle_hook \\
        tests/test_guide.py tests/test_app_notes.py ...

Every call to a live `freefall.brain.prompt` function runs the live function
first, then the flat oracle on the same arguments (the Frame as its fields, the
brain's own OS read at call time), and asserts the results agree — a raised
ValueError's message included. Modules that bound the functions by name
(`brain/__init__.py`) are rebound too.
"""

from __future__ import annotations

import sys

import freefall.brain.prompt as _live
from freefall import platforms as _platforms
from prompt import prompt as _oracle

LIVE = {
    "system_prompt": _live.system_prompt,
    "build_context": _live.build_context,
    "plain_note": _live.plain_note,
}


def _frame_dict(frame) -> dict:
    """A live Frame as the four fields the flat oracle takes."""
    d = getattr(frame, "display", None)
    return {
        "width": frame.width,
        "height": frame.height,
        "t": frame.t,
        "display": None
        if d is None
        else {"display_id": d.display_id, "width_pt": d.width_pt, "height_pt": d.height_pt},
    }


def _both(flat, live):
    """Run both: equal results, or the same ValueError message."""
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


def wrap_system_prompt(
    space: str = "pixels",
    *,
    pointer: bool = False,
    elements: bool = False,
    guide: bool = False,
    platform: str | None = None,
    language: str = "",
    app_client: bool = False,
    draw: bool = True,
    draw_visible: bool = False,
) -> str:
    local = _platforms.local_platform()
    return _both(
        lambda: _oracle.system_prompt_flat(
            space, pointer, elements, guide, platform, language, app_client, draw, draw_visible, local
        ),
        lambda: LIVE["system_prompt"](
            space,
            pointer=pointer,
            elements=elements,
            guide=guide,
            platform=platform,
            language=language,
            app_client=app_client,
            draw=draw,
            draw_visible=draw_visible,
        ),
    )


def wrap_build_context(
    *,
    task: str,
    frame,
    turn: int,
    max_turns: int,
    held: str,
    confirmed: list[str],
    feedback: list[str],
    tasks_summary: str = "",
    notes=None,
    transcript=None,
    cursor_px=None,
    hints=None,
    dry_run: bool = False,
    space: str = "pixels",
    elements=None,
    elements_truncated: bool = False,
    guide: bool = False,
    app_notes=None,
) -> str:
    local = _platforms.local_platform()
    return _both(
        lambda: _oracle.build_context_flat(
            task,
            _frame_dict(frame),
            turn,
            max_turns,
            held,
            list(confirmed),
            list(feedback),
            tasks_summary,
            None if notes is None else list(notes),
            None if transcript is None else list(transcript),
            None if cursor_px is None else list(cursor_px),
            None if hints is None else list(hints),
            dry_run,
            space,
            None if elements is None else list(elements),
            elements_truncated,
            guide,
            None if app_notes is None else [app_notes[0], list(app_notes[1])],
            local,
        ),
        lambda: LIVE["build_context"](
            task=task,
            frame=frame,
            turn=turn,
            max_turns=max_turns,
            held=held,
            confirmed=confirmed,
            feedback=feedback,
            tasks_summary=tasks_summary,
            notes=notes,
            transcript=transcript,
            cursor_px=cursor_px,
            hints=hints,
            dry_run=dry_run,
            space=space,
            elements=elements,
            elements_truncated=elements_truncated,
            guide=guide,
            app_notes=app_notes,
        ),
    )


def wrap_plain_note(text) -> str:
    return _both(lambda: _oracle.plain_note_flat(str(text)), lambda: LIVE["plain_note"](text))


def pytest_configure(config):  # noqa: ANN001
    wrapped = {
        "system_prompt": wrap_system_prompt,
        "build_context": wrap_build_context,
        "plain_note": wrap_plain_note,
    }
    for name, fn in wrapped.items():
        setattr(_live, name, fn)
    # Modules already imported with `from .prompt import system_prompt, ...` hold the
    # unwrapped function; tests that import from now on read the wrapped attribute.
    for mod in list(sys.modules.values()):
        for name, fn in wrapped.items():
            if getattr(mod, name, None) is LIVE[name]:
                setattr(mod, name, fn)
