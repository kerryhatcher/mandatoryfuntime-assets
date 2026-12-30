"""Compile a private copy of the game to capture its exterior draw calls."""
import os
from pathlib import Path
import subprocess
import sys

REV = "4efa1650847b3f1777ecf293fd1416aa99fdca5e"
HERE = Path(__file__).resolve().parent
WORK = HERE.parents[1] / "target/import"


def prepare(source):
    game = WORK / "game"
    game.mkdir(parents=True, exist_ok=True)
    archive = WORK / "game.tar"
    subprocess.run(["git", "-C", source, "archive", "-o", archive, REV], check=True)
    subprocess.run(["tar", "-xf", archive, "-C", game], check=True)
    archive.unlink()

    def edit(path, old, new):
        path = game / path
        text = path.read_text()
        if old not in text:
            raise ValueError(f"Missing {old} in {path}")
        path.write_text(text.replace(old, new, 1))

    for level in (1, 3):
        edit("Cargo.toml", f"opt-level = {level}", "opt-level = 0")
    edit("src/main.rs", "fn main() {", """fn main() {
    city::layers::extract();
}
#[allow(dead_code)]
fn game_main() {""")
    edit("src/city.rs", "mod layers;", "pub mod layers;")
    edit("src/indoors.rs", "fn shape(", "pub(crate) fn shape(")
    edit("src/world/parcels/mod.rs", "#[cfg(test)]\n        pub const NAMES", "pub const NAMES")
    for field in ("positions", "normals", "colours", "indices"):
        edit("src/batch.rs", f"    {field}: Vec", f"    pub(crate) {field}: Vec")
    with (game / "src/city/layers.rs").open("a") as file:
        file.write("\n" + (HERE / "extract.rs").read_text())
    return game


if __name__ == "__main__":
    game = prepare(Path(sys.argv[1]).resolve())
    raw = WORK / "raw"
    raw.mkdir(exist_ok=True)
    subprocess.run(["cargo", "build", "--locked"], cwd=game, check=True,
                   env=dict(os.environ, CARGO_PROFILE_DEV_DEBUG="0"))
    subprocess.run([game / "target/debug/escape_room"], cwd=game, check=True,
                   env=dict(os.environ, MFT_OUTPUT=str(raw)))
