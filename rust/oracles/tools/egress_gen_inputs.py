"""Write `rust/oracles/egress/inputs.jsonl`: the calls `rust-anything record`
replays through the egress oracle, beyond what the upstream tests produce.

    PYTHONPATH=rust/oracles .venv/bin/python rust/oracles/tools/egress_gen_inputs.py
"""

from __future__ import annotations

import json
import pathlib
import sys

ROOT = pathlib.Path(__file__).resolve().parents[3]
sys.path.insert(0, str(ROOT / "rust/oracles"))
OUT = ROOT / "rust/oracles/egress/inputs.jsonl"

from egress import egress as oracle  # noqa: E402

BASE = oracle._state(oracle._cfg({}))  # Config()'s own defaults, as the flat state


def cfg(**changes) -> dict:
    state = {k: (list(v) if isinstance(v, list) else dict(v) if isinstance(v, dict) else v) for k, v in BASE.items()}
    state["base_urls"] = dict(BASE["base_urls"])
    for key, value in changes.items():
        if key == "base_urls":
            state["base_urls"] = {**state["base_urls"], **value}
        else:
            state[key] = value
    return state


def rows() -> list[dict]:
    out: list[dict] = []
    add = lambda fn, *args: out.append({"fn": fn, "args": list(args)})  # noqa: E731
    specs = [
        "openrouter:google/gemini-2.5-flash", " OpenAI : gpt-5 ", "x", "", ":", "a:b:c", "İstanbul:m", "OPENAI:gpt",
        " ollama ", "openai-compatible:http://127.0.0.1:8000/v1", "structured:openai:gpt-5", "whisper-local",
        "parakeet:v3", "openai::", "::", "  :  ", "openai: gpt-5 : x", "localhost", "a" * 300, "\tx\t:\ty\t",
    ]
    for s in specs:
        add("split_spec", s)
    hosts = [
        None, "", "localhost", "LOCALHOST", "LocalHost.", "[::1]", "::1", "127.0.0.1", "127.1.2.3", "127.255.255.254",
        "0.0.0.0", "::ffff:127.0.0.1", "::ffff:10.0.0.1", "localhost.", "localhost..", "gpu-box.lan", "10.0.0.5",
        "[127.0.0.1]", "[localhost]", "127.0.0.1.", " ::1 ", "0:0:0:0:0:0:0:1", "fe80::1", "2130706433", "127.0.0.1 ",
        " 127.0.0.1", "[::ffff:127.0.0.1]", "::1.", "1.2.3.4.5", "192.168.1.1", "172.16.0.1", "169.254.169.254",
        "0177.0.0.1", "0x7f.1.1.1", "127.0.0.1:80", "[::]", "::", "ip6-localhost", "LOCALHOST.", "[]", "[",
        "localhost:80", "❤", "١٢٧.٠.٠.١",
    ]
    for h in hosts:
        add("is_loopback", h)
    urls = [
        "http://127.0.0.1:11434/v1", "https://api.openai.com/v1", "http://gpu-box.lan:11434/v1", "https://gpu-box.lan/v1",
        "http://u:p@127.0.0.1/v1", "http://user@host/v1", "ftp://127.0.0.1/v1", "http://", "https://", "",
        "http://127.0.0.1:abc/", "http://127.0.0.1:99999/", "http://127.0.0.1:-1/", "http://[::1]:11434/v1",
        "http://[::1]", "http://localhost:11434", "http://LOCALHOST:11434", "http://localhost.:11434", "//x/v1",
        "http://127.0.0.1/v1?x=1#f", "http://127.0.0.1/@x", "http://@127.0.0.1/v1", "http://127.0.0.1:11434/v1/",
        " http://127.0.0.1/v1", "http://127.0.0.1 /v1", "http://[::ffff:127.0.0.1]/v1", "http://[::1", "ws://127.0.0.1",
        "http://0.0.0.0:8000/v1", "https://[::1]:443/v1", "http://xn--localhost/v1", "http://127.0.0.1:11434/v1",
        "http://127.0.0.1:0/v1", "http://127.0.0.1:65535/v1", "http://127.0.0.1:65536/v1", "HTTP://127.0.0.1/v1",
        "http://例え.テスト/v1", "http://127.0.0.1:11434/v1?token=x", "https://user:pw@[::1]/v1", "http://[::1]@host/v1",
    ]
    vendors = ["ollama", "openai-compatible", "x"]
    for u in urls:
        for cleartext in (False, True):
            add("check_base_url_flat", "ollama", u, cleartext)
    for v in vendors:
        add("check_base_url_flat", v, "http://127.0.0.1:11434/v1", False)
        add("check_base_url_flat", v, "http://example.com/v1", False)
    pairs = [
        ("openai:gpt-5", "openai:gpt-5"), ("openai:gpt-5", "openai"), ("openai:gpt-5", " * "), ("openai:gpt-5", "*"),
        ("openai:gpt-5", "openai:gpt-4"), ("openai:gpt-5", "anthropic"), ("openai:gpt-5", ""), ("", ""), ("x", ""),
        ("OpenAI:gpt-5", "openai:gpt-5"), (" openai : gpt-5 ", "openai:gpt-5"), ("openai", "openai"), ("openai", "openai:gpt-5"),
        ("*", "*"), ("*", "openai"), ("openai:*", "*"), ("a:b:c", "a:b"), ("a:b:c", "a"), ("openai:gpt 5", "openai:gpt 5"),
        ("İstanbul:m", "istanbul:m"), ("x", "* "), ("openai:gpt-5", "openai: "), ("openai:", "openai"), (":", ""),
    ]
    for spec, allowed in pairs:
        add("same_spec", spec, allowed)
    kinds = ["provider", "decider", "live provider", "other", "", "PROVIDER"]
    specs2 = [
        "local", "heuristic", "none", "fake", "structured:openai:gpt-5", "structured:", "structured:ollama:m",
        "structured:ollama", "openai-compatible:m", "ollama:llama3", "lmstudio:x", "vllm:x", "nemotron",
        "nemotron:n", "openai:gpt-5", "gemini:gemini-decision-2", "gemini-decision", "openrouter:a/b", " Local ", "LOCAL:x",
        "ollama", "openai-compatible", "vllm", "lmstudio", " fake ", "structured:fake", "structured:local",
        "structured:openai-compatible:x", "parakeet:v3", "whisper:small", "whisper-local", "openai:gpt-4o-mini-transcribe",
        "off", "openai-compatible:whisper-1", "parakeet:v2", "whisper:large",
    ]
    variants = [
        {},
        {"base_urls": {"ollama": "http://10.0.0.5:11434/v1"}},
        {"base_urls": {"ollama": "http://u:p@127.0.0.1:11434/v1"}},
        {"base_urls": {"ollama": "http://gpu-box.lan:11434/v1"}, "cleartext_ok": True},
        {"base_urls": {"ollama": "http://127.0.0.1:11434/v1/"}},
        {"base_urls": {"ollama": "not a url"}},
        {"base_urls": {"ollama": "http://127.0.0.1:abc/"}},
        {"base_urls": {"ollama": ""}},
        {"base_urls": {"nemotron": "http://10.0.0.5:8000/v1"}},
        {"base_urls": {"vllm": "https://127.0.0.1:8000/v1"}},
        {"base_urls": {"lmstudio": "http://[::1]:1234/v1"}},
        {"base_urls": {"openai-compatible": "http://localhost:8000/v1"}},
        {"base_urls": {"ollama": "ftp://127.0.0.1:11434"}},
        {"base_urls": {"ollama": "http://[::1]:11434/v1", "openai-compatible": "http://127.0.0.1:8000/v1"}},
    ]
    for kind in kinds:
        for spec in specs2:
            add("is_local_flat", kind, spec, cfg())
        for spec in ("ollama:m", "nemotron", "structured:ollama:m", "openai-compatible:x", "vllm:x"):
            for changes in variants[1:]:
                add("is_local_flat", kind, spec, cfg(**changes))
    for spec in specs2[-9:]:
        add("stt_is_local_flat", spec, cfg())
    for changes in variants:
        add("stt_is_local_flat", "openai-compatible:whisper-1", cfg(**changes))
    named_sets = [[], ["decider"], ["stt"], ["decider", "stt"], ["provider"], ["decider", "stt", "provider"]]
    planner_cfgs = [
        {"provider": "ollama:m"}, {"provider": "ollama:m", "base_urls": {"ollama": "http://10.0.0.5:11434/v1"}},
        {"provider": "openai:gpt-5"}, {"provider": "fake:demo"}, {"provider": "local"}, {"provider": "lmstudio:x"},
        {"provider": "openrouter:a/b"}, {"provider": "ollama:m", "decider": "local", "stt": "off"},
        {"provider": "ollama:m", "decider": "heuristic", "stt": "parakeet:v3"}, {"provider": "ollama:m", "decider": "none", "stt": "fake"},
        {"provider": "ollama:m", "decider": "structured:ollama:m", "stt": "openai-compatible:whisper-1"},
        {"provider": "ollama:m", "base_urls": {"openai-compatible": "http://10.0.0.5:8000/v1"}},
        {"provider": "vllm:x"}, {"provider": "nemotron"}, {"provider": "ollama", "decider": "", "stt": ""},
        {"provider": "ollama:m", "decider": "structured:", "stt": " "}, {"provider": "ollama:m", "decider": "openai-compatible", "stt": "whisper-local"},
    ]
    for changes in planner_cfgs:
        for named in named_sets:
            add("keep_local_flat", cfg(named=named, **changes))
    whys = ["your model ollama:m runs on this computer", "", "x", "Why, with a comma", "İstanbul"]
    hints = ["--stt parakeet:v3", "", "Settings > Voice", "x"]
    for changes in planner_cfgs[:8]:
        for named in named_sets:
            add("keep_unnamed_local_flat", cfg(named=named, **changes), whys[0], hints[0])
    for why in whys:
        for hint in hints:
            add("keep_unnamed_local_flat", cfg(**planner_cfgs[0]), why, hint)
    allowed_sets = [
        {"allowed_providers": [], "allowed_deciders": []},
        {"allowed_providers": ["openrouter"], "allowed_deciders": ["jev"]},
        {"allowed_providers": ["*"], "allowed_deciders": []},
        {"allowed_providers": ["openai:gpt-5", " openai : gpt-4 "], "allowed_deciders": ["structured:openai:gpt-5"]},
        {"allowed_providers": ["", "  ", 5, None, "anthropic"], "allowed_deciders": ["", 7, "local"]},
        {"allowed_providers": ["Ollama:m"], "allowed_deciders": ["Nemotron"]},
    ]
    # `configured_flat` returns the lists as they are (typed list[str] by the bridge);
    # entries that are not strings can only appear where the module filters them (`check_flat`).
    for kind in kinds[:3]:
        for changes in allowed_sets[:4] + allowed_sets[5:]:
            add("configured_flat", kind, cfg(**changes))
    check_specs = [
        "openai:gpt-5", " openai:gpt-5 ", "openrouter:google/gemini-2.5-flash", "openrouter:x", "anthropic:claude-x", "anthropic:claude-y",
        "ollama:llama3", "local", "fake", "heuristic", "none", "jev", "jev:typesafe/jev-1.14", "nemotron", "vllm:x",
        "lmstudio:x", "openai-compatible:m", "structured:openai:gpt-5", "structured:", "", "   ", "a" * 256, "a" * 257,
        "OpenAI:GPT-5", "*", "openai", "x" * 10, "openai:gpt 5", "İstanbul:m", "'quoted'", 'dq"uo', "back\\slash",
        "new\nline", "tab\there", "emoji😀", "openai:gpt-5\n", "\n", "undefined", "null", 5, None, True, 2.5, ["openai:gpt-5"], {"a": 1},
        " openai:gpt-5 \n", "openai:gpt-5 ", "openai :gpt-5", "openai: gpt-5", "  *  ", "*", " * ", "ollama", "structured:ollama",
    ]
    for kind in kinds[:3]:
        for changes in allowed_sets:
            for spec in check_specs:
                add("check_flat", kind, spec, cfg(**changes))
        for changes in variants[1:]:
            for spec in ("ollama:m", "nemotron", "openai-compatible:x", "vllm:x"):
                add("check_flat", kind, spec, cfg(**changes))
    return out


def main() -> None:
    data = rows()
    OUT.write_text("".join(json.dumps(r, ensure_ascii=False) + "\n" for r in data))
    counts: dict[str, int] = {}
    for r in data:
        counts[r["fn"]] = counts.get(r["fn"], 0) + 1
    print(f"wrote {OUT}: {len(data)} inputs {counts}")


if __name__ == "__main__":
    main()
