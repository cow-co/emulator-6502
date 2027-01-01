# Issues Encountered along the way

- The casts, the casts!
- Flag-setting...
- Decimal mode, binary-coded decimals
  - Programmer manual very unclear about exactly how this works
- Reading/writing VRAM and palette; quite finnicky bit-shifting, plus the order of operations
  - In particular, `(x >> y) & 1 << 2` is interpreted as `(x >> y) & (1 << 2)` NOT as `((x >> y) & 1) << 2`.
- The interrupt handling is rather more involved than it was in Space Invaders
- On consultation with documentation (Missile Command manuals) and Google/AI, I've found that my impression of how the rendering works was incorrect.
  - The actual workings (MADSEL chip etc), paired with the involved IRQ handling and audio, encourages a redesign (of the machine layer in particular)
  - Specifically, I'll be introducing a "Bus" component, which will encapsulate the emulated MADSEL, POKEYs, and switches, as well as providing access to the memory array.
- The whole of the audio code
  - Getting exact info about how POKEY works, at a level sufficient to emulate it, was tough.
  - AI helped collate some things
- Input stuff
  - MC uses 0 = ON...