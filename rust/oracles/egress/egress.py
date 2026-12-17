"""The data-only surface of `freefall.safety.egress`: which providers and deciders
a caller may pick.

`egress_source.py` next to this file is the live module, verbatim but for three
relative imports made absolute (test_rust_oracles.py asserts it). It reads a
`config.Config`; `Cfg` below stands in for it with exactly the fields egress
reads, and `Config.base_url`'s two environment reads passed in as data: the
`FREEFALL_<VENDOR>_BASE_URL` variables, folded into the state's `base_urls`
(`_effective_base_urls`), and `FREEFALL_ALLOW_CLEARTEXT_BASE_URL` as `cleartext_ok`. The three
`config.py` helpers egress stands on (`split_spec`, `_is_loopback`,
`check_base_url`) are wrapped as `split_spec`, `is_loopback` and
`check_base_url_flat` — `config.py` itself is file and environment I/O.
"""

from __future__ import annotations

import os
from unittest import mock

from freefall import config as _config

from . import egress_source as _src

# The Config fields egress reads, and Config()'s own default for each.
FIELDS = (
    "provider",
    "decider",
    "stt",
    "live_provider",
    "allowed_providers",
    "allowed_deciders",
    "named",
    "base_urls",
)


class Cfg:
    """Stands in for `config.Config` with the fields egress reads.

    `base_url` is `Config.base_url` with the cleartext environment read passed
    in; test_rust_oracles.py asserts it agrees with the live method.
    """

    def __init__(
        self,
        provider: str,
        decider: str,
        stt: str,
        live_provider: str,
        allowed_providers: list[str],
        allowed_deciders: list[str],
        named: list[str],
        base_urls: dict[str, str],
        cleartext_ok: bool = False,
    ) -> None:
        self.provider = provider
        self.decider = decider
        self.stt = stt
        self.live_provider = live_provider
        self.allowed_providers = list(allowed_providers)
        self.allowed_deciders = list(allowed_deciders)
        self.named = frozenset(named)
        self.base_urls = dict(base_urls)
        self.cleartext_ok = cleartext_ok

    def base_url_unchecked(self, vendor: str) -> str:
        # `base_urls` is the effective table: a FREEFALL_<VENDOR>_BASE_URL
        # variable was folded in when the state was taken (_effective_base_urls).
        return (self.base_urls.get(vendor) or "").rstrip("/")

    def base_url(self, vendor: str) -> str:
        url = self.base_url_unchecked(vendor)
        if url:
            check_base_url_flat(vendor, url, self.cleartext_ok)
        return url


def _cfg(state: dict) -> Cfg:
    """A `Cfg` from a JSON object; a missing field takes `Config()`'s default."""
    defaults = _config.Config()

    def as_state(value, name: str):
        if name == "named":
            return sorted(value)
        if name in ("allowed_providers", "allowed_deciders"):
            return list(value)
        if name == "base_urls":
            return dict(value)
        return value

    return Cfg(
        **{k: as_state(getattr(defaults, k), k) for k in FIELDS}
        | {k: v for k, v in state.items() if k in FIELDS},
        cleartext_ok=bool(state.get("cleartext_ok", False)),
    )


def _state(cfg: Cfg) -> dict:
    """A `Cfg` as the JSON state the flat functions take."""
    out = {}
    for key in FIELDS:
        value = getattr(cfg, key)
        if key == "named":
            value = sorted(value)
        elif key in ("allowed_providers", "allowed_deciders"):
            value = list(value)
        elif key == "base_urls":
            value = dict(value)
        out[key] = value
    out["cleartext_ok"] = cfg.cleartext_ok
    return out


def is_local_flat(kind: str, spec: str, cfg: dict) -> bool:
    """`egress.is_local(kind, spec, cfg)` with the Config as its fields."""
    return _src.is_local(kind, spec, _cfg(cfg))


def stt_is_local_flat(spec: str, cfg: dict) -> bool:
    """`egress.stt_is_local(spec, cfg)` with the Config as its fields."""
    return _src.stt_is_local(spec, _cfg(cfg))


def keep_local_flat(cfg: dict) -> dict:
    """`egress.keep_local(cfg)`: the notes, and the Config as it is afterwards."""
    c = _cfg(cfg)
    notes = _src.keep_local(c)
    return {"cfg": _state(c), "notes": notes}


def keep_unnamed_local_flat(cfg: dict, why: str, voice_hint: str = "--stt parakeet:v3") -> dict:
    """`egress.keep_unnamed_local(cfg, why, voice_hint)`."""
    c = _cfg(cfg)
    notes = _src.keep_unnamed_local(c, why, voice_hint)
    return {"cfg": _state(c), "notes": notes}


def configured_flat(kind: str, cfg: dict) -> list[str]:
    """`egress.configured(kind, cfg)`."""
    return list(_src.configured(kind, _cfg(cfg)))


def check_flat(kind: str, spec: object, cfg: dict) -> str:
    """`egress.check(kind, spec, cfg)`."""
    return _src.check(kind, spec, _cfg(cfg))


def same_spec(spec: str, allowed: str) -> bool:
    """`egress._same`: does `spec` match the `allowed` entry (a vendor alone allows any model)."""
    return _src._same(spec, allowed)


def split_spec(spec: str) -> list[str]:
    """`config.split_spec`: `"openrouter:google/gemini-2.5-flash"` -> `["openrouter", "google/gemini-2.5-flash"]`."""
    return list(_config.split_spec(spec))


def is_loopback(host: str | None) -> bool:
    """`config._is_loopback`."""
    return _config._is_loopback(host)


def check_base_url_flat(vendor: str, url: str, cleartext_ok: bool) -> None:
    """`config.check_base_url` with `FREEFALL_ALLOW_CLEARTEXT_BASE_URL=1` passed in as `cleartext_ok`."""
    env = {"FREEFALL_ALLOW_CLEARTEXT_BASE_URL": "1" if cleartext_ok else ""}
    with mock.patch.dict(os.environ, env):
        _config.check_base_url(vendor, url)


def _effective_base_urls(cfg, environ) -> dict[str, str]:
    """`Config.base_url_unchecked` per vendor: the FREEFALL_<VENDOR>_BASE_URL
    variable wins over the config table (the one environment read in
    `Config.base_url`), trailing slashes removed."""
    vendors = set(cfg.base_urls)
    for name in environ:
        if name.startswith("FREEFALL_") and name.endswith("_BASE_URL"):
            vendors.add(name[len("FREEFALL_") : -len("_BASE_URL")].lower().replace("_", "-"))
    return {v: ((environ.get(f"FREEFALL_{v.upper().replace('-', '_')}_BASE_URL") or cfg.base_urls.get(v) or "").rstrip("/")) for v in sorted(vendors)}
