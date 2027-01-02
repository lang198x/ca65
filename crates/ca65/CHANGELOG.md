# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.0.40](https://github.com/lang198x/ca65/compare/lang198x-ca65-v0.0.39...lang198x-ca65-v0.0.40) - 2027-01-02

### Fixed

- **`far` names can be declared on the 65816.** `.export`, `.import` and
  `.global` refused `name: far` on every CPU, with a message about the 6502.
  They now take it on the 65816, as ca65 V2.19 does, so a program can name code
  and data in another bank.
- **An address size is read the same way wherever it is written.** After
  `.segment`, `far` is now refused on a CPU with 16-bit addresses, and `dp` and
  `long` are refused everywhere, as ca65 refuses them.
- **`jml (address)` is read on the 65816.** ca65 takes it as another way to
  write `jml [address]`, the jump through a three-byte pointer.

## [0.0.39](https://github.com/lang198x/ca65/compare/lang198x-ca65-v0.0.38...lang198x-ca65-v0.0.39) - 2026-12-03

### Fixed

- Match the location counter in ca65 bit-branch operands and warn when ca65 reads it after emitting part of the instruction.

## [0.0.38](https://github.com/lang198x/ca65/compare/lang198x-ca65-v0.0.37...lang198x-ca65-v0.0.38) - 2026-12-03

### Fixed

- Match ca65's constant address sizes, SWEET16 SET operand checks, and 65816 near addresses. Preserve and warn about ca65's far indexed 45GS02 Q encodings.

## [0.0.37](https://github.com/lang198x/ca65/compare/lang198x-ca65-v0.0.36...lang198x-ca65-v0.0.37) - 2026-12-02

### Changed

- **`.exitmacro` inside a `.repeat` now does what ca65 V2.19 does.** The
  repeat runs to its end, every line of every round, and only then does the
  macro end, skipping its lines after the repeat. Before, both were left at
  once, as ca65's manual describes but ca65 does not do. This follows 198x's
  decision to copy the reference, bugs included.
- **COP, the M740 and `scrcode` now give ca65 V2.19's bytes,** under
  198x's decision to copy the reference, bugs included. A bare `cop` is
  `$02`. On the M740, `INC A` and `DEC A` are `$1A` and `$3A`, `LDM` lays
  the address first, and a bit branch on A lands a byte early, as ca65
  writes them, each with a warning. `FST` and `SLW` are `$E2` and `$C2`.
  The `cbm`, `apple2` and `atari` packages define `scrcode` as cc65's own
  do, so `scrcode 1+1` in `cbm` writes `$02`.

## [0.0.36](https://github.com/lang198x/ca65/compare/lang198x-ca65-v0.0.35...lang198x-ca65-v0.0.36) - 2026-11-30

