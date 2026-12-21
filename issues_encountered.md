# Issues Encountered along the way

- The casts, the casts!
- Flag-setting...
- Decimal mode, binary-coded decimals
  - Programmer manual very unclear about exactly how this works
- Reading/writing VRAM and palette; quite finnicky bit-shifting, plus the order of operations
  - In particular, `(x >> y) & 1 << 2` is interpreted as `(x >> y) & (1 << 2)` NOT as `((x >> y) & 1) << 2`.
- The interrupt handling is rather more involved than it was in Space Invaders