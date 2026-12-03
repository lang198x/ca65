# Match seven ca65 operand verdicts

1. Replay Asm198x #1160 against ca65 V2.19 at cc65 8d86ca7 and its linker.
   Probe nearby values, forced address sizes, and forward symbols.
2. Change lower/expr.rs so `.addrsize` reports the native constant width.
   In lower/instruction.rs, check both SWEET16 SET operands and preserve the
   known 65816 near-address rule without affecting forward symbols.
3. In lower/instruction.rs and lower/line.rs, record the 45GS02 Q instruction
   encoding and warn on the lowered line where ca65 writes the wrong opcode.
4. Run the frontend's all-feature tests and coverage, then replay the seven
   cases through Asm198x with a local development override of the crate.
