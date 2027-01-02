//! Instructions, lowered to the form ca65 chooses.
//!
//! ca65 chooses between a zero-page form and an absolute one by the
//! operand's address size (see [`Size`]), and `z:`, `a:` and `f:` before the
//! operand force one. A form the CPU lacks is ca65's "Illegal addressing
//! mode". Range checks, such as a zero-page operand above `$FF`, are left to
//! the back end, which has the final values.

use asm198x_ir::{BinOp, Expr as Ir, Operation, Piece};
use isa198x::InstructionSet;
use lang198x_syntax::{Diagnostic, SyntaxToken, TextRange};

use super::expr::{self, invalid};
use super::{Known, Size, Value};
use crate::ast::{Instruction, Literal, Operand, View};
use crate::{Cpu, Feature, Mode, Profile, kinds};

/// Lowers `instruction` as ca65 V2.19 assembles it under `profile`.
///
/// ```
/// use asm198x_ir::{Expr, Operation};
/// use lang198x_ca65::ast::{SourceFile, Statement, View};
/// use lang198x_ca65::lower::{self, Known, Value};
/// use lang198x_ca65::{Profile, parse};
///
/// struct Nothing;
///
/// impl Known for Nothing {
///     fn name(&self, _: &str) -> Value {
///         Value::Unknown
///     }
///     fn pc(&self) -> Value {
///         Value::Unknown
///     }
/// }
///
/// let parse = parse("lda later,x\n", Profile::CA65_2_19_6502)?;
/// let line = SourceFile::cast(parse.tree().root()).unwrap().lines().next().unwrap();
/// let Some(Statement::Instruction(instruction)) = line.statement() else { panic!() };
/// let op = lower::instruction(&instruction, Profile::CA65_2_19_6502, &Nothing).expect("lowers");
/// let Operation::Instruction { mnemonic, mode, operands } = op else { panic!() };
/// assert_eq!((mnemonic.as_str(), mode), ("LDA", "absolute,x"));
/// assert_eq!(operands, [Expr::Sym("later".to_owned())]);
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
///
/// # Errors
///
/// A diagnostic, with its range in the instruction's tree, if ca65 refuses
/// the instruction.
pub fn instruction(
    instruction: &Instruction,
    profile: Profile,
    known: &dyn Known,
) -> Result<Operation, Diagnostic> {
    let range = instruction.syntax().text_range();
    let written = instruction
        .mnemonic()
        .map(|t| t.text().to_ascii_uppercase())
        .ok_or_else(|| invalid(range, "expected a mnemonic"))?;
    let cpu = Mode::of(profile).cpu();
    // ca65's tables spell some instructions twice: `INA` and `DEA` are
    // `INC` and `DEC` of the accumulator, and on the 65CE02 family `PHD` is
    // `PHW`.
    if cpu == Cpu::Sweet16 {
        return sweet16(instruction, &written, range, known);
    }
    // ca65's M740 table has two clock instructions of older 740 parts that
    // the 740 family manuals do not describe, so Isa198x has no form for
    // them. ca65 writes `FST` as `$E2` and `SLW` as `$C2`, which is copied.
    if cpu == Cpu::M740 && matches!(written.as_str(), "FST" | "SLW") {
        if instruction.operands().next().is_some() {
            return Err(invalid(range, "Illegal addressing mode"));
        }
        let code = if written == "FST" { 0xE2 } else { 0xC2 };
        return Ok(Operation::Bytes(vec![Ir::Num(code)]));
    }
    let mnemonic = match (cpu, written.as_str()) {
        (Cpu::Csg65ce02 | Cpu::Csg4510 | Cpu::Mega45gs02, "PHD") => "PHW".to_owned(),
        // ca65's 65CE02 table spells `NOP` as `EOM` too.
        (Cpu::Csg65ce02, "EOM") => "NOP".to_owned(),
        // ca65 and Isa198x name three of the 6502's undocumented
        // instructions differently.
        (Cpu::Nmos6502X | Cpu::Dtv6502, "ALR") => "ASR".to_owned(),
        (Cpu::Nmos6502X | Cpu::Dtv6502, "AXS") => "SBX".to_owned(),
        (Cpu::Nmos6502X | Cpu::Dtv6502, "LAX") if operands_immediate(instruction) => {
            "LXA".to_owned()
        }
        // ca65's M740 table spells `CLBn zz` as `RMBn zz` too.
        (Cpu::M740, rmb) if rmb.starts_with("RMB") => format!("CLB{}", &rmb[3..]),
        (_, "INA") if cpu.is_mnemonic("INA") => "INC".to_owned(),
        (_, "DEA") if cpu.is_mnemonic("DEA") => "DEC".to_owned(),
        _ => written.clone(),
    };
    // With `long_jsr_jmp_rts`, the 65816's `JSR` and `JMP` take a long
    // address, as `JSL` and `JML` do, and under `.smart` an `RTS` in a far
    // scope is `RTL`.
    let long_calls = cpu == Cpu::Wdc65816 && known.has_feature(Feature::LongJsrJmpRts);
    let mnemonic = if long_calls && mnemonic == "RTS" && known.smart() && known.in_far_scope() {
        "RTL".to_owned()
    } else {
        mnemonic
    };
    let find = |mode: &str| {
        if long_calls && mnemonic == "JSR" && mode == "long" {
            form(cpu, "JSL", mode)
        } else {
            form(cpu, &mnemonic, mode)
        }
    };
    let has = |mode: &str| find(mode).is_some();
    let illegal = || {
        invalid(
            range,
            "this addressing mode is not one this instruction has",
        )
    };
    let operands: Vec<Operand> = instruction.operands().collect();
    if has("zeropage,relative") || has("accumulator,relative") {
        return bit_branch(cpu, &mnemonic, &operands, &has, range, known);
    }
    if cpu == Cpu::M740 && mnemonic == "LDM" {
        return load_memory(&operands, range, known);
    }
    // ca65's M740 table gives `INC A` and `DEC A` the 65C02's codes, `$1A`
    // and `$3A`, where the 740 family manual has them the other way round.
    // ca65 is copied, with a warning.
    if cpu == Cpu::M740
        && matches!(mnemonic.as_str(), "INC" | "DEC")
        && (operands.is_empty()
            || matches!(operands.as_slice(), [only] if only.accumulator().is_some()))
    {
        let code = if mnemonic == "INC" { 0x1A } else { 0x3A };
        return Ok(Operation::Bytes(vec![Ir::Num(code)]));
    }
    if has("block") {
        return block_transfer(&mnemonic, &operands, range, known);
    }
    if has("immediate,zeropage") {
        return test(&mnemonic, &operands, range, known);
    }
    // `BRK` pushes its address plus two, so the processor skips the byte
    // after it, which is conventionally a signature for the handler. ca65
    // writes one after `BRK $nn` or `BRK #$nn` on every CPU but the M740 and
    // the 45GS02. Isa198x keeps one form per opcode in the 6502's set, so the
    // signature is written as a byte after the opcode.
    if mnemonic == "BRK" && !operands.is_empty() {
        if matches!(cpu, Cpu::M740 | Cpu::Mega45gs02) {
            return Err(illegal());
        }
        return match signature(&mnemonic, &operands, range, known)? {
            Operation::Instruction { mut operands, .. } if operands.len() == 1 => {
                Ok(Operation::Bytes(vec![Ir::Num(0x00), operands.remove(0)]))
            }
            _ => Err(illegal()),
        };
    }
    if has("block-move") {
        return block_move(&mnemonic, &operands, range, known);
    }
    // The 65816's `COP` and `WDM` take a signature byte, written as an
    // immediate or as a zero-page address.
    if has("signature") {
        return signature(&mnemonic, &operands, range, known);
    }
    // The HuC6280's `TAMn` and `TMAn` are `TAM` and `TMA` with bit `n` set.
    if cpu == Cpu::HuC6280
        && let Some((name, bit)) = mapping_register(&mnemonic)
    {
        if let Some(extra) = operands.first() {
            return Err(invalid(
                extra.syntax().text_range(),
                "expected the end of the line",
            ));
        }
        return Ok(Operation::Instruction {
            mnemonic: name.to_owned(),
            mode: "immediate",
            operands: vec![Ir::Num(1 << bit)],
        });
    }
    let operand = match operands.as_slice() {
        [] => None,
        [operand] => Some(operand),
        // `(address), name` on an instruction that is not a bit branch is
        // an indirect address with a bad register.
        [first, extra, ..] => {
            let message = if first.indirect().is_some() {
                "expected `y`"
            } else {
                "expected the end of the line"
            };
            return Err(invalid(extra.syntax().text_range(), message));
        }
    };
    if cpu == Cpu::Mega45gs02
        && let Some(operand) = operand
        && let Some(operation) = quad_far_indexed(&mnemonic, operand, known)?
    {
        return Ok(operation);
    }
    let (mode, value) = match operand {
        None if mnemonic != written && matches!(written.as_str(), "INA" | "DEA") => {
            ("accumulator", None)
        }
        Some(_) if mnemonic != written && matches!(written.as_str(), "INA" | "DEA") => {
            return Err(illegal());
        }
        None => {
            let mode = ["implied", "accumulator"]
                .into_iter()
                .find(|mode| has(mode))
                .ok_or_else(illegal)?;
            (mode, None)
        }
        Some(operand) => choose(operand, &has, Reading::of(cpu, &mnemonic), known)
            .map_err(|e| e.unwrap_or_else(illegal))?,
    };
    // The M740's special-page `JSR`, `$22 nn`, calls `$FFnn`. ca65 takes it
    // for any target known now to be on that page, `a:` or not.
    let (mode, value) = match (cpu, mnemonic.as_str(), mode, value) {
        (Cpu::M740, "JSR", "absolute", Some(target))
            if expr::constant(&target, known).is_some_and(|v| (0xFF00..=0xFFFF).contains(&v)) =>
        {
            let low = Ir::Bin(BinOp::And, Box::new(target), Box::new(Ir::Num(0xFF)));
            ("special-page", Some(low))
        }
        (_, _, mode, value) => (mode, value),
    };
    let mode = match (cpu, mode) {
        // `PHW #value` pushes a word.
        (Cpu::Csg65ce02 | Cpu::Csg4510 | Cpu::Mega45gs02, "immediate") if has("immediate16") => {
            "immediate16"
        }
        // On the 65816, an immediate is as wide as its register.
        (Cpu::Wdc65816, "immediate") if has("immediate16") => {
            let widths = known.widths();
            let bits = if matches!(mnemonic.as_str(), "LDX" | "LDY" | "CPX" | "CPY") {
                widths.index()
            } else {
                widths.accumulator()
            };
            if bits == 16 {
                "immediate16"
            } else {
                "immediate"
            }
        }
        _ => mode,
    };
    // ca65 V2.19 gives the 65816's `JMP` a long form only with the
    // `long_jsr_jmp_rts` feature; `JML` is the long jump.
    if cpu == Cpu::Wdc65816 && mnemonic == "JMP" && mode == "long" && !long_calls {
        return Err(illegal());
    }
    let form = find(mode).ok_or_else(illegal)?;
    let mnemonic = if mnemonic == "JSR" && form.mode == "long" {
        "JSL".to_owned()
    } else {
        mnemonic
    };
    // With `force_range`, ca65 keeps an immediate to the bytes it takes,
    // where it would otherwise refuse one too big.
    let value =
        match (form.mode, value) {
            ("immediate", Some(value)) if known.has_feature(Feature::ForceRange) => {
                Some(Ir::Lo(Box::new(value)))
            }
            ("immediate16", Some(value)) if known.has_feature(Feature::ForceRange) => Some(
                Ir::Bin(BinOp::And, Box::new(value), Box::new(Ir::Num(0xFFFF))),
            ),
            (_, value) => value,
        };
    // EmitCode reduces known 65816 near addresses to their low word.
    // A forward symbol is checked by the linker using its eventual value.
    let value = match value {
        Some(value)
            if cpu == Cpu::Wdc65816
                && matches!(
                    form.mode,
                    "absolute" | "absolute,x" | "absolute,y" | "(absolute,x)"
                ) =>
        {
            Some(match expr::plain(&value, known) {
                Some(near) if near < 0 => Ir::Num(near & 0xFFFF),
                _ => value,
            })
        }
        value => value,
    };
    // ca65 lets `TMA` read one mapping register at a time, so its value
    // must have one bit set, or none. A value not known yet is left alone.
    if cpu == Cpu::HuC6280
        && mnemonic == "TMA"
        && let Some(value) = value.as_ref().and_then(|v| expr::constant(v, known))
        && value & value.wrapping_sub(1) != 0
    {
        return Err(invalid(range, "Argument of TMA must be a power of two"));
    }
    // A 65CE02 long branch counts from its opcode plus two, where the
    // shared encoder counts from the end of the instruction, as the
    // 65816's do; the target carries the difference. ACME does the same.
    let value = match (form.mode, value) {
        ("relative16", Some(target)) if cpu != Cpu::Wdc65816 => {
            Some(Ir::Bin(BinOp::Add, Box::new(target), Box::new(Ir::Num(1))))
        }
        (_, value) => value,
    };
    Ok(Operation::Instruction {
        mnemonic,
        mode: form.mode,
        operands: value.into_iter().collect(),
    })
}

