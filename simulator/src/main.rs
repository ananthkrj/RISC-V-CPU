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
    pub fn step(&mut self) -> String{
        // point is to forward cpu cycles

        // design structure should be
        // fetch, decode, ALU, memory, writeback, trace
        // test at end (or think about each point)

        // fetch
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

        // trace (need to replace with returned string)
        todo!("decode/execute/trace not implemented yet")
    }
}

fn main() {
    println!("Hello, world!");
}

// assert just initial starting state of cpu for now
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_initial_state() {
        let cpu = CPU::new();
        assert_eq!(cpu.pc, 0);
    }

    // need to come up with other things to test too
    // likely state of pc after step function
    // and need to make sure trace gets updated

    // add overall test for addi once done 
}
