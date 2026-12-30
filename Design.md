# Advice from claude

Current stage of simulator, finished pc counter increment and writeback

3. Trace. Replace the todo!() with the returned string. The fuzzer will compare these
     lines between the simulator and the RTL, so decide the format now and keep it
     fixed: something like the PC, the raw instruction, rd, and the value written.
     Leave out the write when rd == 0. Since trace formatting is on your "plumbing for
     Claude" list, I can draft the format if you want. Just write the fields you want
     reported.
  4. Test. Hand-encode an addi (for example addi x1, x0, 5 = 0x00500093), put it in
     memory at address 0, call step(), and assert that x1 == 5, pc == 4 and the trace
     is what you expect. Also add a test for addi x0, x0, 5 to check that x0 stays 0.
     That's an easy edge case to get wrong.

  Later: your imm decoding only works for I-type instructions. When you add stores,
  branches and jumps, you'll need a different immediate decode for each format. Pulling
  that out of step() into a function at that point will keep step() short.
