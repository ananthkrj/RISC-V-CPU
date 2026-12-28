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


