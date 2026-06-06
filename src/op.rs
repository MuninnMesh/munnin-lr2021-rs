//! LR2021 command and status constants.

/// LR2021 no-op command. Also useful for reading the previous command status.
pub const CMD_NOP: u16 = 0x0000;
/// Read bytes from the RX FIFO.
pub const CMD_READ_RX_FIFO: u16 = 0x0001;
/// Write bytes to the TX FIFO.
pub const CMD_WRITE_TX_FIFO: u16 = 0x0002;
/// Enter standby mode.
pub const CMD_SET_STANDBY: u16 = 0x0128;
/// Start RX.
pub const CMD_SET_RX: u16 = 0x020C;
/// Start TX.
pub const CMD_SET_TX: u16 = 0x020D;
/// Select fallback mode after RX/TX.
pub const CMD_SET_RX_TX_FALLBACK_MODE: u16 = 0x0206;
/// Read packet length after RX.
pub const CMD_GET_RX_PKT_LENGTH: u16 = 0x0212;
/// Configure the internal regulator/SIMO mode.
pub const CMD_SET_REG_MODE: u16 = 0x0121;
/// Run calibration blocks.
pub const CMD_CALIBRATE: u16 = 0x0122;
/// Calibrate the RF front end for a band.
pub const CMD_CALIB_FRONT_END: u16 = 0x0123;
/// Read status.
pub const CMD_GET_STATUS: u16 = 0x0100;
/// Read firmware version.
pub const CMD_GET_VERSION: u16 = 0x0101;
/// Clear device errors.
pub const CMD_CLEAR_ERRORS: u16 = 0x0111;
/// Read device errors.
pub const CMD_GET_ERRORS: u16 = 0x0110;
/// Configure a DIO function.
pub const CMD_SET_DIO_FUNCTION: u16 = 0x0112;
/// Configure DIO-controlled RF switch states.
pub const CMD_SET_DIO_RF_SWITCH_CONFIG: u16 = 0x0113;
/// Route IRQs to a DIO.
pub const CMD_SET_DIO_IRQ_CONFIG: u16 = 0x0115;
/// Clear IRQ bits.
pub const CMD_CLEAR_IRQ: u16 = 0x0116;
/// Read and clear IRQ bits.
pub const CMD_GET_AND_CLEAR_IRQ_STATUS: u16 = 0x0117;
/// Read TX FIFO level.
pub const CMD_GET_TX_FIFO_LEVEL: u16 = 0x011D;
/// Clear RX FIFO.
pub const CMD_CLEAR_RX_FIFO: u16 = 0x011E;
/// Clear TX FIFO.
pub const CMD_CLEAR_TX_FIFO: u16 = 0x011F;
/// Configure low-frequency clock source.
pub const CMD_CFG_LF_CLK: u16 = 0x0118;
/// Enable and time TCXO startup.
pub const CMD_SET_TCXO_MODE: u16 = 0x0120;
/// Masked write to LR2021 register memory.
pub const CMD_WRITE_REGMEM32_MASK: u16 = 0x0105;
/// Set RF frequency.
pub const CMD_SET_RF_FREQUENCY: u16 = 0x0200;
/// Select RX RF path and boost mode.
pub const CMD_SET_RX_PATH: u16 = 0x0201;
/// Read instantaneous RSSI.
pub const CMD_GET_RSSI_INST: u16 = 0x020B;
/// Configure PA route and LF/HF PA geometry.
pub const CMD_SET_PA_CONFIG: u16 = 0x0202;
/// Configure raw TX power and ramp.
pub const CMD_SET_TX_PARAMS: u16 = 0x0203;
/// Select the active PA.
pub const CMD_SEL_PA: u16 = 0x020F;
/// Select packet type.
pub const CMD_SET_PACKET_TYPE: u16 = 0x0207;
/// Read packet type.
pub const CMD_GET_PACKET_TYPE: u16 = 0x0208;
/// Configure LoRa modulation params.
pub const CMD_SET_LORA_MODULATION_PARAMS: u16 = 0x0220;
/// Configure LoRa packet params.
pub const CMD_SET_LORA_PACKET_PARAMS: u16 = 0x0221;
/// Configure LoRa sync word.
pub const CMD_SET_LORA_SYNCWORD: u16 = 0x0223;
/// Read LoRa packet status after RX.
pub const CMD_GET_LORA_PACKET_STATUS: u16 = 0x022A;

