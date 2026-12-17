"""Write `rust/oracles/instant/inputs.jsonl`: phrases for `match_flat`, intents
for `plan_lines`, frames for `pointer_in_frame_flat`.

    .venv/bin/python rust/oracles/tools/instant_gen_inputs.py
"""

from __future__ import annotations

import json
import pathlib

OUT = pathlib.Path(__file__).resolve().parents[1] / "instant" / "inputs.jsonl"

SHORTCUTS = [
    "find", "find on this page", "find in the page", "open the find bar", "show find", "search on this page", "search this page",
    "abre la barra de búsqueda", "busca en la página", "back", "go back", "go back a page", "atrás", "vuelve atrás", "volver",
    "volver atrás", "regresar", "forward", "go forward", "adelante", "avanzar", "reload", "refresh", "reload the page",
    "refresh this page", "recarga", "recargar la página", "actualiza", "new tab", "open a new tab", "abre una nueva pestaña",
    "undo", "undo that", "undo it", "deshacer", "deshace eso", "FIND", "Go Back", "UNDO THAT", "  please find  ", "hey freefall, reload",
    "freefall undo", "can you go back", "could you find on this page", "find on the page please", "reload!", "back.",
    "find Jev on this page", "go back to the inbox", "forward to Anna", "finder", "background", "back up",
]
SCROLLS = [
    "scroll down", "scroll up", "scroll down 1", "scroll up 30", "scroll down 31", "scroll down 0", "scroll down by 5",
    "scroll down 5 times", "scroll up 2 notches", "scroll down 3 steps", "scroll down 4 lines", "scroll down a bit", "scroll down a little",
    "scroll down a little bit", "scroll up a lot", "scroll down more", "scroll down 999", "scroll down 1000", "scroll down -1",
    "scroll down ٣", "scroll up ١٢", "SCROLL DOWN", "Scroll Up 2", "scroll  down", "scroll down  a  lot", "scroll\tup", "scroll down.",
    "scroll down!", "scroll", "scroll sideways", "scroll down a tiny bit", "scroll down a wee bit", "scroll down a bit more",
    "scroll down 1 2", "scroll down 07",
]
PAGES = [
    "scroll down a page", "scroll down one page", "scroll up 2 pages", "go down 3 screens", "move up half a page", "scroll down half a page",
    "scroll down half of a page", "scroll down a half page", "scroll down two whole pages", "scroll down 10 pages", "scroll down 11 pages",
    "scroll down 0 pages", "scroll down four full pages", "page up", "page down", "PAGE DOWN", "another page", "one more page", "next screen",
    "another full page", "another one", "another", "next page", "go down a page", "scroll down one full screen", "scroll up five pages",
    "scroll down ٢ pages", "scroll down 1 screen", "scroll down page",
]
TABS = ["next tab", "previous tab", "prev tab", "go to the next tab", "switch to previous tab", "NEXT TAB", "the next tab", "go to next tab", "next  tab", "nexttab", "last tab"]
ZOOM = ["zoom in", "zoom out", "ZOOM IN", "zoom  in", "zoom", "zoom in a bit"]
CLICKS = ["click", "click here", "click there", "click it", "click that", "double click", "double-click", "right click", "right-click here", "CLICK", "double  click", "click now", "clicks", "click the button"]
PRESS = ["press cmd+t", "press cmd+shift+t", "press the cmd key", "press control key", "press enter", "press the enter", "press escape", "press ctrl+c", "press cmd + shift + 4", "press super", "press windows+l", "press alt+tab", "press cmd+shift+4+t+r+e", "press cmd+shift+4+t+r+e+w", "press unknown", "press cmd+unknown", "press +", "press the", "press", "press space", "press return", "press delete", "press tab", "press f5", "press F5", "press cmd+z", "press ctrl+z", "press control+shift+tab", "press  cmd+t", "press cmd+t please", "press cmd + t", "press 'cmd+t'", "press cmd+t.", "press cmd+;", "press cmd + +", "press esc", "press page down", "press home", "press end", "press arrowdown", "press down", "press up", "press left", "press right"]
TYPES = [
    "type hello", "type 'hello world'", 'type "hello"', "type “hello”", "type 'it's'", "type “", "type ''", "type '", "type a", "type a reply to Anna",
    "type 'a reply to Anna'", "type the answer", "type my name", "type hello and press enter", "type 'hello and press enter'", "type x" * 1001,
    "type " + "x" * 2000, "type " + "x" * 2001, "type 'x'", "type hello\nworld", "type 'hello\nworld'", "type \u0000bad", "type '\u0000ok'",
    "type hello world", "type 'quoted'", "type 'with 'nested' quotes", "type 123", "type '123'", "type 'search undo'", "type search undo", "type new file",
    "type 'new file'", "type the quick brown fox", "type it", "type that", "type", "type please", "type 'hello'", "type “yes”", "type ’no’", "type 'tab'",
]
OPENS = [
    "open Safari", "open safari.app", "open the Notes", "open my mail", "open Mail application", "open Downloads folder", "open the Downloads folder app",
    "open Notes.", "open Safari.app.", "open 'Notes'", "open 'System Settings'", "open \"Mail\"", "open terminal", "open Terminal.", "open https://example.com",
    "open example.com", "open example.com.", "open example.org:8443.", "open http://a.b/c", "open 'http://a.b/c'", "open www.example.com", "open example.com/path.",
    "open localhost", "open 127.0.0.1", "open 127.0.0.1.", "open mailto:a@b.com", "open chrome", "open chrome.", "open amazon.com.", "open Amazon.com.",
    "open 'Amazon.com.'", "open x-y_z", "open a b c d e", "open a b c d e f", "open this", "open that", "open it", "open tab", "open window", "open new tab",
    "open a new tab", "open new  tab", "open up", "open the file in Downloads", "open file and folder", "open C:\\Users", "open /Applications/Safari.app",
    "open ~/Documents", "open a&b", "open a+b", "open a/b", "open a'b", "open 'a'b'", "open \"a\"", "open 'a\"b'", "open x" * 61, "open " + "x" * 61,
    "open " + "x" * 60, "open " + "x" * 59 + ".", "open Mail  ", "open   Mail", "open\u00a0Mail", "open the  Mail", "open the app Mail", "open Mail app.",
    "open Mail app..", "open Mail.app", "open the Mail.app", "open a.b.c.d.e.f", "open example", "open example.", "open 'example.'", "open é",
    "open é.", "open xn--p1ai", "open xn--p1ai.", "open 'Google Chrome'", "open notes", "open Notes app", "open Settings", "open settings,",
    "open example.com, please", "open example.com?x=1.", "open example.com/x.", "open example.com#x.", "open Amazon", "open amazon", "open Amazon.",
]
POLITE = ["please {p}", "Please {p}", "hey freefall, {p}", "freefall {p}", "can you {p}", "could you {p}", "please please {p}", "hey freefall {p}", "{p} please", "{p}, please", "{p} please!", "{p} please...", "{p}please", "PLEASE {P}", "can yous {p}", "please  {p}"]
APPS = [None, "Safari", "Notes", "Google Chrome Canary", "chrome.exe", "Xcode", "Firefox Developer Edition", "  Arc  ", "Microsoft Edge Beta", "Brave", "opera", "Safari Technology Preview", "Mail", "Finder", "zen browser", "tor browser", "Edge", "VSCodium", "chrome", "", " "]
PLATFORMS = [None, "macos", "windows", "linux", "beos", "", "Windows"]

