#![allow(dead_code)]

use embedded_hal::delay::DelayNs;
use embedded_hal::digital::{InputPin, OutputPin};
use embedded_hal::spi::SpiDevice;
use muninn_lr2021::{
    LR2021_PROFILE_NICERF_F33_2G4_US915_ABSOLUTE_MAX, Lr2021Config, Lr2021Error, Lr2021Radio,
};

async fn init_nicerf_f33_us915<SPI, RESET, BUSY, DELAY>(
    spi: SPI,
    reset: RESET,
    busy: BUSY,
    delay: DELAY,
) -> Result<Lr2021Radio<SPI, RESET, BUSY, DELAY>, Lr2021Error>
where
    SPI: SpiDevice<u8>,
    RESET: OutputPin,
    BUSY: InputPin,
    DELAY: DelayNs,
{
    let config = Lr2021Config {
        freq_hz: 910_525_000,
        preamble_len: 16,
        sync_word: 0x12,
        iq_inverted: false,
        use_tcxo: true,
    };

    Lr2021Radio::new_with_profile(
        spi,
        reset,
        busy,
        delay,
        LR2021_PROFILE_NICERF_F33_2G4_US915_ABSOLUTE_MAX,
        config,
        30,
    )
    .await
}

fn main() {}
