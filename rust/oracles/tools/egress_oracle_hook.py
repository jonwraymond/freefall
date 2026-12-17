"""pytest plugin: route the real test flow through the rust-anything oracle wrappers.

`rust-anything record --from-tests` captures calls to the functions *defined in
the unit's directory* (`rust/oracles/egress/`), so the live tests must call the
oracle. Tests only call the live functions; the tracer then records the exact
arguments the tests produced.

    PYTHONPATH=rust/oracles:rust/oracles/tools pytest -p egress_oracle_hook \\
        tests/test_egress_allowlist.py tests/test_local_planner_keeps_jobs_local_1220.py ...

Every wrapped call runs the live function first, then the flat oracle on the
Config's fields, and asserts the results agree (notes, returned spec, and the
fields a mutating call changes).
"""

from __future__ import annotations

import dataclasses

import freefall.safety.egress as _live

from egress import egress as _oracle

STATE_FIELDS = _oracle.FIELDS


def _state(cfg) -> dict:
    """A live Config as the JSON state the flat oracle takes."""
    import os

    out = {}
    for key in STATE_FIELDS:
        value = getattr(cfg, key)
        if key == "named":
            value = sorted(value)
        elif key in ("allowed_providers", "allowed_deciders"):
            value = list(value)
        out[key] = value
    out["base_urls"] = _oracle._effective_base_urls(cfg, os.environ)
    out["cleartext_ok"] = os.environ.get("FREEFALL_ALLOW_CLEARTEXT_BASE_URL") == "1"
    return out


def _same_after(live_cfg, flat_result, keys=("decider", "stt")) -> None:
    flat_cfg = flat_result["cfg"]
    for key in keys:
        assert flat_cfg[key] == getattr(live_cfg, key), (key, flat_cfg[key], getattr(live_cfg, key))


def pytest_configure(config):  # noqa: ANN001
    live = {
        "is_local": _live.is_local,
        "stt_is_local": _live.stt_is_local,
        "keep_local": _live.keep_local,
        "keep_unnamed_local": _live.keep_unnamed_local,
        "configured": _live.configured,
        "check": _live.check,
    }

    def wrap_is_local(kind, spec, cfg):
        got = live["is_local"](kind, spec, cfg)
        assert _oracle.is_local_flat(kind, spec, _state(cfg)) is got, (kind, spec, got)
        return got

    def wrap_stt_is_local(spec, cfg):
        got = live["stt_is_local"](spec, cfg)
        assert _oracle.stt_is_local_flat(spec, _state(cfg)) is got, (spec, got)
        return got

    def wrap_keep_local(cfg):
        before = dataclasses.replace(cfg)
        got = live["keep_local"](cfg)
        flat = _oracle.keep_local_flat(_state(before))
        assert flat["notes"] == got, (got, flat["notes"])
        _same_after(cfg, flat)
        return got

    def wrap_keep_unnamed_local(cfg, why, voice_hint="--stt parakeet:v3"):
        before = dataclasses.replace(cfg)
        got = live["keep_unnamed_local"](cfg, why, voice_hint)
        flat = _oracle.keep_unnamed_local_flat(_state(before), why, voice_hint)
        assert flat["notes"] == got, (got, flat["notes"])
        _same_after(cfg, flat)
        return got

    def wrap_configured(kind, cfg):
        got = live["configured"](kind, cfg)
        assert _oracle.configured_flat(kind, _state(cfg)) == list(got), (kind, got)
        return got

    def wrap_check(kind, spec, cfg):
        try:
            got = live["check"](kind, spec, cfg)
        except ValueError as exc:
            try:
                _oracle.check_flat(kind, spec, _state(cfg))
            except ValueError as flat:
                assert str(flat) == str(exc), (exc, flat)
                raise
            raise AssertionError(f"oracle accepted {spec!r} the live module refuses: {exc}") from exc
        assert _oracle.check_flat(kind, spec, _state(cfg)) == got, (kind, spec, got)
        return got

    _live.is_local = wrap_is_local
    _live.stt_is_local = wrap_stt_is_local
    _live.keep_local = wrap_keep_local
    _live.keep_unnamed_local = wrap_keep_unnamed_local
    _live.configured = wrap_configured
    _live.check = wrap_check
