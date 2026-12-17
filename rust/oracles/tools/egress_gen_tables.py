"""Write `rust/egress-rs/src/port/tables.rs`: the constants the egress port
reads, taken from the live modules (never retyped): `Config()`'s defaults for
the fields egress reads and its default base-URL table, the offline and
self-hosted vendor sets, the local speech vendor and model list.

    PYTHONPATH=rust/oracles .venv/bin/python rust/oracles/tools/egress_gen_tables.py
"""

from __future__ import annotations

import pathlib
import sys

ROOT = pathlib.Path(__file__).resolve().parents[3]
sys.path.insert(0, str(ROOT))
OUT = ROOT / "rust" / "egress-rs" / "src" / "port" / "tables.rs"

from freefall import config  # noqa: E402
from freefall.audio import local_speech  # noqa: E402
from freefall.audio.stt import LOCAL_VENDOR  # noqa: E402
from freefall.safety import egress  # noqa: E402


def q(s: str) -> str:
    return '"' + s.replace("\\", "\\\\").replace('"', '\\"') + '"'


def main() -> None:
    d = config.Config()
    out = [
        "//! The constants `rust/oracles/egress/` reads, as the live modules have\n",
        "//! them: `Config()`'s defaults and base-URL table, the offline and self-hosted\n",
        "//! vendor sets, the local speech vendor and models. Generated from\n",
        "//! `freefall.config`, `freefall.safety.egress` and `freefall.audio` by\n",
        "//! `rust/oracles/tools/egress_gen_tables.py`; do not edit by hand.\n\n",
    ]
    for name, attr in (("DEFAULT_PROVIDER", "provider"), ("DEFAULT_DECIDER", "decider"), ("DEFAULT_STT", "stt"), ("DEFAULT_LIVE_PROVIDER", "live_provider")):
        out.append(f"/// `Config().{attr}`.\npub const {name}: &str = {q(getattr(d, attr))};\n\n")
    base = list(d.base_urls.items())  # the table's own order: the state echoes it as it is
    out.append("/// `Config().base_urls`: every vendor's default server, in the table's own order (`Config.base_url_unchecked` removes trailing slashes; the state echoes the table as it is).\n")
    out.append("#[rustfmt::skip]\n")
    out.append(f"pub const DEFAULT_BASE_URLS: [(&str, &str); {len(base)}] = [\n")
    out.extend(f"    ({q(k)}, {q(v)}),\n" for k, v in base)
    out.append("];\n\n")
    for name, value in (
        ("OFFLINE_DECIDERS", egress.OFFLINE_DECIDERS),
        ("OFFLINE_PROVIDERS", egress.OFFLINE_PROVIDERS),
        ("SELF_HOSTED", egress.SELF_HOSTED),
        ("OFFLINE_STT", egress.OFFLINE_STT),
    ):
        items = sorted(value)
        out.append(f"/// `egress.{name}`.\n#[rustfmt::skip]\npub const {name}: [&str; {len(items)}] = [{', '.join(q(i) for i in items)}];\n\n")
    out.append(f"/// `audio.stt.LOCAL_VENDOR`: whisper-local only ever talks to a loopback server.\npub const LOCAL_VENDOR: &str = {q(LOCAL_VENDOR)};\n\n")
    models = sorted(local_speech.MODELS)
    out.append("/// `audio.local_speech.MODELS`: the speech models that run on this computer (`local_speech.is_local` is `spec in MODELS`).\n")
    out.append("#[rustfmt::skip]\n")
    out.append(f"pub const LOCAL_SPEECH_MODELS: [&str; {len(models)}] = [{', '.join(q(m) for m in models)}];\n")
    OUT.parent.mkdir(parents=True, exist_ok=True)
    OUT.write_text("".join(out))
    print(f"wrote {OUT}: {len(base)} default base URLs, {len(models)} local speech models")


if __name__ == "__main__":
    main()
