# Day 12, part 1: Unfathomable Workshop

Code: [`src/bin/day12.rs`](../src/bin/day12.rs)

## Problem

The input defines rooms. Each room has a one-character name and two grids of
the same size:

- a recursive grid of room names
- a mundane grid of walls (`#`) and floors (`.`), with one opening in the
  middle of each outer wall

The workshop is a single room `T` in recursive mode. Each recursive expansion
replaces every room name in the current map with a full copy of that room's
recursive grid. After 8 expansions, every name is deployed in mundane mode and
the question is the fewest steps from any floor cell in the leftmost column to
any floor cell in the rightmost column. Moves are up, down, left and right.

## Why a search over the map fails

The example uses 5x5 rooms. Eight expansions give 5^9 rooms per side and a
9,765,625 x 9,765,625 map. The real input uses 19x19 rooms, which gives
19^9 rooms (about 3.2 x 10^11) and 19^10 cells (about 6.1 x 10^12) per side.
The map cannot be built, and a BFS cannot visit it.

## Key observations

1. The only openings in a room's outer wall are the four edge centres. The
   code assumes this, and both the example and the real input satisfy it.
   Neighbouring rooms' openings line up exactly, so two rooms are joined by a
   single 1-step edge between facing openings.
2. The same holds for any block of rooms. The boundary of a block is a row of
   rooms, each contributing one opening. A path inside a block only needs to
   know how its openings are connected, not what is inside.
3. The start and end cells are exactly the west openings of the left column and
   the east openings of the right column, because those are the only floor
   cells on the outer edge of the whole map.

## Algorithm

Build a summary for each block: a map from pairs of boundary openings to the
shortest step count between them, with only reachable pairs stored.

A port is `(side, index)`, where `index` is the room's position along that side
of the block. A single room has four ports, each with index 0.

### Level 0: a single room

`room_summary` runs a BFS inside the mundane grid from each of the four edge
centres and records the distance to each of the others. Many rooms connect only
some pairs of their openings, so those entries are simply missing.

### Level L: assembling a block

`combine` takes a grid of room names and the summary of each sub-block, which is
the room named in that cell at the level below:

1. Make a node for every port that appears in a sub-block's summary. Add an
   edge for every summary entry, weighted by its distance.
2. Join each east port to the west port of the neighbour on its right, and each
   south port to the north port of the neighbour below. The edge weight is 1.
3. Pick out the nodes that lie on the outside of the whole block. A north port
   in the top row of sub-blocks becomes block port `(N, col * sub_size + index)`,
   and likewise for the other sides.
4. Run Dijkstra from each boundary node. Record the distance to every other
   boundary node that is reachable.

### Putting the levels together

Summaries are computed for every room name at each level, so level L is built
from level L-1 for all names at once:

```text
level 0   room_summary(room)                         one room
level 1   combine(rec(c), level 0)                   1 expansion's worth of rooms
...
level 8   combine(rec(c), level 7)
answer    combine(rec(T), level 8)  then min over (West -> East) entries
```

`k` expansions of the root need `k` rounds of `combine` for every name, then one
final `combine` for the root itself. The final step gives 8 + 1 = 9 levels of
nesting, which matches the 5^9 rooms per side above.

The answer is the smallest distance among entries that go from a west port to
an east port of the root block.

## Why it is fast

The cost of `combine` depends on how many ports the sub-blocks keep, not on
how big they are. A port is dropped from a summary when it connects to no other
boundary port. With these inputs, summaries stay very small:

| Input | Largest summary at any level |
|---|---|
| Example (5x5 rooms) | 4 entries |
| Real input (19x19 rooms) | 12 entries |

Each `combine` is then a Dijkstra over a few thousand nodes. The whole run is
8 rounds over 36 names and takes about 170 ms.

This is a property of the data, not a guarantee. An input where many openings
stayed connected through every level would need summaries that grow with the
side length, and this approach would slow down badly.

## Checks

- Example, 0 expansions: 40, as the puzzle states.
- Example, 8 expansions: 19472200, as the puzzle states.
- `expand_once_example` checks the brute-force expansion against the
  definition. `crossing_without_expansion` checks the summaries against the
  25x25 example.

## Pitfalls

- The root is room `T`, as the puzzle states, not the first room in the file.
  The example lists `T` first, so the example passes either way. The real
  input starts with `m`, and using it gave a wrong, too-low answer.
- Distances reach about 10^15, so they need `u64`.
- The room summaries only look at the four edge centres. This is only valid
  because every other edge cell is a wall.
