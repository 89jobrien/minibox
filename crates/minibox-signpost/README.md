# minibox-signpost

macOS `os_signpost` instrumentation for minibox. Internal workspace crate (`publish = false`).

Signposts are named intervals shown in the Points of Interest track of Instruments, recorded by
`cargo xtask profile native`. They attribute time to named operations (for example container
boot) rather than to sampled stacks.

## Usage

```rust
let _span = minibox_signpost::span(c"container.create");
// ... work ...
```

The interval closes when the guard drops. Bind the guard (`let _span = ...`); `let _ = ...` drops
it immediately.

| API           | Purpose                                                 |
| ------------- | ------------------------------------------------------- |
| `span(name)`  | Open an interval; closes when the returned `Span` drops |
| `Span::end`   | Close the interval early                                |
| `event(name)` | Emit a single point-in-time marker                      |

## Constraints

- Do not hold a `Span` across an `.await`; the guard must drop on the thread that created it.
- Names must be `c"..."` literals (static storage duration).

## Features

| Feature           | Effect                                                                                |
| ----------------- | ------------------------------------------------------------------------------------- |
| `macos-signposts` | Emit real `os_signpost` records on macOS. Off by default: it needs a Swift toolchain. |

With the feature off, or on non-macOS targets, `Span` is zero-sized and every call compiles away.

## Architecture role

Kept separate from `minibox-core`, which must have zero OS dependencies. `minibox` and `macbox`
depend on this crate. See the "Signpost markers" section of `docs/core/XTASK_CLI.mbx.md` for
capture caveats.
