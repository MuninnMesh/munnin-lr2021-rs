use crate::op::{
    CALIBRATE_ALL, DIO_SLEEP_PULL_AUTO, DIO_SLEEP_PULL_UP, LFCLK_RC, PA_HF_DUTY_UNUSED,
    PA_LF_MODE_FSM, PA_RAMP_48U, PA_RAMP_128U, PA_SEL_LF, RX_BOOST_LF, RX_BOOST_LF_MAX, RX_PATH_LF,
    TCXO_VOLTAGE_3V3,
};

#[derive(Clone, Copy)]
/// TCXO startup settings for an LR2021 module profile.
pub struct Lr2021TcxoProfile {
    /// Human-readable voltage label used in logs.
    pub label: &'static str,
    /// LR2021 `SetTcxoMode` voltage selector.
    pub voltage: u8,
    /// LR2021 TCXO startup timeout field.
    pub startup_ticks: u32,
    /// Host-side settling delay after `SetTcxoMode`.
    pub host_delay_ms: u32,
}

#[derive(Clone, Copy)]
/// LR2021 internal DIO RF-switch routing for a module profile.
pub struct Lr2021RfSwitchProfile {
    /// Internal LR2021 DIO line to configure.
    pub dio: u8,
    /// DIO sleep pull selector.
    pub pull: u8,
    /// Assert this DIO for high-frequency TX.
    pub tx_hf: bool,
    /// Assert this DIO for high-frequency RX.
    pub rx_hf: bool,
    /// Assert this DIO for low-frequency TX.
    pub tx_lf: bool,
    /// Assert this DIO for low-frequency RX.
    pub rx_lf: bool,
    /// Assert this DIO in standby.
    pub standby: bool,
}

#[derive(Clone, Copy)]
/// PA tuple for `SetPaConfig`, `SetTxParams`, and `SelPa`.
pub struct Lr2021PaProfile {
    /// Profile name used in logs.
    pub name: &'static str,
    /// PA selector passed to `SelPa`.
    pub pa: u8,
    /// LF PA operating mode field.
    pub lf_mode: u8,
    /// LF PA duty-cycle field.
    pub lf_duty: u8,
    /// LF PA slice count field.
    pub lf_slices: u8,
    /// HF PA duty field. Kept for complete `SetPaConfig` payloads.
    pub hf_duty: u8,
    /// Raw `SetTxParams` power byte, interpreted by the active PA tuple.
    pub tx_power_raw: i8,
    /// Human-readable module output label in dBm.
    pub label_dbm: i8,
    /// `SetTxParams` ramp selector.
    pub ramp: u8,
    /// Where this tuple came from.
    pub source: &'static str,
}

#[derive(Clone, Copy)]
/// One entry from a generic LF PA power table.
pub struct Lr2021PaTableEntry {
    /// LF PA duty-cycle field.
    pub lf_duty: u8,
    /// LF PA slice count field.
    pub lf_slices: u8,
    /// Raw `SetTxParams` power byte.
    pub tx_power_raw: i8,
}

#[derive(Clone, Copy)]
/// Complete module profile used by the high-level LR2021 initializer.
pub struct Lr2021Profile {
    /// Profile name used in logs.
    pub name: &'static str,
    /// SPI clock used by board wrappers by default.
    pub spi_hz: u32,
    /// Whether to issue `SetRegMode(SIMO_NORMAL)`.
    pub use_dcdc: bool,
    /// Low-frequency clock source selector.
    pub lfclk: u8,
    /// Optional TCXO setup.
    pub tcxo: Option<Lr2021TcxoProfile>,
    /// Optional internal DIO used for IRQ routing.
    pub irq_dio: Option<u8>,
    /// IRQ DIO sleep pull selector.
    pub irq_pull: u8,
    /// RX path selector.
    pub rx_path: u8,
    /// RX boost selector.
    pub rx_boost: u8,
    /// Calibration mask passed to `Calibrate`.
    pub calibrate_mask: u8,
    /// Whether to run `CalibFrontEnd`.
    pub run_frontend_cal: bool,
    /// Optional RF-switch mapping.
    pub rf_switch: Option<Lr2021RfSwitchProfile>,
    /// PA and TX-power tuple.
    pub pa: Lr2021PaProfile,
    /// Continuous RX timeout field.
    pub rx_timeout_ticks: u32,
    /// TX timeout field.
    pub tx_timeout_ticks: u32,
    /// Host-side TX completion guard.
    pub tx_soft_timeout_ms: u32,
}