/// Standby RC mode selector.
pub const STANDBY_RC: u8 = 0x00;
/// RX/TX fallback to standby RC.
pub const FALLBACK_STBY_RC: u8 = 0x01;
/// Calibration mask used by RadioLib/NiceRF for current bring-up.
pub const CALIBRATE_ALL: u8 = 0x6F;
/// DIO function selector for IRQ output.
pub const DIO_FUNCTION_IRQ: u8 = 0x01;
/// DIO function selector for RF switch control.
pub const DIO_FUNCTION_RF_SWITCH: u8 = 0x02;
/// DIO sleep pull-up selector.
pub const DIO_SLEEP_PULL_UP: u8 = 0x02;
/// DIO automatic sleep pull selector.
pub const DIO_SLEEP_PULL_AUTO: u8 = 0x03;
/// LF RC clock source.
pub const LFCLK_RC: u8 = 0x00;
/// LR2021 LoRa packet type selector.
pub const PACKET_TYPE_LORA: u8 = 0x00;
/// Sub-GHz/LF RX path selector.
pub const RX_PATH_LF: u8 = 0x00;
/// Default LF RX boost selector.
pub const RX_BOOST_LF: u8 = 0x00;
/// Maximum LF RX boost selector used by the field-tested NiceRF profile.
pub const RX_BOOST_LF_MAX: u8 = 0x07;
/// LR2021 BW selector for 62.5 kHz LoRa.
pub const LORA_BW_62: u8 = 0x03;
/// LoRa spreading factor 7.
pub const LORA_SF7: u8 = 7;
/// LoRa coding rate 4/5.
pub const LORA_CR_4_5: u8 = 0x01;
/// Explicit LDRO disabled selector.
pub const LORA_LDRO_DISABLED: u8 = 0x00;
/// Explicit header selector.
pub const LORA_HEADER_EXPLICIT: u8 = 0x00;
/// CRC enabled flag.
pub const LORA_CRC_ENABLED: u8 = 0x02;
/// Standard IQ flag.
pub const LORA_IQ_STANDARD: u8 = 0x00;
/// Inverted IQ flag.
pub const LORA_IQ_INVERTED: u8 = 0x01;
/// Register address for LoRa extended frequency-error mode.
pub const LR2021_LORA_FREQ_ERROR_MODE_ADDR: u32 = 0x00F3_0A2C;
/// Register mask for LoRa frequency-error mode.
pub const LR2021_LORA_FREQ_ERROR_MODE_MASK: u32 = 3 << 16;
/// Extended LoRa frequency-error mode value.
pub const LR2021_LORA_FREQ_ERROR_MODE_EXTENDED: u32 = 1 << 16;
/// TCXO voltage selector for 3.3 V.
pub const TCXO_VOLTAGE_3V3: u8 = 0x07;
/// SIMO normal regulator mode selector.
pub const REG_MODE_SIMO_NORMAL: u8 = 0x02;
/// TX ramp selector for 48 us.
pub const PA_RAMP_48U: u8 = 0x05;
/// TX ramp selector for 128 us.
pub const PA_RAMP_128U: u8 = 0x0A;
/// LF PA selector.
pub const PA_SEL_LF: u8 = 0x00;
/// LF PA FSM mode selector.
pub const PA_LF_MODE_FSM: u8 = 0x00;
/// HF duty placeholder used when configuring LF PA.
pub const PA_HF_DUTY_UNUSED: u8 = 0x10;
/// Blocking command BUSY timeout.
pub const CMD_BUSY_TIMEOUT_US: u32 = 20_000;
/// Previous command failed status.
pub const CMD_STATUS_FAIL: u8 = 0x00;
/// Previous command parameter/state rejection status.
pub const CMD_STATUS_PERR: u8 = 0x01;

/// HF oscillator start error.
pub const LR2021_ERR_HF_XOSC_START: u16 = 1 << 0;
/// LF oscillator start error.
pub const LR2021_ERR_LF_XOSC_START: u16 = 1 << 1;
/// PLL lock error.
pub const LR2021_ERR_PLL_LOCK: u16 = 1 << 2;
/// LF RC calibration error.
pub const LR2021_ERR_LF_RC_CALIB: u16 = 1 << 3;
/// HF RC calibration error.
pub const LR2021_ERR_HF_RC_CALIB: u16 = 1 << 4;
/// PLL calibration error.
pub const LR2021_ERR_PLL_CALIB: u16 = 1 << 5;
/// AAF calibration error.
pub const LR2021_ERR_AAF_CALIB: u16 = 1 << 6;
/// Image calibration error.
pub const LR2021_ERR_IMG_CALIB: u16 = 1 << 7;
/// Chip busy error.
pub const LR2021_ERR_CHIP_BUSY: u16 = 1 << 8;
/// RX frequency has no front-end calibration.
pub const LR2021_ERR_RXFREQ_NO_FE_CAL: u16 = 1 << 9;
/// Measurement-unit ADC calibration error.
pub const LR2021_ERR_MEAS_UNIT_ADC_CALIB: u16 = 1 << 10;
/// PA offset calibration error.
pub const LR2021_ERR_PA_OFFSET_CALIB: u16 = 1 << 11;
/// PPF calibration error.
pub const LR2021_ERR_PPF_CALIB: u16 = 1 << 12;
/// SRC calibration error.
pub const LR2021_ERR_SRC_CALIB: u16 = 1 << 13;
/// SRC saturation error.
pub const LR2021_ERR_SRC_SATURATION: u16 = 1 << 14;
/// SRC tolerance error.
pub const LR2021_ERR_SRC_TOLERANCE: u16 = 1 << 15;

