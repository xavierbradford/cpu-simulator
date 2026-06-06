mod parser;

fn main() {
    let mut registers = [0; 8];
    let program = parser::parse_asm(include_str!("../program.asm"));

    let mut program_counter = 0;
    let mut dst_e = 0;
    let mut instructions_executed = 0;
    loop {
        instructions_executed += 1;
        let instruction = program[program_counter];
        println!(
            "Executing instruction {:?} at Pc={:x}",
            &instruction, program_counter
        );
        match instruction {
            Instruction::Return => break,
            Instruction::LoadImmediate {
                register_a: _,
                register_b,
                immediate,
            } => {
                dst_e = immediate;
                registers[register_b] = dst_e;
                program_counter += 1;
            }
            Instruction::Plus {
                register_a,
                register_b,
            } => {
                dst_e = registers[register_b] + registers[register_a];
                registers[register_b] = dst_e;
                program_counter += 1;
            }
            Instruction::Minus {
                register_a,
                register_b,
            } => {
                dst_e = registers[register_b] - registers[register_a];
                registers[register_b] = dst_e;
                program_counter += 1;
            }
            Instruction::And {
                register_a,
                register_b,
            } => {
                dst_e = registers[register_b] & registers[register_a];
                registers[register_b] = dst_e;
                program_counter += 1;
            }
            Instruction::Jump { immediate } => {
                dst_e = 0xF;
                program_counter = immediate.try_into().unwrap();
            }
            Instruction::ConditionalJump { immediate } => {
                if dst_e <= 0 {
                    program_counter = immediate.try_into().unwrap();
                } else {
                    program_counter += 1;
                }
                dst_e = 0xF;
            }
        }
        println!("Registers after instruction: {:?}", &registers);
    }
    println!(
        "Program returned {} after {} instructions.",
        registers[0], instructions_executed
    );
}

#[derive(Debug, Clone, Copy)]
enum Instruction {
    Return,
    LoadImmediate {
        register_a: usize,
        register_b: usize,
        immediate: i32,
    },
    Plus {
        register_a: usize,
        register_b: usize,
    },
    Minus {
        register_a: usize,
        register_b: usize,
    },
    And {
        register_a: usize,
        register_b: usize,
    },
    Jump {
        immediate: i32,
    },
    /// Jumps if the previous output of the ALU was <= 0.
    ConditionalJump {
        immediate: i32,
    },
}

impl Instruction {
    fn length(&self) -> usize {
        match self {
            Instruction::Return => 1,
            Instruction::LoadImmediate {
                register_a,
                register_b,
                immediate,
            } => 6,
            Instruction::Plus {
                register_a,
                register_b,
            }
            | Instruction::Minus {
                register_a,
                register_b,
            }
            | Instruction::And {
                register_a,
                register_b,
            } => 2,
            Instruction::Jump { immediate } | Instruction::ConditionalJump { immediate } => 5,
        }
    }
    fn from_program(program: &[u8], program_counter: usize) -> Self {
        match program[program_counter] {
            0x00 => Instruction::Return,
            0x30 => Instruction::LoadImmediate {
                register_a: (program[program_counter + 1] >> 4) as usize,
                register_b: (program[program_counter + 1] & 0x0F) as usize,
                immediate: i32::from_be_bytes(
                    program[(program_counter + 2)..(program_counter + 6)]
                        .try_into()
                        .unwrap(),
                ),
            },
            0x60 => Instruction::Plus {
                register_a: (program[program_counter + 1] >> 4) as usize,
                register_b: (program[program_counter + 1] & 0x0F) as usize,
            },
            0x61 => Instruction::Minus {
                register_a: (program[program_counter + 1] >> 4) as usize,
                register_b: (program[program_counter + 1] & 0x0F) as usize,
            },
            0x62 => Instruction::And {
                register_a: (program[program_counter + 1] >> 4) as usize,
                register_b: (program[program_counter + 1] & 0x0F) as usize,
            },
            0x70 => Instruction::Jump {
                immediate: i32::from_be_bytes(
                    program[(program_counter + 1)..(program_counter + 5)]
                        .try_into()
                        .unwrap(),
                ),
            },
            0x71 => Instruction::ConditionalJump {
                immediate: i32::from_be_bytes(
                    program[(program_counter + 1)..(program_counter + 5)]
                        .try_into()
                        .unwrap(),
                ),
            },
            _ => panic!(),
        }
    }
}
