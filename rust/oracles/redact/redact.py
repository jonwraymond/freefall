"""Oracle for `freefall.redact`: scrubbing credentials from text before it is
shown or logged.

`redact()` reads the secret values it knows from the process environment
(`configured_secrets`) and the system's proxies (`proxy_passwords`). A port
cannot be recorded against one process's environment, so here the two readers
are replaced for the duration of a call and the values are passed in
explicitly. Everything else, the patterns, the scrubbing order, the URL
cutting and the heuristics, is the module's own code, called unmodified.

Note on order: `redact()` sorts its values longest first and, between values of
one length, in the order a Python set happens to iterate (which changes with
the hash seed). Only two same-length secrets overlapping at one place in a text
can expose that; a port may pick any of those orders.
"""

from __future__ import annotations

from types import SimpleNamespace

# The module itself, verbatim (test_rust_oracles.py asserts it against
# src/freefall/redact.py), so every pattern and helper here is the real code.
from . import redact_source as _r

# `scrub_long_tokens` is exported straight from the module next to this file.
from .redact_source import scrub_long_tokens  # noqa: F401

__all__ = [
    "error_text_flat",
    "looks_base64",
    "looks_random",
    "redact_provider_text_with",
    "redact_with",
    "scrub_url_token",
    "url_end",
    "url_origin",
]


class _Secrets:
    """`redact()` sees exactly `values`, whatever the environment holds."""

    def __init__(self, values: list[str]) -> None:
        self.values = values
        self.saved: tuple = ()

    def __enter__(self) -> None:
        self.saved = (_r.configured_secrets, _r.proxy_passwords)
        # As the real reader does: a value shorter than _MIN_SECRET_LEN is not a secret.
        _r.configured_secrets = lambda: [v for v in self.values if len(v) >= _r._MIN_SECRET_LEN]
        _r.proxy_passwords = lambda: []

    def __exit__(self, *exc: object) -> None:
        _r.configured_secrets, _r.proxy_passwords = self.saved


def redact_with(text: str, values: list[str]) -> str:
    """`redact.redact(text)` with `values` as the configured secret values."""
    with _Secrets(values):
        return _r.redact(text)


def redact_provider_text_with(text: str, values: list[str]) -> str:
    """`redact.redact_provider_text(text)` with `values` as the configured secret values."""
    with _Secrets(values):
        return _r.redact_provider_text(text)


def error_text_flat(name: str, detail: str, host: str | None, limit: int = 300) -> str:
    """`redact.error_text(exc, limit)` for an exception of class `name` whose
    message is `detail`, raised by a request to `host` (None: no request), with
    no configured secret values."""
    exc = type(name, (Exception,), {})(detail)
    if host is not None:
        exc.request = SimpleNamespace(url=SimpleNamespace(host=host))
    with _Secrets([]):
        return _r.error_text(exc, limit)



def scrub_url_token(token: str) -> str:
    """`redact._scrub_url_credentials` on one `\\S+` token: the run of non-space
    characters the token starts with. A token that starts with whitespace (or is
    empty) is not such a run and is refused."""
    match = _r._TOKEN.match(token)
    if match is None:
        raise ValueError("token must start with a non-space character")
    return _r._scrub_url_credentials(match)


def url_end(url: str) -> int:
    """`redact._url_end(url)`: where a URL as `_URL` matched it really ends (code points)."""
    return _r._url_end(url)


def url_origin(text: str) -> str:
    """`redact._URL.sub(redact._url_origin, text)`: every URL cut to scheme://host[:port]."""
    return _r._URL.sub(_r._url_origin, text)


def looks_random(piece: str) -> bool:
    """`redact._looks_random(piece)`."""
    return _r._looks_random(piece)


def looks_base64(run: str) -> bool:
    """`redact._looks_base64(run)`."""
    return _r._looks_base64(run)
