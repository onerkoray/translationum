"""Author name key shared by the BnF and GND bridges: consonant skeleton of
the surname, first letter of the forename, birth year."""
import re, unicodedata

DIGRAPHS = [("shch", "s"), ("chtch", "s"), ("sch", "s"), ("tsch", "c"), ("tch", "c"),
            ("tsu", "c"), ("ts", "c"), ("zh", "z"), ("kh", "h"), ("ch", "s"), ("sh", "s"),
            ("ph", "f"), ("th", "t"), ("ck", "k")]

def fold(text):
    text = unicodedata.normalize("NFKD", text)
    text = "".join(c for c in text if not unicodedata.combining(c)).lower()
    return re.sub(r"[^a-z0-9]+", " ", text).strip()

def skeleton(word):
    for a, b in DIGRAPHS:
        word = word.replace(a, b)
    out = ""
    for c in word:
        if c in "aeiouyjw" or c == " ":
            continue
        if not out.endswith(c):
            out += c
    return out

def key(surname, forename, dates):
    s = skeleton(fold(surname))
    f = fold(forename)[:1]
    m = re.search(r"(\d{3,4})", dates or "")
    if not s or not f or not m or (dates or "").lstrip().startswith("-"):
        return None
    return f"{s}|{f}|{m.group(1)}"
