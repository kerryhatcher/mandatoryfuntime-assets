"""Externalize embedded GLB images for group loading, preserving PBR and extras."""

import hashlib
import json
import struct


def unpack(path):
    data = path.read_bytes()
    magic, version, total, length, kind = struct.unpack_from("<4sIII4s", data)
    assert (magic, version, total, kind) == (b"glTF", 2, len(data), b"JSON")
    doc = json.loads(data[20 : 20 + length])
    start = 28 + length
    size, kind = struct.unpack_from("<I4s", data, start - 8)
    assert kind == b"BIN\0" and size == len(data) - start
    return doc, data[start:]


def view_bytes(view, data):
    start = view.get("byteOffset", 0)
    return data[start : start + view["byteLength"]]


def externalize(path):
    """Handle the exporters' dense accessor buffers, including custom streams."""
    doc, data = unpack(path)
    if not doc.get("images"):
        return path.stem
    views = doc["bufferViews"]
    images = set()
    for image in doc["images"]:
        index = image.pop("bufferView")
        images.add(index)
        pixels = view_bytes(views[index], data)
        suffix = {"image/jpeg": "jpg", "image/png": "png"}[image["mimeType"]]
        name = hashlib.sha256(pixels).hexdigest() + "." + suffix
        dest = path.parent / name
        if not dest.exists():
            dest.write_bytes(pixels)
        image["uri"] = name
    blob = bytearray()
    mapping = {}
    doc["bufferViews"] = []
    for i, view in enumerate(views):
        if i in images:
            continue
        mapping[i] = len(doc["bufferViews"])
        doc["bufferViews"].append(dict(view, byteOffset=len(blob)))
        blob.extend(view_bytes(view, data))
        blob.extend(bytes(-len(blob) % 4))
    for accessor in doc["accessors"]:
        assert "sparse" not in accessor
        accessor["bufferView"] = mapping[accessor["bufferView"]]
    doc["buffers"] = [dict(byteLength=len(blob))]
    header = json.dumps(doc, separators=(",", ":")).encode()
    header += b" " * (-len(header) % 4)
    out = path.with_stem(path.stem + "-shared")
    out.write_bytes(
        struct.pack(
            "<4sIII4s", b"glTF", 2, 28 + len(header) + len(blob), len(header), b"JSON"
        )
        + header
        + struct.pack("<I4s", len(blob), b"BIN\0")
        + blob
    )
    return out.stem


def verify(path):
    """Compare every image, accessor and node against the self-contained GLB."""
    doc, data = unpack(path)
    original, source = unpack(path.with_stem(path.stem.removesuffix("-shared")))
    files = []
    for image, old in zip(doc["images"], original["images"], strict=True):
        uri = image.pop("uri")
        index = old.pop("bufferView")
        pixels = (path.parent / uri).read_bytes()
        assert pixels == view_bytes(original["bufferViews"][index], source)
        assert uri.split(".")[0] == hashlib.sha256(pixels).hexdigest()
        files.append(uri)
    for new, old in zip(doc["accessors"], original["accessors"], strict=True):
        a = doc["bufferViews"][new.pop("bufferView")]
        b = original["bufferViews"][old.pop("bufferView")]
        assert view_bytes(a, data) == view_bytes(b, source)
        assert dict(a, byteOffset=0) == dict(b, byteOffset=0)
    for d in (doc, original):
        del d["buffers"], d["bufferViews"]
    assert doc == original
    return sorted(set(files))
