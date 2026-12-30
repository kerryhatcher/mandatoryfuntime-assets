# Pavements of streets

A street has here its real pavements, in place of the flat strip of one width that the map puts beside each road. Two files for each street:

- `<street>.trace` is what somebody traced and saw. Edit this one.
- `<street>.txt` is what the game reads. `uv run tools/pavements.py CACHE` writes it, with a height for each place from Macon-Bibb County's elevation model.
  Add a new one to `FILES` in `src/world/pavements.rs`.

## The trace

```
line NAME X Z X Z ...              a line to measure along, in block coordinates
walk NAME line=NAME [soft=4] [slab=1.5]   a pavement starts; soft= rounds the bends of the line over so many metres each way
at S KERB BACK [what it is like]   S metres along the line, the face of the kerb and the back of the pavement are so far to its right (negative: left)
```

What `at` says holds until the next one. The last of a walk has `end`.

- `top=` `concrete` (the default), `brick`, `asphalt`, `pad` (bumps felt underfoot), `barred` (yellow bars where cars cross), `grass`.
- `verge=` so many metres behind the kerb are grass, and the rest is walk.
- `drive`: the kerb is dropped, with a slope at each end. Used for drives and for the ramps at crossings.
- `paint=` `yellow`, or `worn` where little of it is left. `tone=` `grey` (the default), `brown`, `pale` for new slabs, `dark`.
- `high=` the height of the kerb, 0.15 m if not given. `known=guess` where a tree or a car hides it.
