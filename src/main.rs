#[derive(Clone, Copy)]
enum Instruction {
    Push(i32),
    Add,
    Subtract,
    Multiply,
    Halt,
}

struct Vm {
    stack: Vec<i32>,
    instruction_pointer: usize,
    program: Vec<Instruction>,
}

impl Vm {
    fn new(program: Vec<Instruction>) -> Vm {
        Vm {
            stack: Vec::new(),
            instruction_pointer: 0,
            program,
        }
    }

    fn run(&mut self) {
        loop {
            if self.instruction_pointer >= self.program.len() {
                println!("The program ended without HALT");
                break;
            }

            let instruction = self.program[self.instruction_pointer];
            self.instruction_pointer += 1;

            match instruction {
                Instruction::Push(number) => self.stack.push(number),
                Instruction::Add => self.do_math("add"),
                Instruction::Subtract => self.do_math("subtract"),
                Instruction::Multiply => self.do_math("multiply"),
                Instruction::Halt => break,
            }
        }
    }

    fn do_math(&mut self, math_type: &str) {
        if self.stack.len() < 2 {
            println!("Not enough numbers on the stack to {math_type}");
            return;
        }

        let right = self.stack.pop().unwrap();
        let left = self.stack.pop().unwrap();

        let answer = match math_type {
            "add" => left + right,
            "subtract" => left - right,
            "multiply" => left * right,
            _ => 0,
        };

        self.stack.push(answer);
    }
}

fn main() {
    let program = vec![
        Instruction::Push(3),
        Instruction::Push(2),
        Instruction::Add,
        Instruction::Push(4),
        Instruction::Multiply,
        Instruction::Push(15),
        Instruction::Subtract,
        Instruction::Halt,
    ];

    let mut vm = Vm::new(program);
    vm.run();

    println!("result: {}", vm.stack[0]);
}
