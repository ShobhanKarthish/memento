#[derive(Clone, Copy)]
enum Instruction {
    Push(i32),
    Add,
    Subtract,
    Multiply,
    Halt,
}

#[derive(Clone)]
struct Snapshot {
    stack: Vec<i32>,
    instruction_pointer: usize,
}

struct Vm {
    stack: Vec<i32>,
    instruction_pointer: usize,
    program: Vec<Instruction>,
    history: Vec<Snapshot>,
}

impl Vm {
    fn new(program: Vec<Instruction>) -> Vm {
        Vm {
            stack: Vec::new(),
            instruction_pointer: 0,
            program,
            history: Vec::new(),
        }
    }

    fn run(&mut self) {
        while self.step() {}
    }

    fn step(&mut self) -> bool {
        if self.instruction_pointer >= self.program.len() {
            println!("The program ended without HALT");
            return false;
        }

        let snapshot = Snapshot {
            stack: self.stack.clone(),
            instruction_pointer: self.instruction_pointer,
        };
        self.history.push(snapshot);

        let instruction = self.program[self.instruction_pointer];
        self.instruction_pointer += 1;

        match instruction {
            Instruction::Push(number) => self.stack.push(number),
            Instruction::Add => self.do_math("add"),
            Instruction::Subtract => self.do_math("subtract"),
            Instruction::Multiply => self.do_math("multiply"),
            Instruction::Halt => return false,
        }

        true
    }

    fn step_back(&mut self) -> bool {
        if self.history.is_empty() {
            println!("There are no steps to go back to");
            return false;
        }

        let last_snapshot = self.history.pop().unwrap();
        self.stack = last_snapshot.stack;
        self.instruction_pointer = last_snapshot.instruction_pointer;

        true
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
        Instruction::Push(2),
        Instruction::Push(3),
        Instruction::Add,
        Instruction::Push(4),
        Instruction::Multiply,
        Instruction::Push(15),
        Instruction::Subtract,
        Instruction::Halt,
    ];

    let mut vm = Vm::new(program);

    vm.step();
    vm.step();
    vm.step();
    println!("after ADD: {:?}", vm.stack);

    vm.step_back();
    println!("after step_back: {:?}", vm.stack);

    vm.run();
    println!("result: {}", vm.stack[0]);
}