INTENTS = [
    {"kind": "scroll", "text": "", "keys": [], "dx": 0, "dy": 360, "button": "left", "count": 1, "scale": 1.0, "pages": 0.0},
    {"kind": "scroll", "text": "", "keys": [], "dx": 0, "dy": 0, "button": "left", "count": 1, "scale": 1.0, "pages": 1.0},
    {"kind": "scroll", "text": "", "keys": [], "dx": 0, "dy": 0, "button": "left", "count": 1, "scale": 1.0, "pages": -0.5},
    {"kind": "scroll", "text": "", "keys": [], "dx": 0, "dy": 0, "button": "left", "count": 1, "scale": 1.0, "pages": 2.5},
    {"kind": "scroll", "text": "", "keys": [], "dx": 0, "dy": 0, "button": "left", "count": 1, "scale": 1.0, "pages": 10.0},
    {"kind": "scroll", "text": "", "keys": [], "dx": 5, "dy": -360, "button": "left", "count": 1, "scale": 1.0, "pages": 0.0},
    {"kind": "repeat", "text": "", "keys": [], "dx": 0, "dy": 360, "button": "left", "count": 1, "scale": 1.0, "pages": 0.0},
    {"kind": "repeat", "text": "", "keys": [], "dx": 0, "dy": 360, "button": "left", "count": 1, "scale": 0.5, "pages": 0.0},
    {"kind": "repeat", "text": "", "keys": [], "dx": 3, "dy": -3, "button": "left", "count": 1, "scale": 0.5, "pages": 0.0},
    {"kind": "repeat", "text": "", "keys": [], "dx": 100, "dy": 101, "button": "left", "count": 1, "scale": 0.5, "pages": 0.0},
    {"kind": "repeat", "text": "", "keys": [], "dx": 0, "dy": 0, "button": "left", "count": 1, "scale": 0.5, "pages": 0.0},
    {"kind": "press", "text": "", "keys": ["cmd", "shift", "t"], "dx": 0, "dy": 0, "button": "left", "count": 1, "scale": 1.0, "pages": 0.0},
    {"kind": "press", "text": "", "keys": [], "dx": 0, "dy": 0, "button": "left", "count": 1, "scale": 1.0, "pages": 0.0},
    {"kind": "type", "text": "hello world", "keys": [], "dx": 0, "dy": 0, "button": "left", "count": 1, "scale": 1.0, "pages": 0.0},
    {"kind": "type", "text": "it's \"quoted\"", "keys": [], "dx": 0, "dy": 0, "button": "left", "count": 1, "scale": 1.0, "pages": 0.0},
    {"kind": "type", "text": "", "keys": [], "dx": 0, "dy": 0, "button": "left", "count": 1, "scale": 1.0, "pages": 0.0},
    {"kind": "type", "text": "line1\nline2", "keys": [], "dx": 0, "dy": 0, "button": "left", "count": 1, "scale": 1.0, "pages": 0.0},
    {"kind": "open", "text": "Safari", "keys": [], "dx": 0, "dy": 0, "button": "left", "count": 1, "scale": 1.0, "pages": 0.0},
    {"kind": "open", "text": "https://example.com/x y", "keys": [], "dx": 0, "dy": 0, "button": "left", "count": 1, "scale": 1.0, "pages": 0.0},
    {"kind": "open", "text": "javascript:alert(1)", "keys": [], "dx": 0, "dy": 0, "button": "left", "count": 1, "scale": 1.0, "pages": 0.0},
    {"kind": "open", "text": "http://", "keys": [], "dx": 0, "dy": 0, "button": "left", "count": 1, "scale": 1.0, "pages": 0.0},
    {"kind": "open", "text": "x" * 201, "keys": [], "dx": 0, "dy": 0, "button": "left", "count": 1, "scale": 1.0, "pages": 0.0},
    {"kind": "open", "text": "x" * 200, "keys": [], "dx": 0, "dy": 0, "button": "left", "count": 1, "scale": 1.0, "pages": 0.0},
    {"kind": "click", "text": "", "keys": [], "dx": 0, "dy": 0, "button": "left", "count": 1, "scale": 1.0, "pages": 0.0},
    {"kind": "click", "text": "", "keys": [], "dx": 0, "dy": 0, "button": "right", "count": 1, "scale": 1.0, "pages": 0.0},
    {"kind": "click", "text": "", "keys": [], "dx": 0, "dy": 0, "button": "left", "count": 2, "scale": 1.0, "pages": 0.0},
    {"kind": "click", "text": "", "keys": [], "dx": 0, "dy": 0, "button": "right", "count": 2, "scale": 1.0, "pages": 0.0},
    {"kind": "other", "text": "", "keys": [], "dx": 0, "dy": 0, "button": "left", "count": 1, "scale": 1.0, "pages": 0.0},
]
SIZES = [(1440, 900), (1, 1), (0, 100), (100, 0), (-5, 10), (2880, 1800), (399, 1), (1000, 799), (2, 3)]
POINTERS = [None, [0, 0], [719, 449], [720, 450], [1439, 899], [1440, 900], [-1, 5], [5, -1], [1000, 1000]]

