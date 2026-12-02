- **`.exitmacro` inside a `.repeat` now does what ca65 V2.19 does.** The
  repeat runs to its end, every line of every round, and only then does the
  macro end, skipping its lines after the repeat. Before, both were left at
  once, as ca65's manual describes but ca65 does not do. This follows 198x's
  decision to copy the reference, bugs included.
