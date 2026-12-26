
pub struct CPU {
    registers: [u32; 32],
    pc: u32,
}

impl CPU {
    pub fn new() -> Self {
        Self {
            registers: [0; 32],
            pc: 0,
        }
    }
    pub fn step(&mut self) {
        // point is to forward cpu cycles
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
