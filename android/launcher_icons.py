"""Package the original 256 px PNG in each Aeri icon without resizing it."""
from pathlib import Path
import struct
import sys
import xml.etree.ElementTree as ET

root = Path(__file__).resolve().parent
android = "{http://schemas.android.com/apk/res/android}"
for alias in ET.parse(root / "AndroidManifest.xml").iter("activity-alias"):
    name = alias.get(android + "icon").split("/")[1]
    if name == "icon":
        continue
    data = (root.parent / "assets/icon/variants" / (name.removeprefix("launcher_") + ".ico")).read_bytes()
    for i in range(struct.unpack_from("<H", data, 4)[0]):
        w, h, size, offset = struct.unpack_from("<BB6xII", data, 6 + i * 16)
        image = data[offset:offset + size]
        if w == h == 0 and image.startswith(b"\x89PNG\r\n\x1a\n"):
            (Path(sys.argv[1]) / (name + ".png")).write_bytes(image)
            break
    else:
        raise ValueError("Missing launcher image " + name)
