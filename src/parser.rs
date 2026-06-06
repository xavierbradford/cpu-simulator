use crate::Instruction;

pub fn parse_asm(asm: &str) -> Vec<Instruction> {
    let mut program = Vec::new();
    for line in asm.lines() {
        let mut tokens = line.split_ascii_whitespace();
        program.push(match tokens.next().unwrap() {
            "irmov" => Instruction::LoadImmediate {
                register_a: 0xF,
                immediate: tokens.next().unwrap().parse().unwrap(),
                register_b: tokens.next().unwrap()[1..].parse().unwrap(),
            },
            "add" => Instruction::Plus {
                register_a: tokens.next().unwrap()[1..].parse().unwrap(),
                register_b: tokens.next().unwrap()[1..].parse().unwrap(),
            },
            "sub" => Instruction::Minus {
                register_a: tokens.next().unwrap()[1..].parse().unwrap(),
                register_b: tokens.next().unwrap()[1..].parse().unwrap(),
            },
            "and" => Instruction::And {
                register_a: tokens.next().unwrap()[1..].parse().unwrap(),
                register_b: tokens.next().unwrap()[1..].parse().unwrap(),
            },
            "jmp" => Instruction::Jump {
                immediate: tokens.next().unwrap().parse().unwrap(),
            },
            "jle" => Instruction::ConditionalJump {
                immediate: tokens.next().unwrap().parse().unwrap(),
            },
            "halt" => Instruction::Return,
            other_instruction => panic!("unsupported instruction {}", other_instruction),
        });
    }
    return program;
}