/// ca65 accepts a far indexed address on six 45GS02 Q instructions.
/// Its address-mode table has a zero entry for that form, so it writes the
/// base opcode by itself, then the three-byte address. The ISA omits that
/// invalid form, but the lowered instruction preserves the tool's bytes.
fn quad_far_indexed(
    mnemonic: &str,
    operand: &Operand,
    known: &dyn Known,
) -> Result<Option<Operation>, Diagnostic> {
    let base = match mnemonic {
        "ASLQ" => 0x00,
        "DEQ" => 0xC0,
        "INQ" => 0xE0,
        "LSRQ" => 0x40,
        "ROLQ" => 0x20,
        "RORQ" => 0x60,
        _ => return Ok(None),
    };
    if operand.indirect().is_some()
        || !register(operand.index().and_then(|i| i.register())).is_some_and(|index| index == "x")
    {
        return Ok(None);
    }
    let Some(value) = operand.expr() else {
        return Ok(None);
    };
    let value = expr::expression(&value, known)?;
    let forced = operand
        .address_size()
        .map(|token| token.text().trim_end_matches(':').to_ascii_lowercase());
    if !match forced.as_deref() {
        Some("f") => true,
        None => expr::size(&value, known) == Size::Far,
        _ => false,
    } {
        return Ok(None);
    }
    Ok(Some(Operation::ComputedInstruction(vec![
        Piece::Lit(0x42),
        Piece::Lit(0x42),
        Piece::Lit(base),
        Piece::Packed {
            expr: value,
            bytes: 3,
            scale: 1,
            min: 0,
            max: 0xFF_FFFF,
            mask: 0xFF_FFFF,
            or_bits: 0,
            what: "far indexed address",
        },
    ])))
}

