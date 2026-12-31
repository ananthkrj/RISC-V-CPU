# RISC-V-CPU
# include implementation details, design, and build order here too

# Overall Design
Implementing RISC-V CPU (Simulator) in rust and a single cycle core then pipelined core in RTL. And creating a fuzzer to fuzz simulator against RTL core against each other. 

**Simulator**
*Focus for myself to implement:*
Registers, memory read/writes, the decoder, aspects of step(), retirement records, CSR/trap behavior, edge case tests

*Plumbing for Claude:*
ELF loader, CLI, trace formattin, a script to run rvui-p, CI

**Single Cycle Core**
*Focus for myself to implement:*
Every RTL module, top-level wiring, control signals, assertions, one C++ verilator testbench

*Plumbing for Claude:*
Makefiles, waveform setup, remaining testbench boilerplate, program-to-hex conversion


**Fuzzer**
*Focus for myself to implement:*
Generation constraints, termination, lockstep loop, comparator, shrinker, coverage plan

*Plumbing for Claude*
FFI bindings, seed/CLI handling, logging, parallel runner, report output

**Pipelined Core**
*Focus for myself to implement:*
Pipeline Registers, valid bits, forwarding, stalls, flushes, hazard assertions, CPI analysis

*Plumbing for Claude:*
Yosys/nextpnr scripts, performance counter printing, benchmark runner, graphs


**Systolic Array**:
*Focus for myself to implement:*
Processing element, skewing, control FSM, readout, signed-width choices

*Plumbing for Claude:*
Random matrix harness, plots, parameter sweep scripts


# Design goals for simulator:

Goal for Simulator: Passing the risc v test suit for base integer instructions (rv32ui-p)

1. The rest of the I-type ALU instructions: slti, sltiu, xori, ori, andi, slli, srli,
     srai. They're quick because they reuse your addi decode path. Watch out for srai,
     which needs an arithmetic shift, and srli, which uses the same funct3 but is told
     apart by bit 30.
2. R-type (add, sub, sll, slt, sltu, xor, srl, sra, or, and). This is where val2
     finally gets used.
3. lui and auipc. These use the U-type immediate, which is your first new immediate
     format.
4. Branches, then jal and jalr. These are the first instructions where the PC doesn't
     just go up by 4. Your PC update will have to become something like "next PC
     defaults to PC + 4, unless the instruction sets it."
5. Loads and stores. This is your memory stage: byte, halfword and word sizes, sign
     extension versus zero extension, and little-endian order.
6. Minimal CSR and trap support: csrrw/csrrs, ecall and mret. Note that every
     rv32ui-p test, even the addi one, runs some startup code that uses CSRs and mret
     before it reaches the actual test. So none of them can pass until this step is
     done.

  Before step 1, Move decode out of step() into a separate function **goal for tmrrw**, ideally one
  that returns an enum of decoded instructions. Will be adding about 40 instructions with 5
  immediate formats, and one big match over (opcode, funct3) with raw immediates will
  get hard to read quickly.


  **Edge cases for addi**
  - Negative immediate. For example, addi x1, x0, -1 should give 0xFFFFFFFF. This is
    the main edge case for addi, because it checks the sign extension in (instruction 
    as i32) >> 20. Your code looks right, but nothing tests it yet.
  - Overflow wraparound. Load 0x7FFFFFFF into a register and add 1. The result should
    be 0x80000000 with no panic.
  - Writing to x0. Run addi x0, x0, 5 and check that x0 is still 0. Right now you only
    assert that x0 is 0 when nothing tried to write it.
  - Nonzero rs1. Every test so far reads from x0, so a mixed-up rs1 field would go
    unnoticed. Set a register beforehand and add to it.
  - The trace. Compare step()'s return value against the expected string. That line is
    what the fuzzer will compare later, so it should have a test too.