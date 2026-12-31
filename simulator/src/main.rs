// Size of the flat byte-addressable memory. Placeholder until the ELF loader
// decides the real memory map.
// 65k bytes as design choize for size of memory in simu
pub const MEM_SIZE: usize = 64 * 1024;

pub struct CPU {
    registers: [u32; 32],
    pc: u32,
    // need to define memory, allow it to be accessed
    // in processor arhitectural state
    memory: Vec<u8>,
}

impl CPU {
    pub fn new() -> Self {
        Self {
            registers: [0; 32],
            pc: 0,
            memory: vec![0; MEM_SIZE],
        }
    }
    pub fn step(&mut self) -> String {
        // point is to forward cpu cycles

        // design structure should be
        // fetch, decode, ALU, memory, writeback, trace
        // test at end (or think about each point)

        // fetch
        // keep the PC of this instruction for the trace, since self.pc gets
        // advanced before the trace line is built
        let pc = self.pc; // saved copy of orignal pc value, before it gets incremented
        let addr = self.pc as usize;
        let instruction = u32::from_le_bytes(self.memory[addr..addr + 4].try_into().unwrap());

        // decode, convert bits to fields
        // control signals first
        let opcode = instruction & 0x7f;
        let funct3 = (instruction >> 12) & 0x7;
        let rd = ((instruction >> 7) & 0x1f) as usize;
        let rs1 = ((instruction >> 15) & 0x1f) as usize;
        let rs2 = ((instruction >> 20) & 0x1f) as usize;
        // fixed integer for addi
        let imm = ((instruction as i32) >> 20) as u32;

        let val1 = self.registers[rs1];
        let val2 = self.registers[rs2];

        // ALU (just addi for now)
        // match contorl signals that signify addi operations
        let result = match (opcode, funct3) {
            (0x13, 0x0) => val1.wrapping_add(imm),
            _ => panic!("unknown instruction: o opcode={:#x}, funct3={:#x}", opcode, funct3),
        };

        // confirm stages after this too, memory, writeback, incrementing

        // writeback
        if rd != 0 {
            self.registers[rd] = result;
        }

        // pc counter using wrapping add
        self.pc = self.pc.wrapping_add(4);

        // trace: one line per retired instruction, in a format close to
        // Spike's commit log so the two are easy to diff:
        //   0x00000000 (0x00500093) x1  0x00000005
        // The register write is left out when nothing is written (rd == x0).
        let mut trace = format!("{:#010x} ({:#010x})", pc, instruction);
        if rd != 0 {
            trace.push_str(&format!(" x{:<2} {:#010x}", rd, result));
        }
        trace
    }
}

fn main() {
    let mut cpu = CPU::new();

    let instruction : u32 = 0x00500093;
    // convert it to little endian here too
    cpu.memory[0..4].copy_from_slice(&instruction.to_le_bytes());
    println!("{}", cpu.step());
}

// assert just initial starting state of cpu for now
#[cfg(test)]
mod tests {
    use super::*;
    // define registers for the addi test
    const X0 : usize = 0;
    const X1 : usize = 1;

    /*
    #[test]
    fn test_initial_state() {
        let cpu = CPU::new();
        assert_eq!(cpu.pc, 0);
    }
    */

    #[test]
    fn test_addi() {
        // hand encode an addi and place it in memory
        const ADDI_INSTRUCTION : u32 = 0x00500093;
        // intiailzie a new cpu
        let mut cpu = CPU::new();
        // write 4 bytes of the 32 bit machine code into le order
        // becxause in fetch extracted in le order too
        cpu.memory[0..4].copy_from_slice(&ADDI_INSTRUCTION.to_le_bytes());
        
        // call step
        cpu.step();
        // assert that x1 is equal to 5, x0 is 0, and pc is 4
        assert_eq!(cpu.registers[X0], 0);
        assert_eq!(cpu.pc, 4);
        assert_eq!(cpu.registers[X1], 5);
    }

    // need to come up with other things to test too
    // likely state of pc after step function
    // and need to make sure trace gets updated

    // add overall test for addi once done 
}
