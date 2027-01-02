# 6502 Emulator

## Emulating the MOS 6502 Chip, in Particular the Missile Command Arcade Game

## Controls 

- Shoot left/right/centre use the mouse buttons
- Trackball movement is controlled by the mouse
- Self-test mode is toggled using the `T` key

## Usage

- To generate a disassembly of Missile Command: `./emulator-6502 -o --load-rom-at-address 20480 MissileCommandROM > mc-disassembly`
- To play Missile Command: `./emulator-6502 --load-rom-at-address 20480 data/MissileCommand`