/// Whether `instruction`'s operand is an immediate value.
fn operands_immediate(instruction: &Instruction) -> bool {
    instruction
        .operands()
        .next()
        .is_some_and(|operand| operand.immediate().is_some())
}

/// The instruction sets `cpu` assembles: the 6502's, and the extension
/// over it the CPU adds, if any. A lowered instruction's mode names a form
/// in one of them, the extension's first.
#[must_use]
pub fn sets(cpu: Cpu) -> (&'static InstructionSet, Option<&'static InstructionSet>) {
    let extension = match cpu {
        Cpu::Nmos6502X => Some(&isa198x::nmos6502_undocumented::SET),
        // ca65 gives the DTV `ANC`, which ACME does not; Isa198x records both.
        Cpu::Dtv6502 => Some(&isa198x::c64dtv2::CA65_SET),
        Cpu::Mos65sc02 => Some(&isa198x::mos65c02::SET),
        Cpu::Mos65c02 => Some(&isa198x::mos65c02::ROCKWELL_SET),
        Cpu::Wdc65c02 => Some(&isa198x::mos65c02::WDC_SET),
        Cpu::Csg65ce02 => Some(&isa198x::csg65ce02::SET),
        Cpu::Csg4510 => Some(&isa198x::csg65ce02::CSG4502_SET),
        Cpu::HuC6280 => Some(&isa198x::huc6280::SET),
        Cpu::Wdc65816 => Some(&isa198x::mos65816::SET),
        Cpu::Mega45gs02 => Some(&isa198x::mega45gs02::SET),
        Cpu::M740 => Some(&isa198x::m740::SET),
        // SWEET 16 is a set of its own, not a 6502 extension.
        Cpu::Sweet16 => return (&isa198x::sweet16::SET, None),
        _ => None,
    };
    (&isa198x::mos6502::SET, extension)
}

