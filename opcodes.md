# CHIP-8 Opcodes Reference

CHIP-8 has quite a few opcodes! Here are the main categories organized by functionality.

## Data Operations

| Opcode | Description |
|--------|-------------|
| `6XNN` | Set VX to NN |
| `7XNN` | Add NN to VX |
| `8XY0` | Set VX to VY |
| `8XY1` | VX = VX OR VY |
| `8XY2` | VX = VX AND VY |
| `8XY3` | VX = VX XOR VY |
| `8XY4` | VX = VX + VY (VF = carry) |
| `8XY5` | VX = VX - VY (VF = borrow) |
| `8XY6` | VX = VX >> 1 (VF = LSB) |
| `8XY7` | VX = VY - VX (VF = borrow) |
| `8XYE` | VX = VX << 1 (VF = MSB) |

## Flow Control

| Opcode | Description |
|--------|-------------|
| `1NNN` | Jump to NNN |
| `2NNN` | Call subroutine at NNN |
| `3XNN` | Skip if VX == NN |
| `4XNN` | Skip if VX != NN |
| `5XY0` | Skip if VX == VY |
| `9XY0` | Skip if VX != VY |
| `BNNN` | Jump to V0 + NNN |

## Memory Operations

| Opcode | Description |
|--------|-------------|
| `ANNN` | Set I to NNN |
| `FX55` | Store V0-VX in memory starting at I |
| `FX65` | Fill V0-VX from memory starting at I |

## Display Operations

| Opcode | Description |
|--------|-------------|
| `DXYN` | Draw sprite at (VX, VY) with height N |

## Input Operations

| Opcode | Description |
|--------|-------------|
| `EX9E` | Skip if key in VX is pressed |
| `EXA1` | Skip if key in VX is not pressed |

## Timer Operations

| Opcode | Description |
|--------|-------------|
| `FX07` | Set VX to delay timer |
| `FX15` | Set delay timer to VX |
| `FX18` | Set sound timer to VX |

## System Operations

| Opcode | Description |
|--------|-------------|
| `00E0` | Clear display |
| `00EE` | Return from subroutine |

## Notes

That's the main set! Each opcode follows a pattern where you extract the X, Y, N parts to determine what registers/values to use.

### Opcode Format
- **X**: Register index (0-F)
- **Y**: Register index (0-F) 
- **N**: 4-bit immediate value (0-F)
- **NN**: 8-bit immediate value (00-FF)
- **NNN**: 12-bit address (000-FFF)