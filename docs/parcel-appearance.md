# Optional parcel artwork, signage and names

The standalone exterior exporter builds the public edition. It reads no private catalog, bucket or credentials. Inspect the mural at 807 Forsyth Street with these commands.

```sh
just exteriors Q074-0545
just preview --parcel Q074-0545
just preview --parcel Q074-0545 --plain
just preview --parcel Q074-0545 --node artwork
```

Use `--plain` to skip both optional mesh layers in a group. The terrain, shell, blank mounting surfaces and shared objects stay in place. Open the scene or use `--node` for layer selection. Opening a GLB by path always opens that literal file.

## File contract

Each replacement uses the full parcel ID as its directory. A directory can override any subset of the public files.

```text
appearance-v1/
  us/ga/bibb/Q074-0545/
    artwork.glb
    names.json
  us/ga/bibb/Q074-0422/
    signage.glb
```

| File | Contents |
| --- | --- |
| `artwork.glb` | Pictures, murals and painted designs, including any words integral to the image |
| `signage.glb` | Lettering and custom sign assemblies, including field lettering |
| `names.json` | A display name and address for the same parcel |

```json
{
  "schema": 1,
  "parcel": "us/ga/bibb/Q074-0545",
  "name": "Biscuit & Banjo Restaurant",
  "address": "807 Forsyth St"
}
```

A GLB replaces the entire corresponding scene member. Use the same mesh node name as the file stem and embed all buffers and images. Keep coordinates in metres, Y up, relative to the parcel's `origin_game_xz` at Y = 0. The scene matrix is the identity for both layers. Changing text width or mural size must leave its mounting position fixed. A names file changes display text only. Changing lettering on the model also requires the corresponding GLB.

In a public recipe use `s.artwork(...)` or `s.signage(...)` for custom drawing. The outer layer owns nested calls. The common picture and lettering routines already select a layer. Leave load-bearing walls and shared objects outside the callbacks. To customize the public title, put a public `names.json` next to the parcel manifest. Otherwise the exporter derives it from the manifest. Rebuild with `just exteriors <id>` and update the tracked parcel index if its nodes change.

## Use a private copy

Keep originals outside the checkout and all release directories. A local mirror or authenticated bucket mount works directly.

```sh
private="$HOME/.local/share/mandatoryfuntime/appearance-v1"
just preview --appearance "$private" --parcel Q074-0545
just preview --appearance "$private"
```

The picker reads local replacement names for display and search. It never crawls a remote catalog. Remote replacement names load when opening a scene. The public wiki, SQLite search database and release files remain public. Stable parcel IDs, module paths, historical source references and prior Git commits can contain historical names. These layers do not anonymize repository history.

## Private HTTPS catalog

Upload only the optional files to a private bucket using the relative keys above. Use an authorized signing service to issue HTTPS GET URLs. Keep the signed URLs, generated catalog and its sibling `.mft-appearance-cache` in a user-only directory. The signed URLs grant access until expiry. Downloaded files remain available from the private cache after expiry.

Create a JSON object mapping the desired relative keys to signed URLs. An example with a placeholder URL follows.

```json
{
  "us/ga/bibb/Q074-0545/artwork.glb": "https://private.example.org/us/ga/bibb/Q074-0545/artwork.glb?signature=example"
}
```

```sh
private="$HOME/.local/share/mandatoryfuntime/appearance-v1"
python3 tools/exteriors/appearance.py "$private" "$private/urls.json" "$private/catalog.json"
just preview --appearance "$private/catalog.json" --parcel Q074-0545
```

The helper writes a new file and never uploads or signs anything. It pins byte lengths and SHA-256 hashes from the local mirror. Renew signed URLs by generating a fresh catalog. Use `--offline` for cached downloads. The SDK exposes `AssetClient::fetch_appearance` for applications with a separate private client. Retain the returned handle while reading the asset.

Missing entries, rejected downloads and unrecognized replacements fall back independently to their public files. A malformed catalog fails at startup. A private catalog cannot replace arbitrary scene members or redirect the public catalog. Public releases contain only the public files generated under `target/game`. The separately authored Washington Park intersection and street and rail packs retain their own formats.

## Source revision

The original snapshot is recorded in each manifest. The supplemental changes come from [game revision 1fe22c34](https://github.com/kerryhatcher/mandatoryfuntime/commit/1fe22c34f23539486176e8b3546670de9093bb6a). They cover exterior grading and openings, house roofs, park facilities, sports venues, replacement artwork and signs, and the street survey corrections. The 19 divider lights belong to the Poplar underpass. The road import excludes those fixtures. The Terminal Station track and deck ownership remains unchanged.
