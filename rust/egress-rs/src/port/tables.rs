//! The constants `rust/oracles/egress/` reads, as the live modules have
//! them: `Config()`'s defaults and base-URL table, the offline and self-hosted
//! vendor sets, the local speech vendor and models. Generated from
//! `freefall.config`, `freefall.safety.egress` and `freefall.audio` by
//! `rust/oracles/tools/egress_gen_tables.py`; do not edit by hand.

/// `Config().provider`.
pub const DEFAULT_PROVIDER: &str = "openrouter:anthropic/claude-haiku-5.5";

/// `Config().decider`.
pub const DEFAULT_DECIDER: &str = "openai:gpt-6-luna";

/// `Config().stt`.
pub const DEFAULT_STT: &str = "openai:gpt-4o-mini-transcribe";

/// `Config().live_provider`.
pub const DEFAULT_LIVE_PROVIDER: &str = "gemini-live:gemini-live-1";

/// `Config().base_urls`: every vendor's default server, in the table's own order (`Config.base_url_unchecked` removes trailing slashes; the state echoes the table as it is).
#[rustfmt::skip]
pub const DEFAULT_BASE_URLS: [(&str, &str); 11] = [
    ("openai", "https://api.openai.com/v1"),
    ("anthropic", "https://api.anthropic.com/v1"),
    ("gemini", "https://generativelanguage.googleapis.com/v1beta"),
    ("openrouter", "https://openrouter.ai/api/v1"),
    ("deepseek", "https://api.deepseek.com"),
    ("vercel", "https://ai-gateway.vercel.sh/v1"),
    ("ollama", "http://localhost:11434/v1"),
    ("lmstudio", "http://localhost:1234/v1"),
    ("vllm", "http://localhost:8000/v1"),
    ("openai-compatible", "http://localhost:8000/v1"),
    ("whisper-local", "http://127.0.0.1:8178/v1"),
];

/// `egress.OFFLINE_DECIDERS`.
#[rustfmt::skip]
pub const OFFLINE_DECIDERS: [&str; 4] = ["fake", "heuristic", "local", "none"];

/// `egress.OFFLINE_PROVIDERS`.
#[rustfmt::skip]
pub const OFFLINE_PROVIDERS: [&str; 1] = ["fake"];

/// `egress.SELF_HOSTED`.
#[rustfmt::skip]
pub const SELF_HOSTED: [&str; 5] = ["lmstudio", "nemotron", "ollama", "openai-compatible", "vllm"];

/// `egress.OFFLINE_STT`.
#[rustfmt::skip]
pub const OFFLINE_STT: [&str; 2] = ["fake", "off"];

/// `audio.stt.LOCAL_VENDOR`: whisper-local only ever talks to a loopback server.
pub const LOCAL_VENDOR: &str = "whisper-local";

/// `audio.local_speech.MODELS`: the speech models that run on this computer (`local_speech.is_local` is `spec in MODELS`).
#[rustfmt::skip]
pub const LOCAL_SPEECH_MODELS: [&str; 4] = ["canary:180m-flash", "parakeet:v3", "whisper:small", "whisper:turbo"];
