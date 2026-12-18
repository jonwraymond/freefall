//! The instant grammar's regex sources, browser names, shortcut names and
//! constants, as the Python module compiles them (`re.I` and `re.S` are
//! applied by the port). Generated from `freefall.instant` by
//! `rust/oracles/tools/instant_gen_patterns.py`; do not edit by hand.

/// `TASKY`.
#[rustfmt::skip]
pub const TASKY: &str = r#"\b(and|then|in|into|on|onto|to|with|for|from|at|about|after|before|until|so|that|which|if)\b|[,;:!?]"#;

/// `ARTICLE`.
#[rustfmt::skip]
pub const ARTICLE: &str = r#"^(a|an|the|my|some|this|that|new)\b"#;

/// `OPEN_NAME`.
#[rustfmt::skip]
pub const OPEN_NAME: &str = r#"^[\w .'&+~/-]+$"#;

/// `POLITE`.
#[rustfmt::skip]
pub const POLITE: &str = r#"^(?:please\s+|hey\s+freefall[,\s]+|freefall[,\s]+|can you\s+|could you\s+)+"#;

/// `PLEASE_SUFFIX`.
#[rustfmt::skip]
pub const PLEASE_SUFFIX: &str = r#"\splease[.!]*$"#;

/// `SCROLL`.
#[rustfmt::skip]
pub const SCROLL: &str = r#"^scroll\s+(up|down)(?:\s+(?:by\s+)?(\d{1,3})(?:\s+(?:times|notches|steps|lines))?|\s+(a\s+(?:little\s+)?bit|a\s+little|a\s+lot|more))?$"#;

/// `PAGE_SCROLL`.
#[rustfmt::skip]
pub const PAGE_SCROLL: &str = r#"^(?:scroll|go|move)\s+(up|down)\s+(?:by\s+)?(?:(half)\s+(?:a\s+|of\s+a\s+)?|(a|one|two|three|four|five|\d{1,2})\s+(?:full\s+|whole\s+|entire\s+)?)(?:page|screen)s?$"#;

/// `PAGE_KEY`.
#[rustfmt::skip]
pub const PAGE_KEY: &str = r#"^page\s+(up|down)$"#;

/// `ANOTHER_PAGE`.
#[rustfmt::skip]
pub const ANOTHER_PAGE: &str = r#"^(?:another|one\s+more|next)\s+(?:full\s+)?(?:page|screen)$|^another(?:\s+one)?$"#;

/// `TAB`.
#[rustfmt::skip]
pub const TAB: &str = r#"^(?:(?:go|switch)\s+to\s+)?(?:the\s+)?(next|previous|prev)\s+tab$"#;

/// `ZOOM`.
#[rustfmt::skip]
pub const ZOOM: &str = r#"^zoom\s+(in|out)$"#;

/// `CLICK`.
#[rustfmt::skip]
pub const CLICK: &str = r#"^(?:(double|right)[\s-]+)?click(?:\s+(?:here|there|it|that))?$"#;

/// `SHORTCUT`.
#[rustfmt::skip]
pub const SHORTCUT: &str = r#"^(?:(find|find\s+(?:on|in)\s+(?:this\s+|the\s+)?page|(?:open|show)\s+(?:the\s+)?find(?:\s+bar)?|search\s+(?:on\s+)?(?:this|the)\s+page|abr[ea]\s+(?:la\s+)?barra\s+de\s+b[uú]squeda|buscar\s+en\s+(?:la|esta)\s+p[aá]gina)|((?:go\s+)?back|go\s+back\s+a\s+page|(?:ir\s+)?atr[aá]s|vuelve\s+atr[aá]s|volver(?:\s+atr[aá]s)?|regresar)|(go\s+forward|(?:ir\s+)?adelante|avanzar)|((?:reload|refresh)(?:\s+(?:the|this)\s+page)?|(?:recarga|recargar|actualiza|actualizar)(?:\s+(?:la|esta)\s+p[aá]gina)?)|((?:open\s+)?(?:a\s+)?new\s+tab|(?:abr[ea]\s+)?(?:una\s+)?nueva\s+pesta[nñ]a)|(undo(?:\s+(?:that|it|this))?|deshac(?:er|e)(?:\s+eso)?))$"#;

/// `REPEAT`.
#[rustfmt::skip]
pub const REPEAT: &str = r#"^(?:(again|once\s+more|one\s+more\s+time|keep\s+going|keep\s+scrolling|scroll\s+more|more)|((?:a\s+)?(?:little|tiny|bit|wee)(?:\s+bit)?\s+more))$"#;

/// `BROWSER_FAMILY`.
#[rustfmt::skip]
pub const BROWSER_FAMILY: &str = r#"^(?:google\s+chrome|chromium|microsoft\s+edge|mozilla\s+firefox|firefox|safari|brave(?:\s+browser)?|opera)(?:\s.*)?$"#;

/// The shortcut phrases' names, in the order `_SHORTCUT` alternates them.
pub const SHORTCUT_NAMES: [&str; 6] = ["find", "back", "forward", "reload", "new_tab", "undo"];

/// Browser app names as the clients report them, lowercased, without `.exe`.
#[rustfmt::skip]
pub const BROWSER_NAMES: [&str; 24] = ["arc", "chrome", "comet", "dia", "duckduckgo", "edge", "epiphany", "floorp", "gnome web", "konqueror", "librewolf", "msedge", "mullvad browser", "naver whale", "orion", "sigmaos", "thorium", "tor browser", "vivaldi", "waterfox", "whale", "yandex", "zen", "zen browser"];

/// `REPEAT_WINDOW_S`.
pub const REPEAT_WINDOW_S: f64 = 15.0;
/// `NOTCH_PX`.
pub const NOTCH_PX: i64 = 120;
/// `DEFAULT_NOTCHES`.
pub const DEFAULT_NOTCHES: i64 = 3;
/// `MAX_NOTCHES`.
pub const MAX_NOTCHES: i64 = 30;
/// `MAX_OPEN_CHARS`.
pub const MAX_OPEN_CHARS: i64 = 60;
/// `PAGE_FRACTION`.
pub const PAGE_FRACTION: f64 = 0.85;
/// `MAX_PAGES`.
pub const MAX_PAGES: i64 = 10;
/// `MAX_TYPE_CHARS`.
pub const MAX_TYPE_CHARS: i64 = 2000;
/// `MAX_LINK_CHARS`.
pub const MAX_LINK_CHARS: i64 = 200;

/// `_NUM`: number words a page count may use.
#[rustfmt::skip]
pub const NUM: [(&str, i64); 7] = [("a", 1), ("one", 1), ("1", 1), ("two", 2), ("three", 3), ("four", 4), ("five", 5)];
