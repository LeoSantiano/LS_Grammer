"""Read a uiautomator dump: find a node by text or description, or list everything on screen.

  android-ui.py <ui.xml> find <regex>   prints "x y label" for the first match (exit 1 if none)
  android-ui.py <ui.xml> texts          prints every text and description, one per line
"""
import re
import sys
import xml.etree.ElementTree as ET


def nodes(path):
    try:
        return list(ET.parse(path).getroot().iter("node"))
    except Exception:
        return []


def labels(node):
    for attr in ("text", "content-desc"):
        value = node.get(attr) or ""
        if value:
            yield value


def center(bounds):
    x1, y1, x2, y2 = map(int, re.findall(r"\d+", bounds))
    return (x1 + x2) // 2, (y1 + y2) // 2


def main():
    path, cmd = sys.argv[1], sys.argv[2]
    if cmd == "find":
        pattern = re.compile(sys.argv[3])
        for node in nodes(path):
            for value in labels(node):
                if pattern.search(value):
                    x, y = center(node.get("bounds", "[0,0][0,0]"))
                    print(x, y, value.replace("\n", " "))
                    return 0
        return 1
    if cmd == "bounds":
        pattern = re.compile(sys.argv[3])
        for node in nodes(path):
            for value in labels(node):
                if pattern.search(value):
                    print(node.get("bounds", ""))
                    return 0
        return 1
    if cmd == "texts":
        for node in nodes(path):
            for value in labels(node):
                print(value.replace("\n", " "))
        return 0
    return 2


if __name__ == "__main__":
    sys.exit(main())
