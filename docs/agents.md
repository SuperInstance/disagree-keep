# disagree-keep agent contract

## Call

- `keep(readings: &[Reading]) -> Result<Kept, KeepError>`
- `Reading { source, quantity, value, scale }`
- `Kept::Agree { quantity, value, scale, sources }`
- `Kept::Disagree { quantity, scale, readings, spread }`

## Success

- All values identical: `Agree` with that value and every source, in input order.
- Any values differ: `Disagree` with every supplied reading and `spread = max - min`.
- Depths 2000 and 30000 stay `Disagree { spread: 28000, .. }` with both values present.
- Identical values `Agree` and keep both sources.

## Failure

`Empty`, `MixedQuantity`, `MixedScale`, `DuplicateSource`, `SpreadOverflow`. Mixed quantity is refused. Empty input is refused.

## Invariants

- The crate emits no mean, median, or chosen winner.
- Input order of readings and sources is preserved.
- The API only sees supplied readings. A missing source is not an argument and is not invented as zero.
- One supplied reading of 2000 returns `Agree` at 2000 from that one source.

## Out of scope

Reading sensors, converting units, blending disagreeing values, and filling gaps for omitted sources.

## Does not prove

A passing test is not a proof, a safety claim, or a rate. `Agree` does not prove the shared value is true. `Disagree` does not prove which source is wrong. Keeping both readings does not prove a later blend was refused.
