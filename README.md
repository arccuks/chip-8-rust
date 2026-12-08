# chip-8-rust

A [CHIP-8](https://en.wikipedia.org/wiki/CHIP-8) emulator written in Rust. It draws to a desktop window using [minifb](https://crates.io/crates/minifb).

> **Note:** This codebase was written with AI assistance (Claude Code).

CHIP-8 is a small interpreted language from the 1970s, first used on the COSMAC VIP and Telmac 1800 computers. A CHIP-8 machine has:

- 4 KB of RAM. Programs load at address `0x200`, and the built-in hex font is at `0x050`.
- A 64×32 monochrome display.
- 16 general-purpose 8-bit registers, `V0` to `VF`. `VF` also serves as the flag register.
- A 16-bit index register, `I`, a program counter, and a stack of return addresses (16 levels).
- A delay timer and a sound timer, both counting down at 60 Hz.
- A 16-key hexadecimal keypad.

## Status

This is a work in progress. Eight of the 35 standard instructions are implemented, which is enough to run the IBM Logo test ROM.

| Opcode | Instruction                | Status |
|--------|----------------------------|--------|
| `00E0` | Clear screen               | Done   |
| `00EE` | Return from subroutine     | Done   |
| `1NNN` | Jump                       | Done   |
| `2NNN` | Call subroutine            | Done   |
| `6XNN` | Set `VX` to `NN`           | Done   |
| `7XNN` | Add `NN` to `VX`           | Done   |
| `ANNN` | Set `I` to `NNN`           | Done   |
| `DXYN` | Draw sprite                | Done   |
| `3XNN`, `4XNN`, `5XY0`, `9XY0` | Conditional skips | To do |
| `8XY0` to `8XYE` | Arithmetic and logic | To do |
| `BNNN` | Jump with offset           | To do  |
| `CXNN` | Random                     | To do  |
| `EX9E`, `EXA1` | Skip if key pressed / not pressed | To do |
| `FX07` to `FX65` | Timers, keypad wait, font, BCD, register save/load | To do |

Not implemented yet:

- Keyboard input
- Sound. The sound timer counts down, but nothing beeps.
- `0NNN` (calling native machine code). Most emulators skip this one.

A ROM that uses an unimplemented instruction stops with an `unknown or unimplemented opcode` error.

## Requirements

- Rust 1.85 or newer. The crate uses the 2024 edition. Install it from <https://rustup.rs>.

## Usage

```
cargo run --release -- <path-to-rom>
```

Everything after `--` is passed to the emulator. Put paths that contain spaces in quotes. Press Esc to close the window.

The emulator runs about 700 instructions per second, in batches of 11 per frame at 60 frames per second. The timers count down once per frame.

## Testing

To check that the emulator works, run the IBM Logo ROM:

```
cargo run --release -- "roms/IBM Logo.ch8"
```

If it works, the window shows the IBM logo. The ROM uses only six instructions: clear screen (`00E0`), jump (`1NNN`), set register (`6XNN`), add to register (`7XNN`), set index register (`ANNN`) and draw (`DXYN`). That makes it a good first test.

Run the unit tests with:

```
cargo test
```

For broader coverage once more instructions are implemented, Timendus's [chip8-test-suite](https://github.com/Timendus/chip8-test-suite) has test ROMs for flags, quirks and keypad behaviour.

## Project structure

```
src/
  main.rs         Entry point: reads the ROM path, loads the ROM, starts the emulator
  lib.rs          Module declarations
  chip8.rs        CPU state, fetch/decode/execute loop, window and frame timing
  instruction.rs  Decodes opcodes into an Instruction enum
  memory.rs       4 KB RAM, font data, ROM loading
  display.rs      64×32 framebuffer and sprite drawing (XOR, with collision detection)
  stack.rs        Subroutine call stack (16 levels)
roms/             Test ROMs
```

## References

This emulator was built mainly by following Tobias V. Langhoff's [Guide to making a CHIP-8 emulator](https://tobiasvl.github.io/blog/write-a-chip-8-emulator/). It explains every instruction, and the quirks that differ between CHIP-8 interpreters, without giving away code.

Other references:

- [CHIP-8 on Wikipedia](https://en.wikipedia.org/wiki/CHIP-8)
- [Cowgod's CHIP-8 technical reference](http://devernay.free.fr/hacks/chip8/C8TECH10.HTM)
