# disagree-keep

Keep every integer reading of one named quantity. When the values differ, return the disagreement and the spread. Do not publish a mean, a median, or a chosen winner.

Two depth sounders that read 2000 mm and 30000 mm stay 2000 and 30000. A blended 16000 mm is a depth no sounder reported.

```rust
use disagree_keep::{keep, Kept, Reading};

let kept = keep(&[
    Reading { source: "dpt".into(), quantity: "depth_mm".into(), value: 2000, scale: 1 },
    Reading { source: "dbt".into(), quantity: "depth_mm".into(), value: 30000, scale: 1 },
]).unwrap();
assert!(matches!(kept, Kept::Disagree { spread: 28000, .. }));
```