DISPLAYS = {
    "d1": {"origin": [0, 0], "width_pt": 1440, "height_pt": 900},
    "d2": {"origin": [1440, -200], "width_pt": 1920, "height_pt": 1080},
    "str": {"origin": ["10", "20.5"], "width_pt": "800", "height_pt": 600},
    "bad": {"origin": [0], "width_pt": 800},
    "zero": {"origin": [0, 0], "width_pt": 0, "height_pt": 600},
    "neg": {"origin": [0, 0], "width_pt": -1, "height_pt": 600},
    "txt": {"origin": ["x", 0], "width_pt": 800, "height_pt": 600},
    "none": {"origin": [None, 0], "width_pt": 800, "height_pt": 600},
    "bool": {"origin": [True, False], "width_pt": 10, "height_pt": 10},
}
FRAMES = [
    {"meta": {}, "width": 1440, "height": 900},
    {"meta": {"display": "d1"}, "width": 1440, "height": 900},
    {"meta": {"display": "d2"}, "width": 960, "height": 540},
    {"meta": {"display": "str"}, "width": 400, "height": 300},
    {"meta": {"display": "bad"}, "width": 100, "height": 100},
    {"meta": {"display": "zero"}, "width": 100, "height": 100},
    {"meta": {"display": "neg"}, "width": 100, "height": 100},
    {"meta": {"display": "txt"}, "width": 100, "height": 100},
    {"meta": {"display": "none"}, "width": 100, "height": 100},
    {"meta": {"display": "bool"}, "width": 100, "height": 100},
    {"meta": {"display": "nope"}, "width": 100, "height": 100},
    {"meta": {"region": [100, 50, 800, 600]}, "width": 400, "height": 300},
    {"meta": {"region": [0, 0, 1440, 900]}, "width": 1440, "height": 900},
    {"meta": {"region": [0, 0, 0, 0]}, "width": 100, "height": 100},
    {"meta": {"region": [0, 0, -1, 5]}, "width": 100, "height": 100},
    {"meta": {"region": [0, 0, 800]}, "width": 100, "height": 100},
    {"meta": {"region": [0, 0, "a", 5]}, "width": 100, "height": 100},
    {"meta": {"region": "100,50,800,600"}, "width": 100, "height": 100},
    {"meta": {"display": "d1", "region": [500, 400, 300, 200]}, "width": 150, "height": 100},
    {"meta": {"display": None}, "width": 100, "height": 100},
    {"meta": {"display": "d2"}, "width": 0, "height": 0},
]
POINTS = [(0, 0), (100, 100), (1439.9, 899.9), (1440, 900), (-1, 0), (0, -0.5), (1500, 0), (1500, -100), (1599.5, -199.5), (399, 299), (400, 300), (0.5, 0.5), (True, False), ("1", 2), (None, 2), (float("inf"), 1), (float("nan"), 1), (1, float("nan"))]