// RadioLib's May 2026 LR2021 PA optimization table for the generic LF PA.
// Entry 0 maps requested -9 dBm; entry N maps (-9 + N) dBm. This is reference
// data for bare/generic LR2021 modules. The NiceRF F33 profile below uses an
// external FEM and must remain a separate module-specific profile.
//
// Sources:
// - https://github.com/jgromes/RadioLib/pull/1768
// - https://github.com/jgromes/RadioLib/issues/1740
/// Minimum dBm covered by `RADIOLIB_LF_PA_TABLE`.
pub const RADIOLIB_LF_PA_MIN_DBM: i8 = -9;
/// Generic/bare LR2021 LF PA optimization table from RadioLib.
pub const RADIOLIB_LF_PA_TABLE: [Lr2021PaTableEntry; 32] = [
    Lr2021PaTableEntry {
        lf_duty: 1,
        lf_slices: 1,
        tx_power_raw: 8,
    },
    Lr2021PaTableEntry {
        lf_duty: 2,
        lf_slices: 2,
        tx_power_raw: 1,
    },
    Lr2021PaTableEntry {
        lf_duty: 2,
        lf_slices: 2,
        tx_power_raw: 3,
    },
    Lr2021PaTableEntry {
        lf_duty: 2,
        lf_slices: 2,
        tx_power_raw: 5,
    },
    Lr2021PaTableEntry {
        lf_duty: 1,
        lf_slices: 2,
        tx_power_raw: 13,
    },
    Lr2021PaTableEntry {
        lf_duty: 2,
        lf_slices: 1,
        tx_power_raw: 13,
    },
    Lr2021PaTableEntry {
        lf_duty: 2,
        lf_slices: 2,
        tx_power_raw: 11,
    },
    Lr2021PaTableEntry {
        lf_duty: 2,
        lf_slices: 2,
        tx_power_raw: 13,
    },
    Lr2021PaTableEntry {
        lf_duty: 3,
        lf_slices: 1,
        tx_power_raw: 12,
    },
    Lr2021PaTableEntry {
        lf_duty: 1,
        lf_slices: 1,
        tx_power_raw: 18,
    },
    Lr2021PaTableEntry {
        lf_duty: 1,
        lf_slices: 1,
        tx_power_raw: 20,
    },
    Lr2021PaTableEntry {
        lf_duty: 1,
        lf_slices: 1,
        tx_power_raw: 23,
    },
    Lr2021PaTableEntry {
        lf_duty: 1,
        lf_slices: 1,
        tx_power_raw: 27,
    },
    Lr2021PaTableEntry {
        lf_duty: 1,
        lf_slices: 1,
        tx_power_raw: 33,
    },
    Lr2021PaTableEntry {
        lf_duty: 1,
        lf_slices: 2,
        tx_power_raw: 26,
    },
    Lr2021PaTableEntry {
        lf_duty: 1,
        lf_slices: 2,
        tx_power_raw: 31,
    },
    Lr2021PaTableEntry {
        lf_duty: 1,
        lf_slices: 3,
        tx_power_raw: 27,
    },
    Lr2021PaTableEntry {
        lf_duty: 1,
        lf_slices: 1,
        tx_power_raw: 37,
    },
    Lr2021PaTableEntry {
        lf_duty: 1,
        lf_slices: 2,
        tx_power_raw: 40,
    },
    Lr2021PaTableEntry {
        lf_duty: 2,
        lf_slices: 1,
        tx_power_raw: 38,
    },
    Lr2021PaTableEntry {
        lf_duty: 2,
        lf_slices: 2,
        tx_power_raw: 39,
    },
    Lr2021PaTableEntry {
        lf_duty: 2,
        lf_slices: 4,
        tx_power_raw: 40,
    },
    Lr2021PaTableEntry {
        lf_duty: 2,
        lf_slices: 7,
        tx_power_raw: 41,
    },
    Lr2021PaTableEntry {
        lf_duty: 3,
        lf_slices: 2,
        tx_power_raw: 39,
    },
    Lr2021PaTableEntry {
        lf_duty: 3,
        lf_slices: 3,
        tx_power_raw: 39,
    },
    Lr2021PaTableEntry {
        lf_duty: 3,
        lf_slices: 6,
        tx_power_raw: 38,
    },
    Lr2021PaTableEntry {
        lf_duty: 4,
        lf_slices: 3,
        tx_power_raw: 37,
    },
    Lr2021PaTableEntry {
        lf_duty: 4,
        lf_slices: 5,
        tx_power_raw: 37,
    },
    Lr2021PaTableEntry {
        lf_duty: 4,
        lf_slices: 7,
        tx_power_raw: 38,
    },
    Lr2021PaTableEntry {
        lf_duty: 5,
        lf_slices: 3,
        tx_power_raw: 37,
    },
    Lr2021PaTableEntry {
        lf_duty: 5,
        lf_slices: 6,
        tx_power_raw: 37,
    },
    Lr2021PaTableEntry {
        lf_duty: 6,
        lf_slices: 7,
        tx_power_raw: 35,
    },
];

