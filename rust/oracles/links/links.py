"""Oracle for `freefall.open_links` and `freefall.tlds`: the pure URL rules for `open`.

`rust-anything` ports one directory as one unit, and `src/freefall/` holds the
async CLI and server next to these rules. This module re-exposes exactly the
pure functions of the two modules (and the TLD table behind a function), so
the Rust port is recorded and diffed against the real code. No logic lives
here: every function calls `freefall`.
"""

from freefall import open_links as _links
from freefall.tlds import TLDS

__all__ = ["instant_link", "is_tld", "link_error"]


def instant_link(name: str) -> str | None:
    """`freefall.open_links.instant_link`."""
    return _links.instant_link(name)


def link_error(name: str) -> str | None:
    """`freefall.open_links.link_error`."""
    return _links.link_error(name)


def is_tld(label: str) -> bool:
    """True when `label` (lowercased, as `open_links` reads it) is in the IANA root-zone table."""
    return label.lower() in TLDS
