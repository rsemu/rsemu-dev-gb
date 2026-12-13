# Game Boy / Game Boy Color

Consumed by: `boards/gameboy` — the genericity proof. If any core API
has to change to accommodate the Game Boy, that was a core-design bug and the
fix belongs in the core.

## Primary

| Source | Covers | Licence |
| --- | --- | --- |
| [**Pan Docs**](https://gbdev.io/pandocs/) | The complete machine: memory map, PPU modes and timing, APU, timers, interrupts, MBC cartridge controllers, CGB extensions | **CC0** (verified) — no restrictions on quoting or adapting |
| [Game Boy: Complete Technical Reference](https://gekkio.fi/files/gb-docs/gbctr.pdf) | Hardware-measured timing at sub-instruction granularity; the source for T-cycle exact behaviour | |
| [gbdev.io](https://gbdev.io/) | Portal to the wider documentation set and toolchain | |

Pan Docs being CC0 is worth noting explicitly: it is one of the very few
emulation references that can be quoted verbatim into source comments with no
attribution burden at all.

## Implementation notes

- The CPU is an **SM83**, not a Z80 and not an 8080 — see
  [`../cpu/z80-sm83.md`](https://github.com/rsemu/rsemu-cpu-z80/blob/master/docs/cpu/z80-sm83.md).
- PPU mode timing varies with sprite count and window state; the "mode 3
  extension" behaviour is what the accuracy suites actually test.
- MBC1's multicart wiring and MBC3's RTC are the two mappers that need care.
- The APU's frame sequencer is driven off the divider register, so `DIV` writes
  have audible side effects — a good test of the clock-domain design.

## DMG cartridge entry

The machine starts at `$0100` without a boot image.
[Pan Docs](https://gbdev.io/pandocs/Power_Up_Sequence.html#hardware-registers)
gives the initial register values, including the pending VBlank (`IF = $E1`,
`IE = $00`) and powered sound unit (`NR52 = $F1`). The APU initializes
the readable registers without triggering a new note.

Two public hardware measurements from Gekkio's MIT-licensed Mooneye test
suite also fix the clock phases to the precision of one SM83 machine cycle
(four crystal periods) for DMG ABC and MGB.

- The [divider measurement](https://github.com/Gekkio/mooneye-test-suite/blob/main/acceptance/boot_div-dmgABCmgb.s)
  puts the first `$AC` read on the increment. The entry jump and its preceding
  NOP take five cycles, the delay takes six, and the read takes three.
  The counter at cartridge entry is therefore `$AC00 - 14 × 4 = $ABC8`
  with bus accesses timestamped at the end of the machine cycle.
- The [serial measurement](https://github.com/Gekkio/mooneye-test-suite/blob/main/acceptance/serial/boot_sclk_align-dmgABCmgb.s)
  starts a byte at cycle 26. After one cycle for EI, 144 groups of seven
  increments plus two more complete before the interrupt. That places
  the eighth bit edge at `(26 + 1 + 144 × 7 + 2) × 4 = 4148` crystal
  periods. The internal clock has a 512-period bit interval, so its first
  edge is 52 periods after entry. Writing SC starts counting edges on
  this running clock.

The serial countdown preserves this phase in snapshots even when idle.
An older snapshot with a zero idle countdown resumes on an edge. Transfers
already in progress keep their recorded completion times.

## Battery saves

```sh
rsemu run gameboy --cart game.gb        # reads and writes game.sav
```

A cartridge type with a battery (`$03`, `$06`, `$09`, `$0F`, `$10`, `$13`,
`$1B`, `$1E`; Pan Docs, *The Cartridge Header*) keeps its RAM, and on an MBC3
its clock, through every reset including power-on, and between runs.
`rsemu run` reads `game.sav` beside the image (or `game.srm`, if only that
exists) after the build and before the first instruction, and writes it back
when the run ends — a Ctrl-C included — and every five seconds while it runs,
once the game has changed it. `--nvram <file>` names the file, `--save-dir
<dir>` moves it, `--no-nvram` keeps none. `--record-input` and
`--replay-input` keep none unless `--nvram` names one, and a replay never
writes it back. A file that fits neither layout below is refused before the
run and left alone.

The file is the raw RAM image, then — on a cartridge with a clock (`$0F`,
`$10`) — a 24-byte trailer in rsemu's own layout, every multi-byte field
little-endian:

| Offset | Size | Field |
| --- | --- | --- |
| 0 | 4 | magic, `rRTC` |
| 4 | 1 | layout version, 1 |
| 5 | 5 | live registers `$08`-`$0C`: seconds, minutes, hours, day low, day high |
| 10 | 5 | the latched copy, same order |
| 15 | 1 | zero |
| 16 | 8 | ticks of the 32.768 kHz crystal already counted toward the next second, below 32768 |

A raw RAM image with no trailer still loads and leaves the clock where it was,
and the trailer is added on the way out. An all-zero file is an erased
battery. The 48-byte clock block several other emulators append is not read:
neither Pan Docs nor the gbdev wiki defines it, so its layout could not be
confirmed from a documentation source; strip it to load such a save's RAM.

**The clock counts emulated time only.** Inside the machine time is virtual
(`CLAUDE.md`, Determinism), so a save resumes the clock exactly where the last
run left it, and the hours the emulator was closed are not added. Doing so is
a front-end decision that would have to edit the trailer before the save is
read in, using the file's modification time as the stamp; no front end does it
today. `src/dev/gb/cart.rs` has the reasoning.

## Validation

Mooneye test suite (MIT — verified) and blargg's Game Boy ROMs. See
[`../testing/conformance-suites.md`](https://github.com/rsemu/rsemu/blob/master/docs/testing/conformance-suites.md).