/// `mnemonic`'s form in `mode` on `cpu`: the extension's, if it has one, or
/// the 6502's.
fn form(cpu: Cpu, mnemonic: &str, mode: &str) -> Option<&'static isa198x::Form> {
    let (base, extension) = sets(cpu);
    extension
        .and_then(|set| set.find_form(mnemonic, mode))
        .or_else(|| base.find_form(mnemonic, mode))
}

/// `TAMn` or `TMAn`: the instruction it spells, and the bit `n`.
fn mapping_register(mnemonic: &str) -> Option<(&'static str, u32)> {
    let (name, bit) = match mnemonic.get(..3)? {
        "TAM" => ("TAM", mnemonic.get(3..)?),
        "TMA" => ("TMA", mnemonic.get(3..)?),
        _ => return None,
    };
    match bit.as_bytes() {
        [digit @ b'0'..=b'7'] => Some((name, u32::from(digit - b'0'))),
        _ => None,
    }
}

/// A HuC6280 block transfer, such as `TII source, destination, length`,
/// as ca65's `PutBlockTransfer` reads it: three values, each a word.
fn block_transfer(
    mnemonic: &str,
    operands: &[Operand],
    range: TextRange,
    known: &dyn Known,
) -> Result<Operation, Diagnostic> {
    let [source, destination, length] = operands else {
        let message = if operands.len() > 3 {
            "expected the end of the line"
        } else {
            "expected `,`"
        };
        let at = operands.get(3).map_or(range, |o| o.syntax().text_range());
        return Err(invalid(at, message));
    };
    Ok(Operation::Instruction {
        mnemonic: mnemonic.to_owned(),
        mode: "block",
        operands: vec![
            plain(source, known)?,
            plain(destination, known)?,
            plain(length, known)?,
        ],
    })
}

/// The HuC6280's `TST #mask, address`, as ca65's `PutTST` reads it: an
/// immediate value, then an address read as any other instruction's is.
fn test(
    mnemonic: &str,
    operands: &[Operand],
    range: TextRange,
    known: &dyn Known,
) -> Result<Operation, Diagnostic> {
    let illegal = |range| {
        invalid(
            range,
            "this addressing mode is not one this instruction has",
        )
    };
    let Some((first, rest)) = operands.split_first() else {
        return Err(illegal(range));
    };
    let mask = first
        .immediate()
        .filter(|_| first.address_size().is_none())
        .and_then(|immediate| immediate.expr())
        .ok_or_else(|| illegal(first.syntax().text_range()))?;
    let mask = expr::expression(&mask, known)?;
    let address = match rest {
        [address] => address,
        [] => return Err(invalid(range, "expected `,`")),
        [_, extra, ..] => {
            return Err(invalid(
                extra.syntax().text_range(),
                "expected the end of the line",
            ));
        }
    };
    let form = |mode: &str| form(Cpu::HuC6280, mnemonic, &format!("immediate,{mode}"));
    let has = |mode: &str| form(mode).is_some();
    let address_range = address.syntax().text_range();
    let (mode, value) = choose(address, &has, Reading::default(), known)
        .map_err(|e| e.unwrap_or_else(|| illegal(address_range)))?;
    let form = form(mode).ok_or_else(|| illegal(address_range))?;
    Ok(Operation::Instruction {
        mnemonic: mnemonic.to_owned(),
        mode: form.mode,
        operands: [Some(mask), value].into_iter().flatten().collect(),
    })
}

