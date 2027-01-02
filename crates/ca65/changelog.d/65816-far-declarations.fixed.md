- **`far` names can be declared on the 65816.** `.export`, `.import` and
  `.global` refused `name: far` on every CPU, with a message about the 6502.
  They now take it on the 65816, as ca65 V2.19 does, so a program can name code
  and data in another bank.
- **An address size is read the same way wherever it is written.** After
  `.segment`, `far` is now refused on a CPU with 16-bit addresses, and `dp` and
  `long` are refused everywhere, as ca65 refuses them.
