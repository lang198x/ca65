# lang198x-ca65

[![CI](https://github.com/lang198x/ca65/actions/workflows/ci.yml/badge.svg)](https://github.com/lang198x/ca65/actions/workflows/ci.yml)

The ca65 assembler family for [Lang198x](https://github.com/lang198x): one
lossless parser for ca65, the macro assembler of the
[cc65](https://cc65.github.io/) suite, with its CPU modes as a profile axis,
lowering to `asm198x-ir` for the Asm198x back end.

Status: building. The crate has the lexer, the parser, preprocessing
(conditionals, macros, repeats, defines, token functions and includes),
lowering to `asm198x-ir` behind the `ir` feature, and a formatter that only
moves spaces. It models all 14 of ca65's CPUs, from the 6502 to the 65816,
HuC6280, 45GS02, M740 and SWEET16, as modes of one profile. The expander
follows `.setcpu`, `.pushcpu` and `.popcpu` as it reads. Every `.feature`
can be turned on. Two of them, `org_per_seg` and `merge_scopes`, change
layout, so the crate records them on each line for Asm198x to apply. Asm198x
assembles and formats ca65 source through this crate. A few commands ca65 accepts are not lowered yet, and are reported as
unsupported. The plans are
[`ca65-front-end.md`](https://github.com/lang198x/lang198x/blob/main/docs/plans/ca65-front-end.md)
and [`ca65-cpu-modes.md`](https://github.com/lang198x/lang198x/blob/main/docs/plans/ca65-cpu-modes.md)
in the Lang198x hub. The reference is ca65 V2.19 at cc65 commit `8d86ca7`.

## Licence

GPL-2.0-or-later. See [`LICENSE`](LICENSE).