/// The 65816's block moves, `MVN` and `MVP`, as ca65's `PutBlockMove`
/// reads them: a source and a destination, each a bank byte written as an
/// immediate, or an address whose bank byte is taken. They are laid down
/// destination first.
fn block_move(
    mnemonic: &str,
    operands: &[Operand],
    range: TextRange,
    known: &dyn Known,
) -> Result<Operation, Diagnostic> {
    let [source, destination] = operands else {
        let (at, message) = match operands.get(2) {
            Some(extra) => (extra.syntax().text_range(), "expected the end of the line"),
            None => (range, "expected `,`"),
        };
        return Err(invalid(at, message));
    };
    let bank = |operand: &Operand| match operand.immediate() {
        Some(immediate) if operand.address_size().is_none() => {
            let value = immediate
                .expr()
                .ok_or_else(|| invalid(range, "expected a value"))?;
            expr::expression(&value, known)
        }
        Some(_) => Err(invalid(
            operand.syntax().text_range(),
            "this addressing mode is not one this instruction has",
        )),
        None => plain(operand, known).map(|value| Ir::Bank(Box::new(value))),
    };
    Ok(Operation::Instruction {
        mnemonic: mnemonic.to_owned(),
        mode: "block-move",
        operands: vec![bank(destination)?, bank(source)?],
    })
}

/// The 65816's `COP` or `WDM` with its signature byte, written as an
/// immediate or a zero-page address. ca65 also takes `COP` with none, as
/// one byte, which is copied, with a warning.
fn signature(
    mnemonic: &str,
    operands: &[Operand],
    range: TextRange,
    known: &dyn Known,
) -> Result<Operation, Diagnostic> {
    let illegal = |range| {
        invalid(
            range,
            "this addressing mode is not one this instruction has",
        )
    };
    let operand = match operands {
        [operand] => operand,
        // ca65 writes a lone `$02` for `COP`, though the 65816 reads the
        // byte after it as the signature whatever it is, so a `COP` without
        // one runs into the next instruction. That is copied.
        [] if mnemonic == "COP" => return Ok(Operation::Bytes(vec![Ir::Num(0x02)])),
        [] => return Err(illegal(range)),
        [_, extra, ..] => {
            return Err(invalid(
                extra.syntax().text_range(),
                "expected the end of the line",
            ));
        }
    };
    let value = match operand.immediate() {
        Some(immediate) if operand.address_size().is_none() => immediate
            .expr()
            .ok_or_else(|| invalid(range, "expected a value"))?,
        Some(_) => return Err(illegal(operand.syntax().text_range())),
        None => {
            let lowered = plain(operand, known)?;
            if operand.indirect().is_some() || expr::size(&lowered, known) != Size::Zero {
                return Err(illegal(operand.syntax().text_range()));
            }
            return Ok(Operation::Instruction {
                mnemonic: mnemonic.to_owned(),
                mode: "signature",
                operands: vec![lowered],
            });
        }
    };
    Ok(Operation::Instruction {
        mnemonic: mnemonic.to_owned(),
        mode: "signature",
        operands: vec![expr::expression(&value, known)?],
    })
}

/// A value written as ca65's `Expression` reads it, where `(1)` is a value
/// in parentheses, not an indirect address, and nothing else is allowed.
fn plain(operand: &Operand, known: &dyn Known) -> Result<Ir, Diagnostic> {
    let written = match operand.indirect() {
        Some(indirect)
            if indirect.inner_register().is_none()
                && indirect.outer_register().is_none()
                && operand.address_size().is_none() =>
        {
            indirect.expr()
        }
        _ if operand.address_size().is_none()
            && operand.index().is_none()
            && operand.immediate().is_none() =>
        {
            operand.expr()
        }
        _ => None,
    };
    let written = written.ok_or_else(|| {
        invalid(
            operand.syntax().text_range(),
            "this addressing mode is not one this instruction has",
        )
    })?;
    expr::expression(&written, known)
}

/// A Rockwell bit branch, `BBRn zp, target` or `BBSn zp, target`, as ca65's
/// `PutBitBranch` reads it: two values, each an expression.
fn bit_branch(
    cpu: Cpu,
    mnemonic: &str,
    operands: &[Operand],
    has: &dyn Fn(&str) -> bool,
    range: TextRange,
    known: &dyn Known,
) -> Result<Operation, Diagnostic> {
    let [tested, target] = operands else {
        return Err(invalid(range, "expected `,`"));
    };
    let value = |operand: &Operand| plain(operand, known);
    // The M740 tests a bit of A, too: `BBSn a, target`.
    if tested.accumulator().is_some() {
        if !has("accumulator,relative") {
            return Err(invalid(
                tested.syntax().text_range(),
                "this addressing mode is not one this instruction has",
            ));
        }
        // ca65 counts the displacement from the byte after a three-byte
        // instruction, though this one is two bytes, so its branch lands a
        // byte early: `bbs0 a, 5` at 0 is `03 02`. That is copied.
        let target = expr::offset_pc(&value(target)?, 1);
        let early = Ir::Bin(BinOp::Sub, Box::new(target), Box::new(Ir::Num(1)));
        return Ok(Operation::Instruction {
            mnemonic: mnemonic.to_owned(),
            mode: "accumulator,relative",
            operands: vec![early],
        });
    }
    if !has("zeropage,relative") {
        return Err(invalid(
            tested.syntax().text_range(),
            "this addressing mode is not one this instruction has",
        ));
    }
    Ok(Operation::Instruction {
        mnemonic: mnemonic.to_owned(),
        mode: "zeropage,relative",
        // PutBitBranch emits the opcode before reading the zero-page
        // operand, and that byte before reading the target. The M740's
        // GetEA reads the first operand before emitting either byte.
        operands: vec![
            if cpu == Cpu::M740 {
                value(tested)?
            } else {
                expr::offset_pc(&value(tested)?, 1)
            },
            expr::offset_pc(&value(target)?, 2),
        ],
    })
}

