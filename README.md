# Memento

> A tiny bytecode VM with reversible execution.

Memento is a small stack-based virtual machine written in Rust. It reads a
simple text program, runs its maths instructions, and can go back through the
instructions it has run.

## Current milestone

The VM can currently use these instructions:

```text
PUSH <integer>
ADD
SUBTRACT
MULTIPLY
HALT
```

The included example executes this program:

```text
PUSH 2
PUSH 3
ADD
PUSH 4
MULTIPLY
PUSH 15
SUBTRACT
HALT
```

## Write a program

Memento reads one instruction per line. Lines can have comments after `#`.

```text
push 2
push 3
add
halt
```

## Run it

```bash
cargo run -- examples/math.mem
# result: 5
```

## Trace a program

Use `--trace` to see every instruction and what it does to the stack.

```bash
cargo run -- examples/math.mem --trace
```

## Debug a program

Use `--debug` to move through the instructions yourself.

```bash
cargo run -- examples/math.mem --debug
```

- `n` runs the next instruction.
- `b` goes back one instruction.
- `q` quits the debugger.

## Test it

```bash
cargo test
```

## Things to add later

- [x] Stack VM and arithmetic bytecode
- [x] Instruction snapshots
- [x] Step backward / replay execution
- [x] Text assembler
- [x] Trace viewer and terminal debugger

## Why Memento?

The goal is for every instruction to save a little bit of VM state. Then the
VM should be able to replay a program forwards or backwards.
