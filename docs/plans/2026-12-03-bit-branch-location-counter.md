# Match the location counter in ca65 bit branches

1. Compare the two pinned opcode suites from Asm198x #718 using native
   ca65 and ld65 V2.19. Isolate differences in operands containing the
   location counter and compare labels and constants as controls.
2. In lower/instruction.rs and lower/expr.rs, apply the offsets where
   ca65 parses operands after it has emitted part of a bit branch.
   Lowering warns where this changes the meaning of the location counter.
3. Check nested expressions, both M740 operand forms, forward labels and
   multiplication. Run the workspace suite, formatting and Clippy.
