"""Check native dialog placeholders and Android's shared Fluent vocabulary."""
from pathlib import Path
import re
import xml.etree.ElementTree as ET

root = Path(__file__).resolve().parents[2]


def messages(locale):
    result = {}
    for source in sorted((root / "locales" / locale).glob("*.ftl")):
        text = source.read_text(encoding="utf-8")
        for match in re.finditer(r"^([a-z0-9-]+) = *(.*(?:\n[ \t]+.*)*)", text, re.M):
            key, value = match.groups()
            assert key not in result, (locale, key)
            result[key] = set(re.findall(r"\$[\w-]+", value))
    return result


def resources(folder):
    tree = ET.parse(root / "android/res" / folder / "mobile.xml")
    result = {}
    for item in tree.findall("string"):
        assert item.text and item.text.strip(), (folder, item.attrib)
        result[item.get("name")] = sorted(re.findall(r"%\d+\$[sd]", item.text))
    return result


def verify():
    base = messages("en-US")
    native = resources("values")
    mobile = {k for k in base if 'android-' in k}
    locales = re.findall(r'language\("([^"]+)"', (root / "src/i18n.rs").read_text())
    assert len(locales) >= 23 and len(mobile) >= 13
    for locale in locales:
        lang = messages(locale)
        for key in base if locale == "es-ES" else mobile:
            assert lang.get(key) == base[key], (locale, key)
        code = {"pt-PT": "pt-rPT", "zh-TW": "zh-rTW", "he-IL": "iw", "id-ID": "in"}.get(
            locale, locale.split("-")[0])
        folder = "values" if locale == "en-US" else "values-" + code
        assert resources(folder) == native, folder
    print(f"Languages OK: {len(locales)} × {len(native)} native strings, "
          f"{len(mobile)} Android messages, {len(base)} Spanish keys", flush=True)


if __name__ == "__main__":
    verify()
