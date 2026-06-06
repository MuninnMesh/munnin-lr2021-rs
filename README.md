# muninn-lr2021

`muninn-lr2021` is a `no_std` Rust driver for Semtech LR2021 / LoRa Plus
radios using `embedded-hal` SPI and GPIO traits.

![NiceRF LR2021](media/NiceRF2021.jpeg "NiceRF LR2021")

## Status

Working today:

- LR2021 firmware `1.24` detection.
- LoRa explicit-header packet RX/TX.
- Sub-GHz LF path setup.
- Continuous RX with packet RSSI, signal RSSI, SNR, CR, CRC-present, and length.
- TX with actual payload length and TX-done/timeout/error handling.
- Profile-based setup for TCXO, regulator mode, LF clock, IRQ DIO, RF-switch
  DIO, RX boost, PA tuple, TX power, ramp, calibration, and timeouts.
- Field-tested NiceRF `LoRa2021F33-2G4` US915 high-power profiles.
- Generic LF PA table based on RadioLib's LR2021 PA optimization work.

Not implemented yet:

- GFSK/FLRC/OOK/LR-FHSS packet flows.
- LoRa CAD / LBT / multi-SF CAD.
- LoRaWAN MAC.
- Patch-RAM loading for experimental silicon.
- Board-specific HAL constructors.

## Crate Shape

```text
src/op.rs       LR2021 opcodes, constants, IRQ/error/status helpers
src/profile.rs  module profiles and PA tables
src/radio.rs    embedded-hal radio driver
```

Use `Lr2021Radio::new_with_profile` for real hardware. `Lr2021Radio::new`
exists as a conservative generic default, but production boards should choose a
profile explicitly.

## Quick Start

```rust
use muninn_lr2021::{
    LR2021_PROFILE_NICERF_F33_2G4_US915_ABSOLUTE_MAX,
    Lr2021Config,
    Lr2021Radio,
};

let config = Lr2021Config {
    freq_hz: 910_525_000,
    preamble_len: 16,
    sync_word: 0x12,
    iq_inverted: false,
    use_tcxo: true,
};

let mut radio = Lr2021Radio::new_with_profile(
    spi_device,
    reset_pin,
    busy_pin,
    delay,
    LR2021_PROFILE_NICERF_F33_2G4_US915_ABSOLUTE_MAX,
    config,
    30,
)
.await?;

radio.start_rx()?;

if let Some(packet) = radio.poll_receive().await? {
    // packet.payload[..packet.len] contains the raw LoRa frame.
}

radio.transmit(b"hello").await?;
```

The board crate owns SPI bus construction, chip-select handling, reset/BUSY
pin ownership, IRQ pin setup if used, and any application protocol framing.

## Example NiceRF LoRa2021F33-2G4 US915 Profile

This driver was battle-tested using a high-power NiceRF LR2021 module at 1W in MeshCore node.  Do not reuse its raw TX-power values on generic LR2021 boards:

```text
Profile: LR2021_PROFILE_NICERF_F33_2G4_US915_ABSOLUTE_MAX
SPI: 8 MHz, mode 0
Regulator: SIMO/DC-DC normal
LF clock: RC
TCXO: 3.3 V, startup raw 64000, host delay 20 ms
IRQ DIO: DIO9, pull-up
RF switch DIO: DIO6
RF switch state: LF TX asserted only
RX path: LF/sub-GHz
RX boost: 7
Calibration mask: 0x6F
Front-end calibration: enabled
PA: LF, mode FSM, duty 2, slices 7
SetPaConfig bytes: 00 27 10
SetTxParams bytes: 2C 0A
Raw TX power: 44
Module output label: 30 dBm
TX ramp: 128 us
Continuous RX timeout: 0xFFFFFF
TX timeout field: 0x000000
Host TX soft timeout: 6500 ms
Extended LoRa frequency-error mode: enabled
```

The same PA/power tuple with the faster 48 us ramp is available as
`LR2021_PROFILE_NICERF_F33_2G4_US915_MAX`.

## Adding A New LR2021 Module

Start by writing a `Lr2021Profile`. Do not start by changing command opcodes.

You need to know:

- Power rail voltage and maximum TX current.
- Whether the module has TCXO, crystal, or externally supplied reference.
- TCXO voltage and startup timeout if `SetTcxoMode` is required.
- Regulator mode expected by the reference design.
- IRQ DIO number and pull mode, if IRQ routing is used.
- RF-switch DIOs and active states for LF/HF TX/RX.
- LF vs HF PA path.
- Valid `SetPaConfig` tuple for the band and target power.
- Raw `SetTxParams` power semantics for the module.
- Maximum safe drive into any external FEM.
- RX boost setting.
- Calibration mask and front-end calibration policy.

`SetPaConfig` and `SetTxParams` must be a valid pair before `SetTx`. LR2021 can accept both setup commands and still reject `SetTx` with `PERR` later if the global TX path is invalid.

## Important Interop Note

LR2021 uses a one-byte LoRa sync word. If you are porting from SX126x, do not copy the two-byte register value blindly:

```text
SX126x private sync register: 0x1424 -> LR2021 sync byte: 0x12
SX126x public sync register:  0x3444 -> LR2021 sync byte: 0x34
```

## References

- Semtech LR2021 product page:
  <https://www.semtech.com/products/wireless-rf/lora-plus/lr2021>
- Semtech LR2021 datasheet mirror:
  <https://www.mouser.com/pdfDocs/61979758LR2021_V1_1_datasheet.pdf>
- NiceRF LoRa2021F33-2G4:
  <https://www.nicerf.com/lora-module/lora2021f33-2g4.html>
- RadioLib LR2021 driver:
  <https://github.com/jgromes/RadioLib/tree/master/src/modules/LR2021>
- RadioLib LR2021 PA optimization:
  <https://github.com/jgromes/RadioLib/pull/1768>
- RadioLib LR2021 bring-up notes:
  <https://github.com/jgromes/RadioLib/issues/1740>
