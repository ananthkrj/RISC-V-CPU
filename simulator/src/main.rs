
pub struct CPU {
    registers: [u32; 32],
    pc: u32,
    // need to define memory, allow it to be accessed
    // in processor arhitectural state
    memory, Vec<u8>,
}

impl CPU {
    pub fn new() -> Self {
        Self {
            registers: [0; 32],
            pc: 0,
        }
    }
    pub fn step(&mut self) -> String{
        // point is to forward cpu cycles

        // design structure should be
        // fetch, decode, ALU, memory, writeback, trace
        // test at end (or think about each point)

        // fetch
        let addr = self.pc as usize;
        let instruction = u32::from_le_bytes(self.memory[addr..addr + 4]).try_into().unwrap();

        // decode

        // ALU (just addi for now)

        // writeback (check on memory)

        // trace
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
        let mut cpu = CPU::new();
        assert_eq!(cpu.pc, 0);
    }

    // need to come up with other things to test too
    // likely state of pc after step function
    // and need to make sure trace gets updated
}
