- **COP, the M740 and `scrcode` now give ca65 V2.19's bytes,** under
  198x's decision to copy the reference, bugs included. A bare `cop` is
  `$02`. On the M740, `INC A` and `DEC A` are `$1A` and `$3A`, `LDM` lays
  the address first, and a bit branch on A lands a byte early, as ca65
  writes them, each with a warning. `FST` and `SLW` are `$E2` and `$C2`.
  The `cbm`, `apple2` and `atari` packages define `scrcode` as cc65's own
  do, so `scrcode 1+1` in `cbm` writes `$02`.