/// Build a generic LF PA profile for a requested conducted output power.
pub fn generic_lf_pa_profile(power_dbm: i8) -> Option<Lr2021PaProfile> {
    let index = power_dbm.checked_sub(RADIOLIB_LF_PA_MIN_DBM)? as usize;
    let entry = *RADIOLIB_LF_PA_TABLE.get(index)?;
    Some(Lr2021PaProfile {
        name: "generic_radiolib_lf_pa_table",
        pa: PA_SEL_LF,
        lf_mode: PA_LF_MODE_FSM,
        lf_duty: entry.lf_duty,
        lf_slices: entry.lf_slices,
        hf_duty: PA_HF_DUTY_UNUSED,
        tx_power_raw: entry.tx_power_raw,
        label_dbm: power_dbm,
        ramp: PA_RAMP_48U,
        source: "RadioLib LR2021 LF PA optimization table",
    })
}

/// Conservative profile used by `Lr2021Radio::new`.
///
/// Production board crates should prefer `Lr2021Radio::new_with_profile` and
/// pass a profile that matches the physical module. The default is intentionally
/// a low-power generic LF profile so a bare LR2021 board does not accidentally
/// inherit the NiceRF high-power FEM settings.
pub const LR2021_DEFAULT_PROFILE: Lr2021Profile = LR2021_PROFILE_GENERIC_LF_LOW_POWER;

/// SPI speed requested by the conservative default profile.
pub const fn default_spi_hz() -> u32 {
    LR2021_DEFAULT_PROFILE.spi_hz
}

/// NiceRF F33 demo-code derived US915 max-power profile.
pub const LR2021_PROFILE_NICERF_F33_2G4_US915_MAX: Lr2021Profile = Lr2021Profile {
    name: "NiceRF LoRa2021F33-2G4 US915 max-power",
    spi_hz: 8_000_000,
    use_dcdc: true,
    lfclk: LFCLK_RC,
    tcxo: Some(Lr2021TcxoProfile {
        label: "3.3V",
        voltage: TCXO_VOLTAGE_3V3,
        startup_ticks: 64_000,
        host_delay_ms: 20,
    }),
    irq_dio: Some(9),
    irq_pull: DIO_SLEEP_PULL_UP,
    rx_path: RX_PATH_LF,
    rx_boost: RX_BOOST_LF_MAX,
    calibrate_mask: CALIBRATE_ALL,
    run_frontend_cal: true,
    rf_switch: Some(Lr2021RfSwitchProfile {
        dio: 6,
        pull: DIO_SLEEP_PULL_AUTO,
        tx_hf: false,
        rx_hf: false,
        tx_lf: true,
        rx_lf: false,
        standby: false,
    }),
    pa: Lr2021PaProfile {
        name: "nicerf_us915_max_30dbm",
        pa: PA_SEL_LF,
        lf_mode: PA_LF_MODE_FSM,
        lf_duty: 2,
        lf_slices: 7,
        hf_duty: PA_HF_DUTY_UNUSED,
        tx_power_raw: 44,
        label_dbm: 30,
        ramp: PA_RAMP_48U,
        source: "NiceRF F33 demo/power table",
    },
    rx_timeout_ticks: 0x00FF_FFFF,
    tx_timeout_ticks: 0,
    tx_soft_timeout_ms: 6_500,
};