/// Device errors ignored as sticky/non-fatal for the active profile.
pub const IGNORED_STICKY_DEVICE_ERRORS: u16 = LR2021_ERR_HF_XOSC_START;
/// Mask of known LR2021 device-error bits.
pub const LR2021_KNOWN_DEVICE_ERRORS: u16 = LR2021_ERR_HF_XOSC_START
    | LR2021_ERR_LF_XOSC_START
    | LR2021_ERR_PLL_LOCK
    | LR2021_ERR_LF_RC_CALIB
    | LR2021_ERR_HF_RC_CALIB
    | LR2021_ERR_PLL_CALIB
    | LR2021_ERR_AAF_CALIB
    | LR2021_ERR_IMG_CALIB
    | LR2021_ERR_CHIP_BUSY
    | LR2021_ERR_RXFREQ_NO_FE_CAL
    | LR2021_ERR_MEAS_UNIT_ADC_CALIB
    | LR2021_ERR_PA_OFFSET_CALIB
    | LR2021_ERR_PPF_CALIB
    | LR2021_ERR_SRC_CALIB
    | LR2021_ERR_SRC_SATURATION
    | LR2021_ERR_SRC_TOLERANCE;

/// LoRa header CRC error IRQ.
pub const IRQ_LORA_HDR_CRC_ERROR: u32 = 1 << 9;
/// Generic error IRQ.
pub const IRQ_ERROR: u32 = 1 << 16;
/// Command error IRQ.
pub const IRQ_CMD_ERROR: u32 = 1 << 17;
/// RX done IRQ.
pub const IRQ_RX_DONE: u32 = 1 << 18;
/// TX done IRQ.
pub const IRQ_TX_DONE: u32 = 1 << 19;
/// Timeout IRQ.
pub const IRQ_TIMEOUT: u32 = 1 << 21;
/// CRC error IRQ.
pub const IRQ_CRC_ERROR: u32 = 1 << 22;
/// Packet length error IRQ.
pub const IRQ_LEN_ERROR: u32 = 1 << 23;
/// All IRQ bits.
pub const IRQ_ALL: u32 = 0xFFFF_FFFF;
/// IRQ mask used during continuous RX.
pub const IRQ_RX_MASK: u32 = IRQ_RX_DONE
    | IRQ_TIMEOUT
    | IRQ_CRC_ERROR
    | IRQ_LEN_ERROR
    | IRQ_LORA_HDR_CRC_ERROR
    | IRQ_ERROR
    | IRQ_CMD_ERROR;
/// IRQ mask used during TX.
pub const IRQ_TX_MASK: u32 = IRQ_TX_DONE | IRQ_TIMEOUT | IRQ_ERROR | IRQ_CMD_ERROR;

#[derive(Clone, Copy)]
/// Decoded LR2021 LoRa packet-status response.
pub struct Lr2021LoRaPacketStatus {
    /// Packet length reported by the modem.
    pub packet_len: u8,
    /// Coding-rate status nibble.
    pub coding_rate: u8,
    /// Whether CRC was enabled for the packet.
    pub has_crc: bool,
    /// Packet RSSI in dBm.
    pub rssi_dbm: i16,
    /// Signal RSSI in dBm.
    pub signal_rssi_dbm: i16,
    /// Packet SNR in tenths of a dB.
    pub snr_tenth_db: i16,
}

/// Extract the previous command-status field from a status word.
pub fn status_command_status(status: u16) -> u8 {
    ((status_byte0(status) >> 1) & 0x07) as u8
}

/// Extract the chip-mode field from a status word.
pub fn status_chip_mode(status: u16) -> u8 {
    (status & 0x0007) as u8
}

/// High status byte.
pub fn status_byte0(status: u16) -> u8 {
    (status >> 8) as u8
}

/// Low status byte.
pub fn status_byte1(status: u16) -> u8 {
    status as u8
}

/// Human-readable command-status label.
pub fn status_command_status_label(status: u16) -> &'static str {
    match status_command_status(status) {
        CMD_STATUS_FAIL => "FAIL",
        CMD_STATUS_PERR => "PERR",
        2 => "OK",
        3 => "DATA",
        _ => "UNKNOWN",
    }
}

/// Human-readable chip-mode label.
pub fn status_chip_mode_label(status: u16) -> &'static str {
    match status_chip_mode(status) {
        1 => "STBY_RC",
        2 => "STBY_XOSC",
        3 => "FS",
        4 => "RX",
        5 => "TX",
        _ => "UNKNOWN",
    }
}

/// Whether the status word reports command failure/rejection.
pub fn status_is_command_error(status: u16) -> bool {
    matches!(
        status_command_status(status),
        CMD_STATUS_FAIL | CMD_STATUS_PERR
    )
}

/// Return a payload byte or zero when the index is out of range.
pub fn payload_byte(payload: &[u8], index: usize) -> u8 {
    payload.get(index).copied().unwrap_or(0)
}