def main() -> None:
    rows: list[dict] = []
    phrases = SHORTCUTS + SCROLLS + PAGES + TABS + ZOOM + CLICKS + PRESS + TYPES + OPENS + ["", " ", "hello", "scroll", "please", "open", "type", "press", "click", "tab", "undo it please", "x" * 2016, "x" * 2017, "a\nb", "please scroll down\nplease scroll up", "¡scroll down!", "¿undo?", "undo\u0000", "undo", "pre\u0301ss cmd+t", "scroll down \u0000"]
    # every phrase with no platform/app, and the browser-only ones across apps and platforms
    for p in phrases:
        rows.append({"fn": "match_flat", "args": [p]})
    for p in SHORTCUTS[:40] + ZOOM + PRESS[:12]:
        for app in APPS:
            rows.append({"fn": "match_flat", "args": [p, None, None, None, app]})
        for plat in PLATFORMS:
            rows.append({"fn": "match_flat", "args": [p, None, 100.0, plat, "Safari"]})
            rows.append({"fn": "match_flat", "args": [p, None, 100.0, plat, "Notes"]})
    for p in SCROLLS[:12] + PAGES[:8] + TABS + CLICKS[:4] + OPENS[:10] + TYPES[:6]:
        for template in POLITE:
            text = template.format(p=p, P=p.upper())
            rows.append({"fn": "match_flat", "args": [text]})
    # the repeat window: now - t at the edges, and a last scroll with no movement
    for p in ["again", "once more", "one more time", "keep going", "keep scrolling", "scroll more", "more", "a little more", "a bit more", "a tiny bit more", "a wee bit more", "little more", "a little bit more", "a little", "Again", "MORE!", "another page", "another", "another one", "next page"]:
        for dt in [-1.0, -0.001, 0.0, 1.0, 14.999, 15.0, 15.001, 100.0]:
            for ls in [{"t": 100.0 - dt, "dx": 0, "dy": 360}, {"t": 100.0 - dt, "dx": 5, "dy": 0}, {"t": 100.0 - dt, "dx": 0, "dy": 0}]:
                rows.append({"fn": "match_flat", "args": [p, ls, 100.0]})
        rows.append({"fn": "match_flat", "args": [p, None, 100.0]})
        rows.append({"fn": "match_flat", "args": [p, {"t": 100.0, "dx": 0, "dy": 360}, None]})
    rows.append({"fn": "match_flat", "args": ["again", {"t": "100", "dx": 0, "dy": 360}, 100.0]})
    rows.append({"fn": "match_flat", "args": ["again", {"t": 100.0, "dx": "0", "dy": 360}, 100.0]})
    rows.append({"fn": "match_flat", "args": ["again", {"dx": 0, "dy": 360}, 100.0]})
    rows.append({"fn": "match_flat", "args": ["again", [100.0, 0, 360], 100.0]})
    for intent in INTENTS:
        for w, h in SIZES:
            rows.append({"fn": "plan_lines", "args": [intent, w, h]})
        for pointer in POINTERS:
            rows.append({"fn": "plan_lines", "args": [intent, 1440, 900, pointer]})
    rows.append({"fn": "plan_lines", "args": [{"kind": "press"}, 100, 100]})
    rows.append({"fn": "plan_lines", "args": [{"kind": "scroll", "dy": 10}, 100, 100]})
    rows.append({"fn": "plan_lines", "args": [{"kind": "open", "text": 5}, 100, 100]})
    rows.append({"fn": "plan_lines", "args": [{"kind": "type", "text": 5}, 100, 100]})
    rows.append({"fn": "plan_lines", "args": [{"kind": "click"}, "100", "100"]})
    rows.append({"fn": "plan_lines", "args": [{"kind": "click"}, None, 100]})
    rows.append({"fn": "plan_lines", "args": [{"kind": "other", "text": "x"}, 100, 100]})
    rows.append({"fn": "plan_lines", "args": [{"kind": "other"}, 100, 100, "0"]})
    rows.append({"fn": "plan_lines", "args": [[], 100, 100]})
    for frame in FRAMES:
        for gx, gy in POINTS:
            rows.append({"fn": "pointer_in_frame_flat", "args": [gx, gy, frame, DISPLAYS]})
        rows.append({"fn": "pointer_in_frame_flat", "args": [10, 10, frame, {}]})
        rows.append({"fn": "pointer_in_frame_flat", "args": [10, 10, frame, None]})
        rows.append({"fn": "pointer_in_frame_flat", "args": [10, 10, {"meta": frame["meta"]}, DISPLAYS]})
    rows.append({"fn": "pointer_in_frame_flat", "args": [10, 10, {"meta": None, "width": 1, "height": 1}, DISPLAYS]})
    rows.append({"fn": "pointer_in_frame_flat", "args": [10, 10, {"meta": {"region": None}, "width": 1, "height": 1}, DISPLAYS]})
    rows.append({"fn": "pointer_in_frame_flat", "args": [10, 10, {"meta": {"display": 5}, "width": 1, "height": 1}, {5: {"origin": [0, 0], "width_pt": 10, "height_pt": 10}}]})
    for app in APPS + ["chrome.exe ", "CHROME.EXE", "Google Chrome", "firefox", "Safari", "brave browser", "Brave Browser", "opera GX", "Edge", "edge.exe", "DuckDuckGo", "Zen", "Vivaldi", "Safari Technology Preview", "Firefox Developer Edition", "Microsoft Edge Beta", "Google Chrome Canary", "Chromium", "chromium.exe", "Safari.app", "Chrome", "yandex", "whale", "naver whale", "epiphany", "gnome web", "Konqueror", "Mail", "Notes", "xcode", "finder", "Arc", "  Chrome  ", "chrome .exe", "chrome.exe.exe", "brave", "Brave", "opera", "Opera"]:
        rows.append({"fn": "is_browser", "args": [app]})
    for plat in PLATFORMS + ["macOS", "MACOS", "linux "]:
        rows.append({"fn": "resolve_platform", "args": [plat]})
    def codec(v):
        """The record codec: non-finite floats as {"$num": ...}."""
        if isinstance(v, float) and v != v:
            return {"$num": "NaN"}
        if isinstance(v, float) and v in (float("inf"), float("-inf")):
            return {"$num": "Infinity" if v > 0 else "-Infinity"}
        if isinstance(v, list):
            return [codec(x) for x in v]
        if isinstance(v, dict):
            return {k: codec(x) for k, x in v.items()}
        return v

    OUT.write_text("".join(json.dumps(codec(r), ensure_ascii=False) + "\n" for r in rows))
    counts: dict[str, int] = {}
    for r in rows:
        counts[r["fn"]] = counts.get(r["fn"], 0) + 1
    print(f"wrote {OUT}: {len(rows)} inputs {counts}")


if __name__ == "__main__":
    main()