The `ir` feature now lowers to `asm198x-ir` 0.1, its first release from its
own repository, [`asm198x/ir`](https://github.com/asm198x/ir). The contract is
unchanged from 0.0.78, so code using the `ir` feature needs only its own
`asm198x-ir` requirement moved to `0.1`. Mixing this release with an
`asm198x-ir` 0.0.x in one build gives two incompatible copies of its types,
which is why this is marked breaking. Without the `ir` feature, nothing
changes.

### Added

- *(ir)* [**breaking**] lower to asm198x-ir 0.1

## [0.0.35](https://github.com/lang198x/ca65/compare/lang198x-ca65-v0.0.34...lang198x-ca65-v0.0.35) - 2026-11-06

### Fixed

- treat a .mid start above 100 as 0, as ca65 does

## [0.0.34](https://github.com/lang198x/ca65/compare/lang198x-ca65-v0.0.33...lang198x-ca65-v0.0.34) - 2026-11-06

### Fixed

- format .sprintf as ca65 does, not as C does

## [0.0.33](https://github.com/lang198x/ca65/compare/lang198x-ca65-v0.0.32...lang198x-ca65-v0.0.33) - 2026-11-03

### Added

- read source as bytes, as ca65 does

## [0.0.32](https://github.com/lang198x/ca65/compare/lang198x-ca65-v0.0.31...lang198x-ca65-v0.0.32) - 2026-11-03

### Added

- lower the four meaning features and warn of addrsize

## [0.0.31](https://github.com/lang198x/ca65/compare/lang198x-ca65-v0.0.30...lang198x-ca65-v0.0.31) - 2026-11-03

### Added

- parse under the four parsing features

## [0.0.30](https://github.com/lang198x/ca65/compare/lang198x-ca65-v0.0.29...lang198x-ca65-v0.0.30) - 2026-11-03

### Added

- join lines under .linecont and c_comments

## [0.0.29](https://github.com/lang198x/ca65/compare/lang198x-ca65-v0.0.28...lang198x-ca65-v0.0.29) - 2026-11-03

### Added

- read strings and characters under four token features
- read names and numbers under five token features

## [0.0.28](https://github.com/lang198x/ca65/compare/lang198x-ca65-v0.0.27...lang198x-ca65-v0.0.28) - 2026-11-03

### Added

- read names under .case and .localchar

### Fixed

- gate the local-character re-export on the ir feature

## [0.0.27](https://github.com/lang198x/ca65/compare/lang198x-ca65-v0.0.26...lang198x-ca65-v0.0.27) - 2026-11-02

### Added

- lower a .proc's address size as the size of its name

## [0.0.26](https://github.com/lang198x/ca65/compare/lang198x-ca65-v0.0.25...lang198x-ca65-v0.0.26) - 2026-11-02

### Added

- lower ca65's .bank by asking the assembler

## [0.0.25](https://github.com/lang198x/ca65/compare/lang198x-ca65-v0.0.24...lang198x-ca65-v0.0.25) - 2026-11-02

### Fixed

- hand on a line's label first only for a function before .end
- read the rest of a labelled line without its label after .end
- count a token function's uses from where it sits on the line

## [0.0.24](https://github.com/lang198x/ca65/compare/lang198x-ca65-v0.0.23...lang198x-ca65-v0.0.24) - 2026-11-02

### Added

- ca65's macro packages, written for this crate
- accept .case on, ca65's default
- accept an absolute address size on .proc and .scope
- read the .dbg lines a C compiler writes
- lower .null, ca65's shorthand for the NULL segment

### Fixed

- run an .elseif's token functions only when its condition counts

## [0.0.23](https://github.com/lang198x/ca65/compare/lang198x-ca65-v0.0.22...lang198x-ca65-v0.0.23) - 2026-11-02

### Added

- leave what .sprintf converts out of the character map
- lower ca65's character map and .literal
- lower .addrsize, .cpu, .version, .time and BRK's signature

## [0.0.22](https://github.com/lang198x/ca65/compare/lang198x-ca65-v0.0.21...lang198x-ca65-v0.0.22) - 2026-11-01

### Added

- lower the M740 and SWEET 16

### Dependencies

- *(deps)* take isa198x 0.1.10

## [0.0.21](https://github.com/lang198x/ca65/compare/lang198x-ca65-v0.0.20...lang198x-ca65-v0.0.21) - 2026-11-01

### Added

- lower the 45GS02

### Dependencies

- *(deps)* take isa198x 0.1.9

## [0.0.20](https://github.com/lang198x/ca65/compare/lang198x-ca65-v0.0.19...lang198x-ca65-v0.0.20) - 2026-11-01

### Added

- lower the 6502DTV

### Dependencies

- *(deps)* take isa198x 0.1.8

## [0.0.19](https://github.com/lang198x/ca65/compare/lang198x-ca65-v0.0.18...lang198x-ca65-v0.0.19) - 2026-11-01

### Added

- lower the 65816, with its register widths
- lower the HuC6280
- lower the 6502X, 65SC02, 65C02, W65C02 and 65CE02
- put every ca65 CPU on the profile's axis

## [0.0.18](https://github.com/lang198x/ca65/compare/lang198x-ca65-v0.0.17...lang198x-ca65-v0.0.18) - 2026-10-31

### Added

- lay out ca65 source, moving only spaces

## [0.0.17](https://github.com/lang198x/ca65/compare/lang198x-ca65-v0.0.16...lang198x-ca65-v0.0.17) - 2026-10-31

### Fixed

- report a repeat counter's line where the body was written

## [0.0.16](https://github.com/lang198x/ca65/compare/lang198x-ca65-v0.0.15...lang198x-ca65-v0.0.16) - 2026-10-31

### Added

- read and lower the 4510 as ca65 V2.19 does
- tell the host where ca65 reports a problem on a line

### Fixed

- study sizes, alignment fill and .end as ca65 V2.19 does
- follow ca65 V2.19 on the gaps the walk's switch found

## [0.0.15](https://github.com/lang198x/ca65/compare/lang198x-ca65-v0.0.14...lang198x-ca65-v0.0.15) - 2026-10-28

### Fixed

- size operands as ca65's StudyExpr does

## [0.0.14](https://github.com/lang198x/ca65/compare/lang198x-ca65-v0.0.13...lang198x-ca65-v0.0.14) - 2026-10-28

### Added

- lower ca65's records

## [0.0.13](https://github.com/lang198x/ca65/compare/lang198x-ca65-v0.0.12...lang198x-ca65-v0.0.13) - 2026-10-27

### Added

- know the distance between two labels in one segment

## [0.0.12](https://github.com/lang198x/ca65/compare/lang198x-ca65-v0.0.11...lang198x-ca65-v0.0.12) - 2026-10-27

### Added

- lower the forms of `.dbg` a program writes by hand
- lower ca65's settings and constructor tables

## [0.0.11](https://github.com/lang198x/ca65/compare/lang198x-ca65-v0.0.10...lang198x-ca65-v0.0.11) - 2026-10-27

### Added

- say which macro call made a line

### Fixed

- follow ca65 V2.19 on `.end`, `.reloc`, `.asciiz` and bodies

## [0.0.10](https://github.com/lang198x/ca65/compare/lang198x-ca65-v0.0.9...lang198x-ca65-v0.0.10) - 2026-10-27

### Added

- report the file `.incbin` puts in place

## [0.0.9](https://github.com/lang198x/ca65/compare/lang198x-ca65-v0.0.8...lang198x-ca65-v0.0.9) - 2026-10-27

### Added

- lower ca65's messages and assertions

## [0.0.8](https://github.com/lang198x/ca65/compare/lang198x-ca65-v0.0.7...lang198x-ca65-v0.0.8) - 2026-10-27

### Added

- report the names a line declares to a linker

## [0.0.7](https://github.com/lang198x/ca65/compare/lang198x-ca65-v0.0.6...lang198x-ca65-v0.0.7) - 2026-10-27

### Added

- give ca65's remaining functions of tokens and symbols

## [0.0.6](https://github.com/lang198x/ca65/compare/lang198x-ca65-v0.0.5...lang198x-ca65-v0.0.6) - 2026-10-27

### Added

- report ca65 segment changes to the assembler

## [0.0.5](https://github.com/lang198x/ca65/compare/lang198x-ca65-v0.0.4...lang198x-ca65-v0.0.5) - 2026-10-27

### Added

- keep the bytes of a made string its text cannot hold
- parse each expansion from the tokens it was made of

### Fixed

- join a mid-line .endrepeat's line to the next, as ca65 does

## [0.0.4](https://github.com/lang198x/ca65/compare/lang198x-ca65-v0.0.3...lang198x-ca65-v0.0.4) - 2026-10-27

### Added

- [**breaking**] report ca65 scopes and lower .sizeof

## [0.0.3](https://github.com/lang198x/ca65/compare/lang198x-ca65-v0.0.2...lang198x-ca65-v0.0.3) - 2026-10-27

### Added

- locate a ca65 line in the files a person wrote
- lower whole ca65 lines to asm198x-ir
- lower ca65 expressions and instructions to asm198x-ir

### Fixed

- give ca65 lines the meaning Asm198x's verdicts recorded

## [0.0.2](https://github.com/lang198x/ca65/compare/lang198x-ca65-v0.0.1...lang198x-ca65-v0.0.2) - 2026-10-27

### Added

- read ca65 includes and macro packages in the expander
- run ca65 token functions in the expander
- expand ca65 define-style macros in the expander
- run ca65 repeats in the expander
- run ca65 macros in the expander
- run ca65 conditionals in an expander
- add typed views over the ca65 tree
- read each ca65 control command in its own shape
- parse ca65 lines, labels, instructions and expressions
