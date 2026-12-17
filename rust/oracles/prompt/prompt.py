"""Data-only facade for `brain/prompt.py`.

`prompt_source.py` is the live module, verbatim. Its functions read the brain's
own OS (`platforms.local_platform()`) and a `Frame`; here that OS is a
parameter (`local`) and the frame is its four fields:

    frame = {"width": 1920, "height": 1080, "t": 1.5,
             "display": None | {"display_id": 1, "width_pt": 1440.0, "height_pt": 900.0}}

`cursor_px` is `[x, y]` or None; `app_notes` is `[app, [lines]]` or None.
"""

from __future__ import annotations

from types import SimpleNamespace

from freefall import platforms as _platforms
from prompt import prompt_source as _src


def _own_os(local: str):
    """The brain's own OS as data. The live module reads it two ways — directly, through the
    name it bound at import, and through `resolve_platform(None)` — so both answer `local`."""

    class _Patched:
        def __enter__(self):
            self.before = (_platforms.local_platform, _src.local_platform)
            _platforms.local_platform = lambda: local
            _src.local_platform = lambda: local

        def __exit__(self, *_exc):
            _platforms.local_platform, _src.local_platform = self.before

    return _Patched()


def _frame(frame: dict) -> SimpleNamespace:
    """The four fields `build_context` reads off a Frame."""
    display = frame.get("display")
    if display is not None:
        display = SimpleNamespace(
            display_id=display["display_id"],
            width_pt=display["width_pt"],
            height_pt=display["height_pt"],
        )
    return SimpleNamespace(width=frame["width"], height=frame["height"], t=frame["t"], display=display)


def plain_note_flat(text: str) -> str:
    """`plain_note(text)`: the note as one plain line."""
    return _src.plain_note(text)


def system_prompt_flat(
    space: str,
    pointer: bool,
    elements: bool,
    guide: bool,
    platform: str | None,
    language: str,
    app_client: bool,
    draw: bool,
    draw_visible: bool,
    local: str,
) -> str:
    """`system_prompt(...)` with the brain's own OS passed in as `local`."""
    with _own_os(local):
        return _src.system_prompt(
            space,
            pointer=pointer,
            elements=elements,
            guide=guide,
            platform=platform,
            language=language,
            app_client=app_client,
            draw=draw,
            draw_visible=draw_visible,
        )


def build_context_flat(
    task: str,
    frame: dict,
    turn: int,
    max_turns: int,
    held: str,
    confirmed: list[str],
    feedback: list[str],
    tasks_summary: str,
    notes: list[str] | None,
    transcript: list[str] | None,
    cursor_px: list[int] | None,
    hints: list[str] | None,
    dry_run: bool,
    space: str,
    elements: list[str] | None,
    elements_truncated: bool,
    guide: bool,
    app_notes: list | None,
    local: str,
) -> str:
    """`build_context(...)` with the Frame as its fields and the brain's own OS as `local`."""
    with _own_os(local):
        return _src.build_context(
            task=task,
            frame=_frame(frame),
            turn=turn,
            max_turns=max_turns,
            held=held,
            confirmed=confirmed,
            feedback=feedback,
            tasks_summary=tasks_summary,
            notes=notes,
            transcript=transcript,
            cursor_px=None if cursor_px is None else tuple(cursor_px),
            hints=hints,
            dry_run=dry_run,
            space=space,
            elements=elements,
            elements_truncated=elements_truncated,
            guide=guide,
            app_notes=None if app_notes is None else (app_notes[0], list(app_notes[1])),
        )