/// Field-tested Valhalla/NiceRF practical maximum profile.
///
/// Uses maximum module TxPower and maximum LF RX boost with the proven stable
/// US915 PA tuple. The NiceRF demo's 7/6 PA tuple hangs BUSY when paired with
/// raw 44 on this module.
pub const LR2021_PROFILE_NICERF_F33_2G4_US915_ABSOLUTE_MAX: Lr2021Profile = Lr2021Profile {
    name: "NiceRF LoRa2021F33-2G4 US915 practical-max rxboost7",
    spi_hz: 8_000_000,
    use_dcdc: true,
    lfclk: LFCLK_RC,
    tcxo: Some(Lr2021TcxoProfile {
        label: "3.3V",
        voltage: TCXO_VOLTAGE_3V3,
        startup_ticks: 64_000,
        host_delay_ms: 20,
    }),
    irq_dio: Some(9),
    irq_pull: DIO_SLEEP_PULL_UP,
    rx_path: RX_PATH_LF,
    rx_boost: RX_BOOST_LF_MAX,
    calibrate_mask: CALIBRATE_ALL,
    run_frontend_cal: true,
    rf_switch: Some(Lr2021RfSwitchProfile {
        dio: 6,
        pull: DIO_SLEEP_PULL_AUTO,
        tx_hf: false,
        rx_hf: false,
        tx_lf: true,
        rx_lf: false,
        standby: false,
    }),
    pa: Lr2021PaProfile {
        name: "nicerf_us915_max_30dbm_pa27_rxboost7",
        pa: PA_SEL_LF,
        lf_mode: PA_LF_MODE_FSM,
        lf_duty: 2,
        lf_slices: 7,
        hf_duty: PA_HF_DUTY_UNUSED,
        tx_power_raw: 44,
        label_dbm: 30,
        ramp: PA_RAMP_128U,
        source: "NiceRF F33 US915 maximum module power + stable PA tuple + RX boost 7",
    },
    rx_timeout_ticks: 0x00FF_FFFF,
    tx_timeout_ticks: 0,
    tx_soft_timeout_ms: 6_500,
};

/// Generic low-power LF profile template for bare LR2021 modules.
pub const LR2021_PROFILE_GENERIC_LF_LOW_POWER: Lr2021Profile = Lr2021Profile {
    name: "Generic LR2021 LF low-power template",
    spi_hz: 4_000_000,
    use_dcdc: true,
    lfclk: LFCLK_RC,
    tcxo: None,
    irq_dio: None,
    irq_pull: DIO_SLEEP_PULL_UP,
    rx_path: RX_PATH_LF,
    rx_boost: RX_BOOST_LF,
    calibrate_mask: CALIBRATE_ALL,
    run_frontend_cal: true,
    rf_switch: None,
    pa: Lr2021PaProfile {
        name: "generic_lf_0dbm",
        pa: PA_SEL_LF,
        lf_mode: PA_LF_MODE_FSM,
        lf_duty: 1,
        lf_slices: 1,
        hf_duty: PA_HF_DUTY_UNUSED,
        tx_power_raw: 18,
        label_dbm: 0,
        ramp: PA_RAMP_48U,
        source: "RadioLib/Semtech LF PA table template",
    },
    rx_timeout_ticks: 0x00FF_FFFF,
    tx_timeout_ticks: 0,
    tx_soft_timeout_ms: 6_500,
};
