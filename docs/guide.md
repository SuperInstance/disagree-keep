# disagree-keep guide

## Why both readings stay

Two depth sounders can read 2000 mm and 30000 mm. A blended 16000 mm is a depth no sounder reported. This crate keeps every supplied integer reading of one named quantity. When the values differ, it returns the disagreement and the spread. It does not emit a mean, a median, or a chosen winner.

## Call

```rust
use disagree_keep::{keep, Kept, Reading};

let kept = keep(&[
    Reading { source: "dpt".into(), quantity: "depth_mm".into(), value: 2000, scale: 1 },
    Reading { source: "dbt".into(), quantity: "depth_mm".into(), value: 30000, scale: 1 },
]).unwrap();
assert!(matches!(kept, Kept::Disagree { spread: 28000, .. }));
```

`keep(readings)` sees only the slice the caller passed.

## Success

- Identical values return `Kept::Agree` with that value and every source name, in input order.
- Differing values return `Kept::Disagree` with every reading, in input order, and `spread = max - min`.
- 2000 and 30000 stay `Disagree` with spread 28000 and both values present.

## Failure

| `KeepError` | Meaning |
|---|---|
| `Empty` | the slice is empty |
| `MixedQuantity` | two readings name different quantities |
| `MixedScale` | two readings use different scales |
| `DuplicateSource` | the same source name appears twice |
| `SpreadOverflow` | `max - min` does not fit in `i64` |

## Invariants

- Agreement requires every value to be identical.
- Disagreement keeps both values. It does not publish 16000 from 2000 and 30000.
- Quantity and scale must match across the slice.
- A missing source is omitted by the caller. `keep` has no argument for an absent source, so it cannot invent that source as zero. One supplied reading of 2000 stays 2000 from that source.

## Out of scope

Sensor I/O, unit conversion, blending, median, winner selection, and filling a missing source. The caller decides which readings exist.

## Does not prove

A passing test is not a proof, a safety claim, or a rate. Agreement does not prove the sensors are correct. Disagreement does not prove which reading is true. Keeping both values does not prove a later caller will refuse to blend them.
