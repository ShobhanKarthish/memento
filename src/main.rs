use std::env;
use std::fs;
use std::io::{self, Write};

#[derive(Clone, Copy, Debug, PartialEq)]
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

fn assemble(source_code: &str) -> Result<Vec<Instruction>, String> {
    let mut program = Vec::new();

    for (line_number, line) in source_code.lines().enumerate() {
        let line_number = line_number + 1;
        let line = line.split('#').next().unwrap().trim();

        if line.is_empty() {
            continue;
        }

        let parts: Vec<&str> = line.split_whitespace().collect();

        match parts[0] {
            "push" => {
                if parts.len() != 2 {
                    return Err(format!("Line {line_number}: push needs one number"));
                }

                let number = match parts[1].parse::<i32>() {
                    Ok(number) => number,
                    Err(_) => {
                        return Err(format!(
                            "Line {line_number}: '{}' is not a number",
                            parts[1]
                        ));
                    }
                };

                program.push(Instruction::Push(number));
            }
            "add" => program.push(Instruction::Add),
            "subtract" => program.push(Instruction::Subtract),
            "multiply" => program.push(Instruction::Multiply),
            "halt" => program.push(Instruction::Halt),
            _ => return Err(format!("Line {line_number}: I do not know '{}'.", parts[0])),
        }
    }

    if program.is_empty() {
        return Err("The program is empty".to_string());
    }

    Ok(program)
}

fn instruction_text(instruction: Instruction) -> String {
    match instruction {
        Instruction::Push(number) => format!("push {number}"),
        Instruction::Add => "add".to_string(),
        Instruction::Subtract => "subtract".to_string(),
        Instruction::Multiply => "multiply".to_string(),
        Instruction::Halt => "halt".to_string(),
    }
}

fn print_result(vm: &Vm) {
    if vm.stack.is_empty() {
        println!("The program did not leave a result on the stack");
    } else {
        println!("result: {}", vm.stack[0]);
    }
}

fn run_with_trace(vm: &mut Vm) {
    println!("Memento trace\n");

    while vm.instruction_pointer < vm.program.len() {
        let instruction = vm.program[vm.instruction_pointer];

        println!(
            "step {}: {}",
            vm.instruction_pointer,
            instruction_text(instruction)
        );
        println!("  stack before: {:?}", vm.stack);

        let keep_running = vm.step();
        println!("  stack after:  {:?}\n", vm.stack);

        if !keep_running {
            break;
        }
    }

    print_result(vm);
}

fn print_debug_state(vm: &Vm) {
    println!("stack: {:?}", vm.stack);

    if vm.instruction_pointer < vm.program.len() {
        let instruction = vm.program[vm.instruction_pointer];
        println!(
            "next instruction ({}): {}",
            vm.instruction_pointer,
            instruction_text(instruction)
        );
    } else {
        println!("next instruction: finished");
    }
}

fn run_debugger(vm: &mut Vm) {
    println!("Memento debugger");
    println!("Type n for next, b for back, or q to quit.\n");
    print_debug_state(vm);

    loop {
        print!("\n> ");
        io::stdout().flush().unwrap();

        let mut command = String::new();
        io::stdin().read_line(&mut command).unwrap();

        match command.trim() {
            "n" => {
                if vm.instruction_pointer >= vm.program.len() {
                    println!("The program is already finished");
                } else {
                    vm.step();
                    print_debug_state(vm);
                }
            }
            "b" => {
                vm.step_back();
                print_debug_state(vm);
            }
            "q" => break,
            _ => println!("Please type n, b, or q"),
        }
    }
}

fn main() {
    let arguments: Vec<String> = env::args().collect();

    if arguments.len() < 2 || arguments.len() > 3 {
        println!("Usage: cargo run -- <program file> [--trace | --debug]");
        return;
    }

    let source_code = match fs::read_to_string(&arguments[1]) {
        Ok(source_code) => source_code,
        Err(error) => {
            println!("Could not read '{}': {error}", arguments[1]);
            return;
        }
    };

    let program = match assemble(&source_code) {
        Ok(program) => program,
        Err(error) => {
            println!("Could not assemble the program: {error}");
            return;
        }
    };

    let mut vm = Vm::new(program);

    if arguments.len() == 3 && arguments[2] == "--trace" {
        run_with_trace(&mut vm);
    } else if arguments.len() == 3 && arguments[2] == "--debug" {
        run_debugger(&mut vm);
    } else if arguments.len() == 2 {
        vm.run();
        print_result(&vm);
    } else {
        println!("I do not know '{}'.", arguments[2]);
        println!("Try --trace or --debug");
    }
}

#[cfg(test)]
mod tests {
    use super::{Instruction, Vm, assemble};

    #[test]
    fn assembles_a_small_program() {
        let program = assemble("push 2\npush 3\nadd\nhalt").unwrap();

        assert_eq!(
            program,
            vec![
                Instruction::Push(2),
                Instruction::Push(3),
                Instruction::Add,
                Instruction::Halt,
            ]
        );
    }

    #[test]
    fn tells_you_which_line_has_a_problem() {
        let error = assemble("push 2\nplus\nhalt").unwrap_err();

        assert_eq!(error, "Line 2: I do not know 'plus'.");
    }

    #[test]
    fn goes_back_to_the_stack_before_add() {
        let program = assemble("push 2\npush 3\nadd\nhalt").unwrap();
        let mut vm = Vm::new(program);

        vm.step();
        vm.step();
        vm.step();
        vm.step_back();

        assert_eq!(vm.stack, vec![2, 3]);
        assert_eq!(vm.instruction_pointer, 2);
    }

    #[test]
    fn makes_instructions_easy_to_read() {
        assert_eq!(super::instruction_text(Instruction::Push(12)), "push 12");
        assert_eq!(super::instruction_text(Instruction::Multiply), "multiply");
    }
}