/// A SWEET 16 instruction, as ca65's `GetSweet16EA` reads its operand:
///
/// - nothing, for `RTN`, `BK` and `RS`;
/// - `@Rn` or `@n`, a register used as a pointer;
/// - `Rn`, or `Rn, constant` for `SET`;
/// - a value: a branch target, or, if it is a constant from 0 to 15 known
///   now, a register number too, and `n, constant` for `SET`.
fn sweet16(
    instruction: &Instruction,
    mnemonic: &str,
    range: TextRange,
    known: &dyn Known,
) -> Result<Operation, Diagnostic> {
    let illegal = || invalid(range, "Illegal addressing mode");
    let has = |mode: &str| form(Cpu::Sweet16, mnemonic, mode).is_some();
    let done = |mode: String, operands: Vec<Ir>| {
        let form = form(Cpu::Sweet16, mnemonic, &mode).ok_or_else(illegal)?;
        Ok(Operation::Instruction {
            mnemonic: mnemonic.to_owned(),
            mode: form.mode,
            operands,
        })
    };
    // The register a token or a constant names, if it names one.
    let numbered = |token: Option<SyntaxToken>| {
        token.and_then(|t| {
            t.text()[1..]
                .parse::<i64>()
                .ok()
                .filter(|n| (0..=15).contains(n))
        })
    };
    let register_number = |operand: &Operand| -> Result<Option<i64>, Diagnostic> {
        if let Some(number) = numbered(operand.register()) {
            return Ok(Some(number));
        }
        let Some(value) = operand.expr() else {
            return Ok(None);
        };
        let value = expr::expression(&value, known)?;
        Ok(expr::constant(&value, known).filter(|n| (0..=15).contains(n)))
    };
    let operands: Vec<Operand> = instruction.operands().collect();
    match operands.as_slice() {
        [] => done("implied".to_owned(), Vec::new()),
        [operand] if operand.at().is_some() => {
            let number = register_number(operand)?.ok_or_else(|| {
                invalid(
                    operand.syntax().text_range(),
                    "Expected register or register number",
                )
            })?;
            done(format!("@r{number}"), Vec::new())
        }
        [operand] => match register_number(operand)? {
            Some(number) if has(&format!("r{number}")) => done(format!("r{number}"), Vec::new()),
            _ if operand.register().is_some() => Err(illegal()),
            _ => {
                let target = operand.expr().ok_or_else(illegal)?;
                done(
                    "relative".to_owned(),
                    vec![expr::expression(&target, known)?],
                )
            }
        },
        [register, constant] => {
            if register.at().is_some() {
                return Err(illegal());
            }
            if let Some(at) = constant.at() {
                return Err(invalid(
                    at.text_range(),
                    "Expected an expression but found `@`",
                ));
            }
            let number = register_number(register)?.ok_or_else(illegal)?;
            let constant = constant
                .expr()
                .ok_or_else(|| invalid(constant.syntax().text_range(), "expected a value"))?;
            done(
                format!("r{number},immediate"),
                vec![expr::expression(&constant, known)?],
            )
        }
        [_, _, extra, ..] => Err(invalid(
            extra.syntax().text_range(),
            "expected the end of the line",
        )),
    }
}

/// The M740's `LDM`, which ca65 writes `LDM zz, #nn` and lays down as
/// written, `$3C zz nn`, where the 740 family manual has the value first,
/// `$3C nn zz`. ca65 is copied, with a warning.
fn load_memory(
    operands: &[Operand],
    range: TextRange,
    known: &dyn Known,
) -> Result<Operation, Diagnostic> {
    let [address, value] = operands else {
        return Err(invalid(range, "expected `,`"));
    };
    let illegal = |operand: &Operand| {
        invalid(
            operand.syntax().text_range(),
            "this addressing mode is not one this instruction has",
        )
    };
    let value = value
        .immediate()
        .filter(|_| value.address_size().is_none())
        .and_then(|immediate| immediate.expr())
        .ok_or_else(|| invalid(value.syntax().text_range(), "`#` expected"))?;
    let value = expr::expression(&value, known)?;
    let lowered = plain(address, known).map_err(|_| illegal(address))?;
    Ok(Operation::Instruction {
        mnemonic: "LDM".to_owned(),
        mode: "immediate,zeropage",
        operands: vec![lowered, value],
    })
}

