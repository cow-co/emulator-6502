# Design

## Details of the high-level architecture and design of the codebase

The emulator (like my Space Invaders/8080 emulator) has a three-tier design, comprising

- CPU Layer
  - This models the underlying 6502 chip and all its instructions/opcodes.
  - There's quite a lot of code in this layer, but it is relatively straightforward (just the implementation of the various instructions, and little else)
- Machine Layer
  - This simulates the wider machine in which the CPU sat (in this case, the Missile Command arcade cabinet)
  - The machine layer is probably the most complex of the layers, since it has to replicate some fairly involved mechanics of the real Missile Command hardware.
  - This layer exposes a Machine object, which encapsulates a Bus, a CPU, and various input/output capabilities.
  - The Bus is an object which itself encapsulates all the "non-CPU" processing hardware in the Missile Command cabinet - the relative simplicity of Space Invaders meant that this abstraction was not called for in that project; however, Missile Command contains some fairly involved VRAM and audio processing, which benefits from having a discrete component dedicated to handling those aspects.
- Host layer
  - This serves as the bridge between the actual physical world (where the emulator is being run on modern hardware, with a mouse and keyboard for input) and the emulated world.
  - Most of this layer is concerned with translating between Raylib (the windowing, audio, and I/O library I'm using) and the emulator itself.

## Other Notes

- The actual low-level specifics of how the peripheral hardware chips (eg. the 6520) worked is not modeled
  - Their _outcomes_ are, but I'm not modeling the 6520 etc to the same fidelity as the 6502 itself.
  - Instead, they're all taken under the banner of the "Bus" component.
- Unused features of the POKEY are not modeled fully 
  - Notably, the potentiometers are not emulated, since in the MC arcade cabinet the POT inputs were not connected to anything.

