"""Seed editable model notes once for new local exterior recipes."""

import json
import sys
from pathlib import Path

PACKS = Path(__file__).resolve().parents[2] / "parcels/us/ga/bibb"


def seed_wiki(pack):
    index = json.loads((pack / "parcel-index.json").read_text())
    meta = index["parcel"]
    module = meta["module"]
    title = meta["name"].removesuffix(", Macon, Georgia")
    fields = {
        "schema": 1,
        "parcel": meta["id"],
        "title": title,
        "address": meta["address"] or "Macon, Georgia",
        "aliases": meta["parcel_ids"],
        "tags": sorted({node["kind"] for node in index["nodes"][1:]}),
        "kind": "model",
    }
    base = "https://github.com/kerryhatcher/mandatoryfuntime-assets/blob/main/parcels"
    fields["sources"] = [
        {
            "title": f"Rust recipe · {module}",
            "url": f"{base}/{meta['id']}/geometry/mod.rs",
        }
    ]
    fields["images"] = []
    with (pack / "wiki.md").open("x", encoding="utf-8") as out:
        out.write("---\n")
        for key, value in fields.items():
            out.write(f"{key}: {json.dumps(value, ensure_ascii=False)}\n")
        out.write(
            f"---\n\nThe model of {title} includes {', '.join(fields['tags'])}. "
            "Its bounds follow the model geometry and may differ from surveyed parcel lines.\n"
        )


if __name__ == "__main__":
    for key in sys.argv[1:]:
        seed_wiki(PACKS / key)