/// The mode an operand asks for, and its value. `Err(None)` is a mode the
/// instruction lacks.
fn choose(
    operand: &Operand,
    has: &dyn Fn(&str) -> bool,
    reading: Reading,
    known: &dyn Known,
) -> Result<(&'static str, Option<Ir>), Option<Diagnostic>> {
    let range = operand.syntax().text_range();
    let lowered = |e: Option<crate::ast::Expr>| -> Result<Ir, Option<Diagnostic>> {
        let e = e.ok_or_else(|| invalid(range, "expected a value"))?;
        expr::expression(&e, known).map_err(Some)
    };
    if let Some(register) = operand.accumulator() {
        // `q` names the register only a Q instruction acts on.
        if register.text().eq_ignore_ascii_case("q") && !reading.quad {
            return Err(None);
        }
        return Ok(("accumulator", None));
    }
    // ca65 forces a size only on an address: `lda z:#1` and
    // `lda a:($12,x)` are "Illegal addressing mode".
    let forced_on_other = operand.address_size().is_some();
    if let Some(immediate) = operand.immediate() {
        if forced_on_other {
            return Err(None);
        }
        return Ok(("immediate", Some(lowered(immediate.expr())?)));
    }
    if let Some(long) = operand.long_indirect() {
        if forced_on_other {
            return Err(None);
        }
        let value = lowered(long.expr())?;
        let mode = match register(long.outer_register()).as_deref() {
            None if has("[indirect]") => "[indirect]",
            // `LDQ [zp]` is `LDQ [zp],z`, as ca65 reads it.
            None if reading.quad && has("[indirect],z") => "[indirect],z",
            // `JML [abs]` and `JMP [abs]`.
            None if has("[absolute]") => "[absolute]",
            Some("y") if has("[indirect],y") => "[indirect],y",
            // The 45GS02's 32-bit pointer, `[zp],z`.
            Some("z") if has("[indirect],z") => "[indirect],z",
            _ => return Err(None),
        };
        return Ok((mode, Some(value)));
    }
    if let Some(indirect) = operand.indirect() {
        if forced_on_other {
            return Err(None);
        }
        let value = lowered(indirect.expr())?;
        let inner = register(indirect.inner_register());
        let outer = register(indirect.outer_register());
        let mode = match (inner.as_deref(), outer.as_deref()) {
            // `JMP (abs,x)` on the CMOS CPUs.
            (Some("x"), None) if !has("(indirect,x)") && has("(absolute,x)") => "(absolute,x)",
            (Some("x"), None) => "(indirect,x)",
            (None, Some("y")) => "(indirect),y",
            // A Q instruction takes `(zp)` and `(zp),z` alike.
            (None, Some("z")) if !has("(indirect),z") && reading.quad && has("(indirect)") => {
                "(indirect)"
            }
            (None, Some("z")) => "(indirect),z",
            (Some("s"), Some("y")) if has("(stack,s),y") => "(stack,s),y",
            (Some("s" | "sp"), Some("y")) => "(stack-indirect),y",
            // `JMP (abs)`, or the 65C02's `(zp)`, which Isa198x names
            // `(indirect)`.
            (None, None) if !has("indirect") && has("(indirect)") => "(indirect)",
            // On the 65CE02 and 45GS02, ca65 reads a plain `(zp)` as
            // `(zp),z`; its 4510 table does not.
            (None, None) if reading.plain_zp_is_z && !has("indirect") && has("(indirect),z") => {
                "(indirect),z"
            }
            // The M740's `JMP (zz)` and `JMP (hhll)`: ca65 takes the
            // zero-page form for a value that fits a byte.
            (None, None)
                if reading.zp_indirect_by_size
                    && has("(indirect)")
                    && expr::size(&value, known) == Size::Zero =>
            {
                "(indirect)"
            }
            // `JML (abs)` is `JML [abs]` with the other brackets. `JMP` has
            // both, and there the brackets choose.
            (None, None) if !has("indirect") && has("[absolute]") => "[absolute]",
            (None, None) => "indirect",
            _ => return Err(None),
        };
        return Ok((mode, Some(value)));
    }
    let value = lowered(operand.expr())?;
    let forced = operand
        .address_size()
        .map(|t| t.text().trim_end_matches(':').to_ascii_lowercase());
    // A size forced on a value bigger than it is "Illegal addressing
    // mode", as ca65 takes the value's own size from the forced choices.
    let studied = expr::size(&value, &Defaulted(known));
    let size = match forced.as_deref() {
        Some("z") if studied != Size::Zero => return Err(None),
        Some("z") => Size::Zero,
        Some("a") if studied == Size::Far => return Err(None),
        Some("a") => Size::Absolute,
        Some(_) => Size::Far,
        None => expr::size(&value, known),
    };
    let index = register(operand.index().and_then(|i| i.register()));
    // The 65816's long forms: an address with a bank byte, or `f:`.
    let (zero, absolute, long) = match index.as_deref() {
        Some("x") => ("zeropage,x", "absolute,x", "long,x"),
        Some("y") => ("zeropage,y", "absolute,y", ""),
        // `offset,s`, the 65816's stack-relative form, takes one byte
        // whatever size the offset has.
        Some("s") if forced.is_none() && has("stack,s") => {
            return Ok(("stack,s", Some(value)));
        }
        Some(_) => return Err(None),
        None if forced.is_none() && has("relative") => return Ok(("relative", Some(value))),
        None if forced.is_none() && has("relative16") => return Ok(("relative16", Some(value))),
        None => ("zeropage", "absolute", "long"),
    };
    let mode = match size {
        Size::Zero if has(zero) => zero,
        // `z:` asks for the zero page, and there is no other choice.
        Size::Zero if forced.is_some() => return Err(None),
        Size::Zero | Size::Absolute if has(absolute) => absolute,
        // A smaller address fits a long form too, as `JSL` takes it.
        Size::Zero | Size::Absolute | Size::Far if has(long) => long,
        _ => return Err(None),
    };
    Ok((mode, Some(value)))
}

