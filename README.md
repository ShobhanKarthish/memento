# Memento

> A tiny bytecode VM with reversible execution.

Memento is a small stack-based virtual machine written in Rust. It starts by
running a few simple maths instructions and will eventually be able to go back
through the instructions it has run.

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

## Run it

```bash
cargo run
# result: 5
```

## Test it

```bash
cargo test
```

## Things to add later

- [x] Stack VM and arithmetic bytecode
- [x] Instruction snapshots
- [x] Step backward / replay execution
- [ ] Text assembler and trace viewer

## Why Memento?

The goal is for every instruction to save a little bit of VM state. Then the
VM should be able to replay a program forwards or backwards.