/// How a CPU's ca65 table reads an operand differently from the 6502's.
#[derive(Clone, Copy, Default)]
struct Reading {
    /// A plain `(zp)` is `(zp),z`: the 65CE02's and 45GS02's tables, not
    /// the 4510's.
    plain_zp_is_z: bool,
    /// The instruction is one of the 45GS02's Q instructions, which take
    /// `q` as their register and `(zp)` and `(zp),z` alike.
    quad: bool,
    /// A plain `(zp)` and `(abs)` are told apart by the value's size: the
    /// M740's `JMP`.
    zp_indirect_by_size: bool,
}

impl Reading {
    fn of(cpu: Cpu, mnemonic: &str) -> Self {
        const QUAD: &[&str] = &[
            "ADCQ", "ANDQ", "ASLQ", "ASRQ", "BITQ", "CMPQ", "DEQ", "EORQ", "INQ", "LDQ", "LSRQ",
            "ORQ", "ROLQ", "RORQ", "SBCQ", "STQ",
        ];
        Self {
            plain_zp_is_z: matches!(cpu, Cpu::Csg65ce02 | Cpu::Mega45gs02),
            quad: cpu == Cpu::Mega45gs02 && QUAD.contains(&mnemonic),
            zp_indirect_by_size: cpu == Cpu::M740,
        }
    }
}

/// What `known` knows, but with a name not known yet taking no size, as in
/// ca65, where it takes the default and so leaves a forced size alone.
struct Defaulted<'k>(&'k dyn Known);

impl Known for Defaulted<'_> {
    fn name(&self, name: &str) -> Value {
        match self.0.name(name) {
            Value::Unknown => Value::Opaque(Size::Zero),
            other => other,
        }
    }

    fn pc(&self) -> Value {
        self.0.pc()
    }

    fn translate(&self, character: u8) -> u8 {
        self.0.translate(character)
    }

    fn has_feature(&self, feature: crate::Feature) -> bool {
        self.0.has_feature(feature)
    }

    fn char_set(&self) -> Option<lang198x_syntax::CharSet> {
        self.0.char_set()
    }

    fn string(&self, token: &lang198x_syntax::SyntaxToken) -> Option<(Vec<u8>, Vec<bool>)> {
        self.0.string(token)
    }
}

fn register(token: Option<SyntaxToken>) -> Option<String> {
    token.map(|t| t.text().to_ascii_lowercase())
}

#[cfg(test)]
mod tests;

fn reads_location_counter(operand: &Operand) -> bool {
    operand
        .syntax()
        .descendants()
        .filter_map(|element| element.into_node())
        .filter_map(Literal::cast)
        .filter_map(|literal| literal.token())
        .any(|token| matches!(token.kind(), kinds::STAR | kinds::DOLLAR))
}

/// The warning for an instruction ca65 V2.19 assembles other than as its CPU
/// or the CPU's manual says, which is copied under 198x's decision to copy
/// the reference, bugs included: `None` for any other.
pub(crate) fn warning(
    instruction: &Instruction,
    profile: Profile,
    op: &Operation,
) -> Option<String> {
    let cpu = Mode::of(profile).cpu();
    let mnemonic = instruction.mnemonic()?.text().to_ascii_uppercase();
    let operands: Vec<Operand> = instruction.operands().collect();
    let what = match (cpu, mnemonic.as_str(), operands.as_slice()) {
        (Cpu::Mega45gs02, _, _) if matches!(op, Operation::ComputedInstruction(_)) => {
            "the base opcode followed by a three-byte address, even though the 45GS02 has no far indexed form for this Q instruction"
        }
        (Cpu::Wdc65816, "COP", []) => {
            "`COP` written with no signature byte, so the 65816 reads the next byte as one"
        }
        (Cpu::M740, "INC" | "DEC", []) => "the 65C02's code, not the 740 family manual's",
        (Cpu::M740, "INC" | "DEC", [only]) if only.accumulator().is_some() => {
            "the 65C02's code, not the 740 family manual's"
        }
        (Cpu::M740, "LDM", [_, _]) => {
            "the address before the value, where the 740 family manual has the value first"
        }
        (Cpu::M740, bit, [tested, _])
            if (bit.starts_with("BBS") || bit.starts_with("BBC"))
                && tested.accumulator().is_some() =>
        {
            "a displacement counted from a three-byte instruction for the two-byte accumulator form"
        }
        (_, _, [tested, target])
            if matches!(
                op,
                Operation::Instruction {
                    mode: "zeropage,relative",
                    ..
                }
            ) && (reads_location_counter(target)
                || (cpu != Cpu::M740 && reads_location_counter(tested))) =>
        {
            "the location counter within the instruction as its operands are emitted"
        }
        _ => return None,
    };
    Some(format!("{what}, as ca65 V2.19 writes it"))
}
