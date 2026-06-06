use core::cmp::min;

use embassy_time::{Duration, Instant, Timer};
use embedded_hal::delay::DelayNs;
use embedded_hal::digital::{InputPin, OutputPin};
use embedded_hal::spi::{Operation, SpiDevice};

use crate::op::*;
use crate::profile::{
    LR2021_DEFAULT_PROFILE, Lr2021PaProfile, Lr2021Profile, Lr2021RfSwitchProfile,
    Lr2021TcxoProfile,
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
/// Driver-level error for LR2021 operations.
pub enum Lr2021Error {
    /// The chip did not identify as the supported LR2021 firmware.
    InitFailed,
    /// SPI or GPIO access failed.
    DeviceIo,
    /// BUSY stayed asserted longer than the command timeout.
    BusyTimeout,
    /// Payload length or command payload size was invalid.
    InvalidPayload,
    /// TX did not complete within the configured soft timeout.
    TxTimeout,
    /// The chip synchronously rejected the previous command.
    CommandRejected,
}

#[derive(Clone, Copy, Debug)]
/// Protocol-independent LoRa configuration applied during radio init.
pub struct Lr2021Config {
    /// RF center frequency in Hz.
    pub freq_hz: u32,
    /// LoRa preamble length in symbols.
    pub preamble_len: u16,
    /// Single-byte LR2021 LoRa sync word.
    pub sync_word: u8,
    /// Whether RX/TX should use inverted IQ.
    pub iq_inverted: bool,
    /// Whether the active module profile should issue `SetTcxoMode`.
    pub use_tcxo: bool,
}

impl Lr2021Config {
    /// Build a default explicit-header LoRa config for the given PHY.
    pub const fn new(freq_hz: u32, preamble_len: u16, sync_word: u8) -> Self {
        Self {
            freq_hz,
            preamble_len,
            sync_word,
            iq_inverted: false,
            use_tcxo: true,
        }
    }
}

/// Raw LR2021 RX packet plus LoRa packet status.
pub struct Lr2021RxPacket {
    /// Packet bytes read from the LR2021 RX FIFO.
    pub payload: [u8; 255],
    /// Number of valid bytes in `payload`.
    pub len: usize,
    /// Packet RSSI in dBm.
    pub rssi_dbm: i16,
    /// Signal RSSI in dBm.
    pub signal_rssi_dbm: i16,
    /// Packet SNR in tenths of a dB.
    pub snr_tenth_db: i16,
    /// LR2021 LoRa coding-rate status nibble.
    pub coding_rate: u8,
    /// Whether the packet status reports CRC enabled.
    pub has_crc: bool,
    /// IRQ flags associated with this receive event.
    pub irq: u32,
}

#[derive(Clone, Copy, Debug, Default)]
/// Rolling radio health and last-packet statistics.
pub struct Lr2021Stats {
    /// Successfully returned RX packets.
    pub rx_frames: u32,
    /// RX CRC error count.
    pub rx_crc_error: u32,
    /// RX timeout count.
    pub rx_timeout: u32,
    /// LoRa header/length error count.
    pub rx_header_error: u32,
    /// Last packet RSSI in dBm.
    pub last_rssi_dbm: i16,
    /// Last signal RSSI in dBm.
    pub last_signal_rssi_dbm: i16,
    /// Last packet SNR in tenths of a dB.
    pub last_snr_tenth_db: i16,
    /// Last packet length reported by LR2021 status.
    pub last_lora_packet_len: u8,
    /// Last packet coding-rate status nibble.
    pub last_lora_cr: u8,
    /// Last packet CRC-status flag.
    pub last_lora_crc: bool,
    /// Whether LoRa packet-status fields are populated.
    pub has_lora_packet_status: bool,
    /// Last profile-applied module output power label in dBm.
    pub last_applied_tx_power_dbm: Option<i8>,
    /// Rolling minimum instantaneous RSSI sample in dBm.
    pub last_noise_floor_dbm: i16,
    /// Last instantaneous RSSI sample in dBm.
    pub last_rssi_inst_dbm: i16,
    /// Whether instantaneous RSSI has been sampled.
    pub has_rssi_inst: bool,
    /// Last decoded LR2021 chip mode.
    pub chip_mode: u8,
    /// Accumulated LR2021 device-error bits since last stats read.
    pub device_errors: u16,
}

/// LR2021 radio driver over generic embedded-hal SPI/GPIO/delay traits.
pub struct Lr2021Radio<SPI, RESET, BUSY, DELAY> {
    spi: SPI,
    reset: RESET,
    busy: BUSY,
    delay: DELAY,
    profile: Lr2021Profile,
    config: Lr2021Config,
    requested_tx_power_dbm: i8,
    rx_frames: u32,
    rx_crc_error: u32,
    rx_timeout: u32,
    rx_header_error: u32,
    tx_timeout: u32,
    /// Last successful TX airtime in milliseconds.
    pub last_tx_airtime_ms: u32,
    last_rssi_dbm: i16,
    last_signal_rssi_dbm: i16,
    last_snr_tenth_db: i16,
    last_lora_packet_len: u8,
    last_lora_cr: u8,
    last_lora_crc: bool,
    has_lora_packet_status: bool,
    last_applied_tx_power_dbm: Option<i8>,
    noise_floor_ring: [i16; 60],
    noise_floor_ring_cursor: u8,
    noise_floor_ring_len: u8,
    last_noise_floor_dbm: i16,
    last_rssi_inst_dbm: i16,
    has_rssi_inst: bool,
    chip_mode: u8,
    device_errors: u16,
}

impl<SPI, RESET, BUSY, DELAY> Lr2021Radio<SPI, RESET, BUSY, DELAY>
where
    SPI: SpiDevice<u8>,
    RESET: OutputPin,
    BUSY: InputPin,
    DELAY: DelayNs,
{
    /// Reset, configure, and start a driver instance.
    pub async fn new(
        spi: SPI,
        reset: RESET,
        busy: BUSY,
        delay: DELAY,
        config: Lr2021Config,
        requested_tx_power_dbm: i8,
    ) -> Result<Self, Lr2021Error> {
        Self::new_with_profile(
            spi,
            reset,
            busy,
            delay,
            LR2021_DEFAULT_PROFILE,
            config,
            requested_tx_power_dbm,
        )
        .await
    }

    /// Reset, configure, and start a driver instance with an explicit module profile.
    ///
    /// Use this constructor for real boards. The profile carries module-level
    /// electrical facts: TCXO voltage, RF-switch DIOs, RX boost, PA tuple,
    /// regulator mode, IRQ routing, and timeouts.
    pub async fn new_with_profile(
        spi: SPI,
        reset: RESET,
        busy: BUSY,
        delay: DELAY,
        profile: Lr2021Profile,
        config: Lr2021Config,
        requested_tx_power_dbm: i8,
    ) -> Result<Self, Lr2021Error> {
        let mut radio = Self {
            spi,
            reset,
            busy,
            delay,
            profile,
            config,
            requested_tx_power_dbm,
            rx_frames: 0,
            rx_crc_error: 0,
            rx_timeout: 0,
            rx_header_error: 0,
            tx_timeout: 0,
            last_tx_airtime_ms: 0,
            last_rssi_dbm: i16::MIN,
            last_signal_rssi_dbm: i16::MIN,
            last_snr_tenth_db: 0,
            last_lora_packet_len: 0,
            last_lora_cr: 0,
            last_lora_crc: false,
            has_lora_packet_status: false,
            last_applied_tx_power_dbm: None,
            noise_floor_ring: [0; 60],
            noise_floor_ring_cursor: 0,
            noise_floor_ring_len: 0,
            last_noise_floor_dbm: i16::MIN,
            last_rssi_inst_dbm: i16::MIN,
            has_rssi_inst: false,
            chip_mode: 0,
            device_errors: 0,
        };

        radio.configure().await?;
        Ok(radio)
    }

    async fn configure(&mut self) -> Result<(), Lr2021Error> {
        self.reset().await?;
        let (major, minor) = self.read_version().await?;
        log::info!(
            "LR2021 FW version {}.{} profile=\"{}\" spi={}Hz",
            major,
            minor,
            self.profile.name,
            self.profile.spi_hz,
        );

        let _ = self.clear_errors();
        self.device_errors = 0;
        self.set_standby()?;
        if self.profile.use_dcdc {
            self.set_reg_mode_simo_normal()?;
            self.check_previous_command("set_reg_mode_simo_normal")?;
        }
        self.cfg_lfclk(self.profile.lfclk)?;
        self.check_previous_command("cfg_lfclk")?;
        if self.config.use_tcxo {
            if let Some(tcxo) = self.profile.tcxo {
                self.set_tcxo(tcxo)?;
                self.check_previous_command("set_tcxo")?;
                Timer::after(Duration::from_millis(tcxo.host_delay_ms as u64)).await;
            } else {
                log::info!("LR2021 profile uses post-reset clock source; SetTcxoMode skipped");
            }
        }
        self.set_rx_tx_fallback_mode(FALLBACK_STBY_RC)?;
        self.clear_irq(IRQ_ALL)?;
        if let Some(dio) = self.profile.irq_dio {
            self.set_dio_function(dio, DIO_FUNCTION_IRQ, self.profile.irq_pull)?;
        }
        self.calibrate_all(self.profile.calibrate_mask).await?;
        self.check_previous_command_with_device_errors("calibrate")?;
        self.set_packet_type(PACKET_TYPE_LORA)?;
        self.check_previous_command("set_packet_type")?;
        self.log_packet_type("post-set-packet-type");
        if self.profile.run_frontend_cal {
            self.calibrate_front_end_current().await?;
            self.log_previous_command_status("calib_front_end");
            self.log_and_clear_init_errors("post-calib-front-end");
        }
        self.set_rf_frequency(self.config.freq_hz)?;
        self.check_previous_command("set_rf_frequency")?;
        self.set_rx_path(self.profile.rx_path, self.profile.rx_boost)?;
        if let Some(rf_switch) = self.profile.rf_switch {
            self.configure_rf_switch(rf_switch)?;
        }
        self.set_lora_modulation_params(LORA_SF7, LORA_BW_62, LORA_CR_4_5, LORA_LDRO_DISABLED)?;
        self.enable_lora_extended_frequency_error_mode()?;
        self.check_previous_command("enable_lora_extended_frequency_error_mode")?;
        self.set_lora_syncword(self.config.sync_word)?;
        self.set_lora_packet_params(255)?;
        let applied = self.apply_output_power(self.requested_tx_power_dbm)?;
        self.clear_rx_fifo()?;
        self.clear_tx_fifo()?;
        let _ = self.clear_errors();
        self.device_errors = 0;
        log::info!(
            "LR2021 ready freq={}Hz sf=7 bw=62.5k cr=4/5 preamble={} sync=0x{:02X} tx={}dBm \
             rx_boost={} profile=\"{}\"",
            self.config.freq_hz,
            self.config.preamble_len,
            self.config.sync_word,
            applied,
            self.profile.rx_boost,
            self.profile.pa.name,
        );
        Ok(())
    }

    async fn reset(&mut self) -> Result<(), Lr2021Error> {
        self.reset.set_low().map_err(|_| Lr2021Error::DeviceIo)?;
        Timer::after(Duration::from_millis(10)).await;
        self.reset.set_high().map_err(|_| Lr2021Error::DeviceIo)?;
        Timer::after(Duration::from_millis(300)).await;
        self.wait_busy_async(3000).await
    }

    async fn read_version(&mut self) -> Result<(u8, u8), Lr2021Error> {
        for _ in 0..10 {
            let mut version = [0u8; 2];
            if self.cmd_read(CMD_GET_VERSION, &[], &mut version).is_ok()
                && version[0] == 0x01
                && version[1] == 0x18
            {
                return Ok((version[0], version[1]));
            }
            Timer::after(Duration::from_millis(10)).await;
        }
        Err(Lr2021Error::InitFailed)
    }

    async fn calibrate_all(&mut self, mask: u8) -> Result<(), Lr2021Error> {
        log::info!("LR2021 calibration mask {:#04X}", mask);
        self.cmd_write(CMD_CALIBRATE, &[mask])?;
        Timer::after(Duration::from_millis(5)).await;
        self.wait_busy_async(250).await
    }

    async fn calibrate_front_end_current(&mut self) -> Result<(), Lr2021Error> {
        let freq = ((self.config.freq_hz + 2_000_000) / 4_000_000) as u16;
        let payload = [(freq >> 8) as u8, freq as u8, 0, 0, 0, 0];
        log::info!(
            "LR2021 CMD CalibFE lf_freq_word={:#06X} freq_nearest={}Hz payload={:02X} {:02X} \
             {:02X} {:02X} {:02X} {:02X}",
            freq,
            (freq as u32) * 4_000_000,
            payload[0],
            payload[1],
            payload[2],
            payload[3],
            payload[4],
            payload[5],
        );
        self.cmd_write(CMD_CALIB_FRONT_END, &payload)?;
        Timer::after(Duration::from_millis(5)).await;
        self.wait_busy_async(250).await
    }

    fn cmd_write(&mut self, cmd: u16, payload: &[u8]) -> Result<(), Lr2021Error> {
        self.wait_busy_blocking(CMD_BUSY_TIMEOUT_US)?;
        let cmd_buf = [(cmd >> 8) as u8, cmd as u8];
        if payload.is_empty() {
            self.spi
                .write(&cmd_buf)
                .map_err(|_| Lr2021Error::DeviceIo)?;
        } else {
            self.spi
                .transaction(&mut [Operation::Write(&cmd_buf), Operation::Write(payload)])
                .map_err(|_| Lr2021Error::DeviceIo)?;
        }
        self.wait_busy_blocking(CMD_BUSY_TIMEOUT_US)
    }

    fn cmd_read(
        &mut self,
        cmd: u16,
        request: &[u8],
        response: &mut [u8],
    ) -> Result<(), Lr2021Error> {
        if response.len() + 2 > 16 {
            return Err(Lr2021Error::InvalidPayload);
        }
        self.wait_busy_blocking(CMD_BUSY_TIMEOUT_US)?;
        let cmd_buf = [(cmd >> 8) as u8, cmd as u8];
        if request.is_empty() {
            self.spi
                .write(&cmd_buf)
                .map_err(|_| Lr2021Error::DeviceIo)?;
        } else {
            self.spi
                .transaction(&mut [Operation::Write(&cmd_buf), Operation::Write(request)])
                .map_err(|_| Lr2021Error::DeviceIo)?;
        }
        self.wait_busy_blocking(CMD_BUSY_TIMEOUT_US)?;

        let mut raw = [0u8; 16];
        let n = response.len() + 2;
        self.spi
            .transfer_in_place(&mut raw[..n])
            .map_err(|_| Lr2021Error::DeviceIo)?;
        response.copy_from_slice(&raw[2..n]);
        self.wait_busy_blocking(CMD_BUSY_TIMEOUT_US)
    }

    fn read_rx_fifo(&mut self, out: &mut [u8]) -> Result<(), Lr2021Error> {
        if out.is_empty() {
            return Ok(());
        }
        self.wait_busy_blocking(CMD_BUSY_TIMEOUT_US)?;
        let cmd_buf = [(CMD_READ_RX_FIFO >> 8) as u8, CMD_READ_RX_FIFO as u8];
        self.spi
            .transaction(&mut [Operation::Write(&cmd_buf), Operation::TransferInPlace(out)])
            .map_err(|_| Lr2021Error::DeviceIo)?;
        self.wait_busy_blocking(CMD_BUSY_TIMEOUT_US)
    }

    fn write_tx_fifo(&mut self, payload: &[u8]) -> Result<(), Lr2021Error> {
        let cmd_buf = [(CMD_WRITE_TX_FIFO >> 8) as u8, CMD_WRITE_TX_FIFO as u8];
        log::debug!(
            "LR2021 CMD WriteTxFifo len={} first={:02X} {:02X} {:02X} {:02X} last={:02X} {:02X} \
             {:02X} {:02X}",
            payload.len(),
            payload_byte(payload, 0),
            payload_byte(payload, 1),
            payload_byte(payload, 2),
            payload_byte(payload, 3),
            payload_byte(payload, payload.len().saturating_sub(4)),
            payload_byte(payload, payload.len().saturating_sub(3)),
            payload_byte(payload, payload.len().saturating_sub(2)),
            payload_byte(payload, payload.len().saturating_sub(1)),
        );
        self.wait_busy_blocking(CMD_BUSY_TIMEOUT_US)?;
        self.spi
            .transaction(&mut [Operation::Write(&cmd_buf), Operation::Write(payload)])
            .map_err(|_| Lr2021Error::DeviceIo)?;
        self.wait_busy_blocking(CMD_BUSY_TIMEOUT_US)
    }

    async fn wait_busy_async(&mut self, timeout_ms: u32) -> Result<(), Lr2021Error> {
        let start = Instant::now();
        while self.busy.is_high().map_err(|_| Lr2021Error::DeviceIo)? {
            if Instant::now().duration_since(start) >= Duration::from_millis(timeout_ms as u64) {
                return Err(Lr2021Error::BusyTimeout);
            }
            Timer::after(Duration::from_millis(1)).await;
        }
        Ok(())
    }

    fn wait_busy_blocking(&mut self, timeout_us: u32) -> Result<(), Lr2021Error> {
        for _ in 0..timeout_us {
            if self.busy.is_low().map_err(|_| Lr2021Error::DeviceIo)? {
                return Ok(());
            }
            self.delay.delay_us(1);
        }
        Err(Lr2021Error::BusyTimeout)
    }

    fn set_standby(&mut self) -> Result<(), Lr2021Error> {
        let _ = self.cmd_write(CMD_NOP, &[]);
        self.cmd_write(CMD_SET_STANDBY, &[STANDBY_RC])
    }

    fn set_rx_tx_fallback_mode(&mut self, mode: u8) -> Result<(), Lr2021Error> {
        self.cmd_write(CMD_SET_RX_TX_FALLBACK_MODE, &[mode])
    }

    fn set_reg_mode_simo_normal(&mut self) -> Result<(), Lr2021Error> {
        let payload = [REG_MODE_SIMO_NORMAL];
        log::info!("LR2021 CMD SetRegMode dcdc payload={:02X}", payload[0]);
        self.cmd_write(CMD_SET_REG_MODE, &payload)
    }

    fn cfg_lfclk(&mut self, source: u8) -> Result<(), Lr2021Error> {
        log::info!("LR2021 CMD CfgLfClk source={:#04X}", source);
        self.cmd_write(CMD_CFG_LF_CLK, &[source])
    }

    fn set_tcxo(&mut self, tcxo: Lr2021TcxoProfile) -> Result<(), Lr2021Error> {
        log::info!(
            "LR2021 CMD SetTcxoMode voltage={} raw={} host_delay_ms={}",
            tcxo.label,
            tcxo.startup_ticks,
            tcxo.host_delay_ms,
        );
        self.cmd_write(
            CMD_SET_TCXO_MODE,
            &[
                tcxo.voltage,
                (tcxo.startup_ticks >> 24) as u8,
                (tcxo.startup_ticks >> 16) as u8,
                (tcxo.startup_ticks >> 8) as u8,
                tcxo.startup_ticks as u8,
            ],
        )
    }

    fn set_dio_function(&mut self, dio: u8, func: u8, pull: u8) -> Result<(), Lr2021Error> {
        let payload = [dio, ((func & 0x0F) << 4) | (pull & 0x0F)];
        log::info!(
            "LR2021 CMD SetDioFunction dio={} func={:#04X} pull={:#04X} payload={:02X} {:02X}",
            dio,
            func,
            pull,
            payload[0],
            payload[1],
        );
        self.cmd_write(CMD_SET_DIO_FUNCTION, &payload)
    }

    fn set_dio_rf_switch_config(
        &mut self,
        dio: u8,
        tx_hf: bool,
        rx_hf: bool,
        tx_lf: bool,
        rx_lf: bool,
        standby: bool,
    ) -> Result<(), Lr2021Error> {
        let states = ((tx_hf as u8) << 4)
            | ((rx_hf as u8) << 3)
            | ((tx_lf as u8) << 2)
            | ((rx_lf as u8) << 1)
            | (standby as u8);
        log::info!(
            "LR2021 CMD SetDioRfSwitchConfig dio={} tx_hf={} rx_hf={} tx_lf={} rx_lf={} \
             standby={} payload={:02X} {:02X}",
            dio,
            tx_hf as u8,
            rx_hf as u8,
            tx_lf as u8,
            rx_lf as u8,
            standby as u8,
            dio,
            states,
        );
        self.cmd_write(CMD_SET_DIO_RF_SWITCH_CONFIG, &[dio, states])
    }

    fn configure_rf_switch(&mut self, rf_switch: Lr2021RfSwitchProfile) -> Result<(), Lr2021Error> {
        log::info!(
            "LR2021 configuring DIO{} as RF switch tx_lf={} rx_lf={} tx_hf={} rx_hf={} standby={}",
            rf_switch.dio,
            rf_switch.tx_lf as u8,
            rf_switch.rx_lf as u8,
            rf_switch.tx_hf as u8,
            rf_switch.rx_hf as u8,
            rf_switch.standby as u8,
        );
        self.set_dio_function(rf_switch.dio, DIO_FUNCTION_RF_SWITCH, rf_switch.pull)?;
        self.check_previous_command("set_dio_function rf_switch")?;
        self.set_dio_rf_switch_config(
            rf_switch.dio,
            rf_switch.tx_hf,
            rf_switch.rx_hf,
            rf_switch.tx_lf,
            rf_switch.rx_lf,
            rf_switch.standby,
        )?;
        self.check_previous_command("set_dio_rf_switch_config")?;
        Ok(())
    }

    fn set_dio_irq_config(&mut self, dio: u8, irq: u32) -> Result<(), Lr2021Error> {
        self.cmd_write(
            CMD_SET_DIO_IRQ_CONFIG,
            &[
                dio,
                (irq >> 24) as u8,
                (irq >> 16) as u8,
                (irq >> 8) as u8,
                irq as u8,
            ],
        )
    }

    fn clear_irq(&mut self, irq: u32) -> Result<(), Lr2021Error> {
        self.cmd_write(
            CMD_CLEAR_IRQ,
            &[
                (irq >> 24) as u8,
                (irq >> 16) as u8,
                (irq >> 8) as u8,
                irq as u8,
            ],
        )
    }

    fn get_and_clear_irq_status(&mut self) -> Result<u32, Lr2021Error> {
        let mut buf = [0u8; 4];
        self.cmd_read(CMD_GET_AND_CLEAR_IRQ_STATUS, &[], &mut buf)?;
        Ok(u32::from_be_bytes(buf))
    }

    fn get_errors(&mut self) -> Result<u16, Lr2021Error> {
        let mut buf = [0u8; 2];
        self.cmd_read(CMD_GET_ERRORS, &[], &mut buf)?;
        Ok(u16::from_be_bytes(buf))
    }

    fn clear_errors(&mut self) -> Result<(), Lr2021Error> {
        self.cmd_write(CMD_CLEAR_ERRORS, &[])
    }

    fn status_irq_frame(&mut self, cmd: u16) -> Result<(u16, u32), Lr2021Error> {
        self.wait_busy_blocking(CMD_BUSY_TIMEOUT_US)?;
        let mut raw = [(cmd >> 8) as u8, cmd as u8, 0, 0, 0, 0];
        self.spi
            .transfer_in_place(&mut raw)
            .map_err(|_| Lr2021Error::DeviceIo)?;
        self.wait_busy_blocking(CMD_BUSY_TIMEOUT_US)?;
        Ok((
            u16::from_be_bytes([raw[0], raw[1]]),
            u32::from_be_bytes([raw[2], raw[3], raw[4], raw[5]]),
        ))
    }

    fn previous_status_irq(&mut self) -> Result<(u16, u32), Lr2021Error> {
        self.status_irq_frame(CMD_NOP)
    }

    fn get_status_snapshot(&mut self) -> Result<(u16, u32), Lr2021Error> {
        self.status_irq_frame(CMD_GET_STATUS)
    }

    fn check_previous_command(&mut self, context: &str) -> Result<(), Lr2021Error> {
        let (status, irq) = self.previous_status_irq()?;
        self.chip_mode = status_chip_mode(status);
        if status_is_command_error(status) {
            let errors = self.capture_reportable_errors();
            log::warn!(
                "LR2021 {} rejected: cmd_status={}({})",
                context,
                status_command_status(status),
                status_command_status_label(status),
            );
            self.log_lr2021_status_frame(context, status, irq, errors);
            return Err(Lr2021Error::CommandRejected);
        }
        Ok(())
    }

    fn check_previous_command_with_device_errors(
        &mut self,
        context: &str,
    ) -> Result<(), Lr2021Error> {
        let (status, irq) = self.previous_status_irq()?;
        self.chip_mode = status_chip_mode(status);
        let errors = self.get_errors().unwrap_or(0);
        let _ = self.clear_errors();
        let reportable = errors & !IGNORED_STICKY_DEVICE_ERRORS;
        self.device_errors |= reportable;

        if status_is_command_error(status) {
            log::warn!(
                "LR2021 {} rejected with device errors: full_errors={:#06X} reportable={:#06X}",
                context,
                errors,
                reportable,
            );
            self.log_lr2021_status_frame(context, status, irq, errors);
            return Err(Lr2021Error::DeviceIo);
        }

        if reportable != 0 {
            log::warn!(
                "LR2021 {} completed with device errors: full_errors={:#06X} reportable={:#06X}",
                context,
                errors,
                reportable,
            );
        } else if errors != 0 {
            log::info!(
                "LR2021 {} completed; ignored sticky device errors: {:#06X}",
                context,
                errors,
            );
        } else {
            log::info!("LR2021 {} completed cleanly", context);
        }

        Ok(())
    }

    fn log_previous_command_status(&mut self, context: &str) {
        match self.previous_status_irq() {
            Ok((status, irq)) => {
                self.chip_mode = status_chip_mode(status);
                if status_is_command_error(status) {
                    log::warn!(
                        "LR2021 {} status after command: status={:#06X} cmd_status={} \
                         irq={:#010X} chip_mode={} (continuing; device errors logged separately)",
                        context,
                        status,
                        status_command_status(status),
                        irq,
                        self.chip_mode,
                    );
                }
            }
            Err(_) => {
                log::warn!(
                    "LR2021 {} status read failed after command; continuing",
                    context
                );
            }
        }
    }

    fn capture_reportable_errors(&mut self) -> u16 {
        let errors = self.get_errors().unwrap_or(0);
        let _ = self.clear_errors();
        let reportable = errors & !IGNORED_STICKY_DEVICE_ERRORS;
        self.device_errors |= reportable;
        reportable
    }

    fn log_lr2021_status_frame(&self, context: &str, status: u16, irq: u32, errors: u16) {
        log::warn!(
            "LR2021 {} detail: status={:#06X} status_b0={:#04X} status_b1={:#04X} \
             cmd_status={}({}) chip_mode={}({}) irq={:#010X} irq_error={} irq_cmd_error={} \
             irq_tx_done={} irq_timeout={} errors={:#06X} err_hf_xosc={} err_img_cal={} \
             err_chip_busy={} err_rx_freq_no_fe_cal={} err_src_cal={} err_src_sat={} \
             err_src_tol={} err_ppf_cal={} unknown_errors={:#06X}",
            context,
            status,
            status_byte0(status),
            status_byte1(status),
            status_command_status(status),
            status_command_status_label(status),
            status_chip_mode(status),
            status_chip_mode_label(status),
            irq,
            (irq & IRQ_ERROR) != 0,
            (irq & IRQ_CMD_ERROR) != 0,
            (irq & IRQ_TX_DONE) != 0,
            (irq & IRQ_TIMEOUT) != 0,
            errors,
            (errors & LR2021_ERR_HF_XOSC_START) != 0,
            (errors & LR2021_ERR_IMG_CALIB) != 0,
            (errors & LR2021_ERR_CHIP_BUSY) != 0,
            (errors & LR2021_ERR_RXFREQ_NO_FE_CAL) != 0,
            (errors & LR2021_ERR_SRC_CALIB) != 0,
            (errors & LR2021_ERR_SRC_SATURATION) != 0,
            (errors & LR2021_ERR_SRC_TOLERANCE) != 0,
            (errors & LR2021_ERR_PPF_CALIB) != 0,
            errors & !LR2021_KNOWN_DEVICE_ERRORS,
        );
    }

    fn log_and_clear_init_errors(&mut self, context: &str) {
        let errors = self.get_errors().unwrap_or(0);
        let _ = self.clear_errors();
        let reportable = errors & !IGNORED_STICKY_DEVICE_ERRORS;
        if reportable != 0 {
            log::warn!(
                "LR2021 {} device errors: {:#06X} (img_calib={} chip_busy={} rx_freq_no_fe_cal={} \
                 src_calib={} src_sat={} src_tol={} ppf_calib={} unknown={:#06X})",
                context,
                reportable,
                (reportable & LR2021_ERR_IMG_CALIB) != 0,
                (reportable & LR2021_ERR_CHIP_BUSY) != 0,
                (reportable & LR2021_ERR_RXFREQ_NO_FE_CAL) != 0,
                (reportable & LR2021_ERR_SRC_CALIB) != 0,
                (reportable & LR2021_ERR_SRC_SATURATION) != 0,
                (reportable & LR2021_ERR_SRC_TOLERANCE) != 0,
                (reportable & LR2021_ERR_PPF_CALIB) != 0,
                reportable & !LR2021_KNOWN_DEVICE_ERRORS,
            );
        } else if errors != 0 {
            log::info!(
                "LR2021 {} ignored sticky device errors: {:#06X}",
                context,
                errors
            );
        }
    }

    fn set_rf_frequency(&mut self, freq_hz: u32) -> Result<(), Lr2021Error> {
        self.cmd_write(CMD_SET_RF_FREQUENCY, &freq_hz.to_be_bytes())
    }

    fn set_rx_path(&mut self, path: u8, boost: u8) -> Result<(), Lr2021Error> {
        self.cmd_write(CMD_SET_RX_PATH, &[path, boost])
    }

    fn get_rssi_inst(&mut self) -> Result<i16, Lr2021Error> {
        let mut buf = [0u8; 2];
        self.cmd_read(CMD_GET_RSSI_INST, &[], &mut buf)?;
        let raw = ((buf[0] as u16) << 1) | (((buf[1] >> 7) & 0x01) as u16);
        Ok(-((raw as i16) / 2))
    }

    fn set_pa_config(
        &mut self,
        pa: u8,
        lf_mode: u8,
        lf_duty: u8,
        lf_slices: u8,
        hf_duty: u8,
    ) -> Result<(), Lr2021Error> {
        let payload = [
            ((pa & 0x01) << 7) | (lf_mode & 0x03),
            ((lf_duty & 0x0F) << 4) | (lf_slices & 0x0F),
            hf_duty & 0x1F,
        ];
        log::info!(
            "LR2021 CMD SetPaConfig pa={} lf_mode={} lf_duty={} lf_slices={} hf_duty={} \
             payload={:02X} {:02X} {:02X}",
            pa,
            lf_mode,
            lf_duty,
            lf_slices,
            hf_duty,
            payload[0],
            payload[1],
            payload[2],
        );
        self.cmd_write(CMD_SET_PA_CONFIG, &payload)
    }

    fn select_pa(&mut self, pa: u8) -> Result<(), Lr2021Error> {
        let payload = [pa & 0x01];
        log::info!("LR2021 CMD SelPa pa={} payload={:02X}", pa, payload[0]);
        self.cmd_write(CMD_SEL_PA, &payload)
    }

    fn set_tx_params(&mut self, tx_power: i8, ramp: u8) -> Result<(), Lr2021Error> {
        let payload = [tx_power as u8, ramp];
        log::info!(
            "LR2021 CMD SetTxParams tx_power_raw={} ramp={} payload={:02X} {:02X}",
            tx_power,
            ramp,
            payload[0],
            payload[1],
        );
        self.cmd_write(CMD_SET_TX_PARAMS, &payload)
    }

    fn apply_output_power(&mut self, requested_dbm: i8) -> Result<i8, Lr2021Error> {
        let pa = self.profile.pa;
        let applied = pa.label_dbm;
        self.apply_pa_profile("init", pa)?;
        self.last_applied_tx_power_dbm = Some(applied);
        log::info!(
            "LR2021 TX power profile request={}dBm applied_label={}dBm raw={} name=\"{}\" \
             source=\"{}\"",
            requested_dbm,
            applied,
            pa.tx_power_raw,
            pa.name,
            pa.source,
        );
        if applied != requested_dbm {
            log::warn!(
                "LR2021 TX power forced by module profile: requested={}dBm applied_label={}dBm",
                requested_dbm,
                applied
            );
        }
        Ok(applied)
    }

    fn apply_pa_profile(&mut self, context: &str, pa: Lr2021PaProfile) -> Result<(), Lr2021Error> {
        log::info!(
            "LR2021 PA profile {} name=\"{}\" pa={} lf_mode={} duty={} slices={} raw={} \
             label={}dBm",
            context,
            pa.name,
            pa.pa,
            pa.lf_mode,
            pa.lf_duty,
            pa.lf_slices,
            pa.tx_power_raw,
            pa.label_dbm,
        );
        self.set_pa_config(pa.pa, pa.lf_mode, pa.lf_duty, pa.lf_slices, pa.hf_duty)?;
        self.check_previous_command("pa_profile set_pa_config")?;
        self.set_tx_params(pa.tx_power_raw, pa.ramp)?;
        self.check_previous_command("pa_profile set_tx_params")?;
        self.select_pa(pa.pa)?;
        self.check_previous_command("pa_profile sel_pa")?;
        self.last_applied_tx_power_dbm = Some(pa.label_dbm);
        Ok(())
    }

    fn set_packet_type(&mut self, packet_type: u8) -> Result<(), Lr2021Error> {
        self.cmd_write(CMD_SET_PACKET_TYPE, &[packet_type])
    }

    fn get_packet_type(&mut self) -> Result<u8, Lr2021Error> {
        let mut buf = [0u8; 1];
        self.cmd_read(CMD_GET_PACKET_TYPE, &[], &mut buf)?;
        Ok(buf[0])
    }

    fn log_packet_type(&mut self, context: &str) {
        match self.get_packet_type() {
            Ok(packet_type) => {
                log::debug!(
                    "LR2021 {} packet_type={:#04X} lora={}",
                    context,
                    packet_type,
                    packet_type == PACKET_TYPE_LORA,
                );
            }
            Err(err) => {
                log::warn!("LR2021 {} get_packet_type failed: {:?}", context, err);
            }
        }
    }

    fn set_lora_modulation_params(
        &mut self,
        sf: u8,
        bw: u8,
        cr: u8,
        ldro: u8,
    ) -> Result<(), Lr2021Error> {
        self.cmd_write(
            CMD_SET_LORA_MODULATION_PARAMS,
            &[
                ((sf & 0x0F) << 4) | (bw & 0x0F),
                ((cr & 0x0F) << 4) | (ldro & 0x01),
            ],
        )
    }

    fn write_regmem32_mask(
        &mut self,
        address: u32,
        mask: u32,
        value: u32,
    ) -> Result<(), Lr2021Error> {
        let payload = [
            (address >> 16) as u8,
            (address >> 8) as u8,
            address as u8,
            (mask >> 24) as u8,
            (mask >> 16) as u8,
            (mask >> 8) as u8,
            mask as u8,
            (value >> 24) as u8,
            (value >> 16) as u8,
            (value >> 8) as u8,
            value as u8,
        ];
        log::info!(
            "LR2021 CMD WriteRegMem32Mask addr={:#08X} mask={:#010X} value={:#010X} \
             payload={:02X} {:02X} {:02X} {:02X} {:02X} {:02X} {:02X} {:02X} {:02X} {:02X} {:02X}",
            address,
            mask,
            value,
            payload[0],
            payload[1],
            payload[2],
            payload[3],
            payload[4],
            payload[5],
            payload[6],
            payload[7],
            payload[8],
            payload[9],
            payload[10],
        );
        self.cmd_write(CMD_WRITE_REGMEM32_MASK, &payload)
    }

    fn enable_lora_extended_frequency_error_mode(&mut self) -> Result<(), Lr2021Error> {
        self.write_regmem32_mask(
            LR2021_LORA_FREQ_ERROR_MODE_ADDR,
            LR2021_LORA_FREQ_ERROR_MODE_MASK,
            LR2021_LORA_FREQ_ERROR_MODE_EXTENDED,
        )
    }

    fn set_lora_packet_params(&mut self, payload_len: u8) -> Result<(), Lr2021Error> {
        let iq = if self.config.iq_inverted {
            LORA_IQ_INVERTED
        } else {
            LORA_IQ_STANDARD
        };
        let payload = [
            (self.config.preamble_len >> 8) as u8,
            self.config.preamble_len as u8,
            payload_len,
            LORA_HEADER_EXPLICIT | LORA_CRC_ENABLED | iq,
        ];
        log::debug!(
            "LR2021 CMD SetLoraPacketParams preamble={} len={} flags={:02X} payload={:02X} {:02X} \
             {:02X} {:02X}",
            self.config.preamble_len,
            payload_len,
            payload[3],
            payload[0],
            payload[1],
            payload[2],
            payload[3],
        );
        self.cmd_write(CMD_SET_LORA_PACKET_PARAMS, &payload)
    }

    fn set_lora_syncword(&mut self, syncword: u8) -> Result<(), Lr2021Error> {
        self.cmd_write(CMD_SET_LORA_SYNCWORD, &[syncword])
    }

    fn get_rx_packet_length(&mut self) -> Result<u16, Lr2021Error> {
        let mut buf = [0u8; 2];
        self.cmd_read(CMD_GET_RX_PKT_LENGTH, &[], &mut buf)?;
        Ok(u16::from_be_bytes(buf))
    }

    fn get_lora_packet_status(&mut self) -> Result<Lr2021LoRaPacketStatus, Lr2021Error> {
        let mut buf = [0u8; 6];
        self.cmd_read(CMD_GET_LORA_PACKET_STATUS, &[], &mut buf)?;
        let coding_rate = buf[0] & 0x0F;
        let has_crc = (buf[0] & 0x10) != 0;
        let snr_tenth_db = (buf[2] as i8 as i16 * 10) / 4;
        let rssi_raw = ((buf[3] as u16) << 1) | (((buf[5] & 0x02) >> 1) as u16);
        let rssi_dbm = -((rssi_raw as i16) / 2);
        let signal_rssi_raw = ((buf[4] as u16) << 1) | ((buf[5] & 0x01) as u16);
        let signal_rssi_dbm = -((signal_rssi_raw as i16) / 2);
        Ok(Lr2021LoRaPacketStatus {
            packet_len: buf[1],
            coding_rate,
            has_crc,
            rssi_dbm,
            signal_rssi_dbm,
            snr_tenth_db,
        })
    }

    fn get_tx_fifo_level(&mut self) -> Result<u16, Lr2021Error> {
        let mut buf = [0u8; 2];
        self.cmd_read(CMD_GET_TX_FIFO_LEVEL, &[], &mut buf)?;
        Ok(u16::from_be_bytes(buf))
    }

    fn clear_rx_fifo(&mut self) -> Result<(), Lr2021Error> {
        self.cmd_write(CMD_CLEAR_RX_FIFO, &[])
    }

    fn clear_tx_fifo(&mut self) -> Result<(), Lr2021Error> {
        self.cmd_write(CMD_CLEAR_TX_FIFO, &[])
    }

    fn set_rx_continuous(&mut self) -> Result<(), Lr2021Error> {
        let timeout = self.profile.rx_timeout_ticks;
        log::debug!(
            "LR2021 CMD SetRx timeout_ticks={:#08X} payload={:02X} {:02X} {:02X}",
            timeout,
            ((timeout >> 16) & 0xFF) as u8,
            ((timeout >> 8) & 0xFF) as u8,
            (timeout & 0xFF) as u8,
        );
        self.cmd_write(
            CMD_SET_RX,
            &[
                ((timeout >> 16) & 0xFF) as u8,
                ((timeout >> 8) & 0xFF) as u8,
                (timeout & 0xFF) as u8,
            ],
        )
    }

    fn set_tx_timeout(&mut self) -> Result<(), Lr2021Error> {
        let timeout = self.profile.tx_timeout_ticks;
        log::debug!(
            "LR2021 CMD SetTx timeout_ticks={:#08X} payload={:02X} {:02X} {:02X}",
            timeout,
            ((timeout >> 16) & 0xFF) as u8,
            ((timeout >> 8) & 0xFF) as u8,
            (timeout & 0xFF) as u8,
        );
        self.cmd_write(
            CMD_SET_TX,
            &[
                ((timeout >> 16) & 0xFF) as u8,
                ((timeout >> 8) & 0xFF) as u8,
                (timeout & 0xFF) as u8,
            ],
        )
    }

    /// Enter continuous RX using the active module profile and IRQ mapping.
    pub fn start_rx(&mut self) -> Result<(), Lr2021Error> {
        self.set_standby()?;
        self.set_rx_path(self.profile.rx_path, self.profile.rx_boost)?;
        self.set_lora_packet_params(255)?;
        if let Some(dio) = self.profile.irq_dio {
            self.set_dio_irq_config(dio, IRQ_RX_MASK)?;
        }
        self.clear_irq(IRQ_ALL)?;
        self.set_rx_continuous()?;
        self.clear_rx_fifo()?;
        log::debug!("LR2021 continuous RX active");
        Ok(())
    }

    /// Poll IRQ status and return one raw packet if RX completed.
    pub async fn poll_receive(&mut self) -> Result<Option<Lr2021RxPacket>, Lr2021Error> {
        let irq = self.get_and_clear_irq_status()?;
        if irq == 0 {
            return Ok(None);
        }
        if (irq & IRQ_CRC_ERROR) != 0 {
            self.rx_crc_error = self.rx_crc_error.wrapping_add(1);
            log::debug!("LR2021 RX CRC error (total={})", self.rx_crc_error);
        }
        if (irq & IRQ_LEN_ERROR) != 0 {
            self.rx_header_error = self.rx_header_error.wrapping_add(1);
            log::debug!("LR2021 RX length error (total={})", self.rx_header_error);
        }
        if (irq & IRQ_TIMEOUT) != 0 {
            self.rx_timeout = self.rx_timeout.wrapping_add(1);
        }
        if (irq & IRQ_LORA_HDR_CRC_ERROR) != 0 && (irq & IRQ_RX_DONE) == 0 {
            self.rx_header_error = self.rx_header_error.wrapping_add(1);
            log::debug!("LR2021 RX header error (total={})", self.rx_header_error);
        }
        if (irq & (IRQ_ERROR | IRQ_CMD_ERROR)) != 0 {
            self.capture_reportable_errors();
        }
        if (irq & IRQ_RX_DONE) == 0 {
            if (irq & (IRQ_TIMEOUT | IRQ_CRC_ERROR | IRQ_LEN_ERROR)) != 0 {
                let _ = self.set_rx_continuous();
                let _ = self.clear_rx_fifo();
            }
            return Ok(None);
        }
        if (irq & (IRQ_CRC_ERROR | IRQ_LEN_ERROR)) != 0 {
            let _ = self.set_rx_continuous();
            let _ = self.clear_rx_fifo();
            return Ok(None);
        }

        let packet_status = self.get_lora_packet_status().ok();
        let packet_len = packet_status
            .map(|status| status.packet_len as usize)
            .unwrap_or(self.get_rx_packet_length()? as usize);
        let read_len = min(packet_len, 255);
        let mut payload = [0u8; 255];
        self.read_rx_fifo(&mut payload[..read_len])?;
        self.clear_rx_fifo()?;
        self.set_rx_continuous()?;
        self.clear_rx_fifo()?;

        let packet_status = packet_status.unwrap_or(Lr2021LoRaPacketStatus {
            packet_len: read_len as u8,
            coding_rate: LORA_CR_4_5,
            has_crc: true,
            rssi_dbm: -127,
            signal_rssi_dbm: -127,
            snr_tenth_db: 0,
        });
        let rssi_dbm = packet_status.rssi_dbm;
        let snr_tenth_db = packet_status.snr_tenth_db;
        self.last_rssi_dbm = rssi_dbm;
        self.last_signal_rssi_dbm = packet_status.signal_rssi_dbm;
        self.last_snr_tenth_db = snr_tenth_db;
        self.last_lora_packet_len = packet_status.packet_len;
        self.last_lora_cr = packet_status.coding_rate;
        self.last_lora_crc = packet_status.has_crc;
        self.has_lora_packet_status = true;
        log::info!(
            "LR2021 RXSTAT len={} cr={} crc={} pkt_rssi={} signal_rssi={} snr={} irq={:#010X}",
            packet_status.packet_len,
            packet_status.coding_rate,
            packet_status.has_crc,
            packet_status.rssi_dbm,
            packet_status.signal_rssi_dbm,
            packet_status.snr_tenth_db,
            irq,
        );
        self.rx_frames = self.rx_frames.wrapping_add(1);
        Ok(Some(Lr2021RxPacket {
            payload,
            len: read_len,
            rssi_dbm,
            signal_rssi_dbm: packet_status.signal_rssi_dbm,
            snr_tenth_db,
            coding_rate: packet_status.coding_rate,
            has_crc: packet_status.has_crc,
            irq,
        }))
    }

    /// Transmit one raw LoRa payload.
    pub async fn transmit(&mut self, payload: &[u8]) -> Result<(), Lr2021Error> {
        if payload.is_empty() || payload.len() > 255 {
            return Err(Lr2021Error::InvalidPayload);
        }

        let tx_result = self.transmit_inner(payload).await;

        if tx_result.is_err() {
            let _ = self.start_rx();
        }
        tx_result
    }

    async fn transmit_inner(&mut self, payload: &[u8]) -> Result<(), Lr2021Error> {
        log::debug!(
            "LR2021 TX prepare len={} timeout_ticks={:#08X}",
            payload.len(),
            self.profile.tx_timeout_ticks
        );
        self.set_standby()?;
        self.check_previous_command("tx set_standby")?;
        self.set_lora_packet_params(payload.len() as u8)?;
        self.check_previous_command("tx set_lora_packet_params")?;
        if let Some(dio) = self.profile.irq_dio {
            self.set_dio_irq_config(dio, IRQ_TX_MASK)?;
            self.check_previous_command("tx set_dio_irq_config")?;
        }
        self.clear_tx_fifo()?;
        self.check_previous_command("tx clear_tx_fifo")?;
        self.write_tx_fifo(payload)?;
        self.check_previous_command("tx write_tx_fifo")?;
        let tx_fifo_level = self.get_tx_fifo_level()?;
        self.check_previous_command("tx get_tx_fifo_level")?;
        log::debug!(
            "LR2021 TX FIFO level before SetTx: level={} expected_len={}",
            tx_fifo_level,
            payload.len(),
        );
        self.clear_irq(IRQ_ALL)?;
        self.check_previous_command("tx clear_irq")?;
        self.log_packet_type("tx before SetTx");
        let (status_before, irq_before) = self.get_status_snapshot()?;
        log::debug!(
            "LR2021 TX pre-SetTx status={:#06X} status_b0={:#04X} status_b1={:#04X} \
             cmd_status={}({}) irq={:#010X} chip_mode={}({})",
            status_before,
            status_byte0(status_before),
            status_byte1(status_before),
            status_command_status(status_before),
            status_command_status_label(status_before),
            irq_before,
            status_chip_mode(status_before),
            status_chip_mode_label(status_before),
        );

        let start = Instant::now();
        self.set_tx_timeout()?;
        if let Err(err) = self.check_previous_command("tx set_tx") {
            log::warn!(
                "LR2021 TX set_tx context: len={} timeout_ticks={:#08X} applied_tx={:?}",
                payload.len(),
                self.profile.tx_timeout_ticks,
                self.last_applied_tx_power_dbm,
            );
            return Err(err);
        }
        self.wait_busy_async(250).await?;
        let mut last_irq = 0u32;

        loop {
            let irq = self.get_and_clear_irq_status()?;
            if irq != 0 {
                last_irq = irq;
            }
            if (irq & IRQ_TX_DONE) != 0 {
                self.last_tx_airtime_ms = Instant::now().duration_since(start).as_millis() as u32;
                log::info!(
                    "LR2021 TXDONE len={} airtime_ms={} tx={}dBm irq={:#010X}",
                    payload.len(),
                    self.last_tx_airtime_ms,
                    self.last_applied_tx_power_dbm.unwrap_or(i8::MIN),
                    irq,
                );
                self.start_rx()?;
                return Ok(());
            }
            if (irq & IRQ_TIMEOUT) != 0 {
                self.tx_timeout = self.tx_timeout.wrapping_add(1);
                self.start_rx()?;
                return Err(Lr2021Error::TxTimeout);
            }
            if (irq & (IRQ_ERROR | IRQ_CMD_ERROR)) != 0 {
                let errors = self.capture_reportable_errors();
                self.tx_timeout = self.tx_timeout.wrapping_add(1);
                log::warn!(
                    "LR2021 TX irq error: irq={:#010X} errors={:#06X} elapsed={}ms",
                    irq,
                    errors,
                    Instant::now().duration_since(start).as_millis(),
                );
                self.start_rx()?;
                return Err(Lr2021Error::DeviceIo);
            }
            if Instant::now().duration_since(start)
                >= Duration::from_millis(self.profile.tx_soft_timeout_ms as u64)
            {
                self.tx_timeout = self.tx_timeout.wrapping_add(1);
                let errors = self.capture_reportable_errors();
                log::warn!(
                    "LR2021 TX timeout (soft) last_irq={:#010X} errors={:#06X}",
                    last_irq,
                    errors
                );
                self.start_rx()?;
                return Err(Lr2021Error::TxTimeout);
            }
            Timer::after(Duration::from_millis(2)).await;
        }
    }

    /// Drain accumulated health counters and return last-packet radio stats.
    pub fn rx_stats(&mut self) -> Lr2021Stats {
        let device_errors = self.device_errors;
        self.device_errors = 0;
        Lr2021Stats {
            rx_frames: self.rx_frames,
            rx_crc_error: self.rx_crc_error,
            rx_timeout: self.rx_timeout,
            rx_header_error: self.rx_header_error,
            last_rssi_dbm: self.last_rssi_dbm,
            last_signal_rssi_dbm: self.last_signal_rssi_dbm,
            last_snr_tenth_db: self.last_snr_tenth_db,
            last_lora_packet_len: self.last_lora_packet_len,
            last_lora_cr: self.last_lora_cr,
            last_lora_crc: self.last_lora_crc,
            has_lora_packet_status: self.has_lora_packet_status,
            last_applied_tx_power_dbm: self.last_applied_tx_power_dbm,
            last_noise_floor_dbm: self.last_noise_floor_dbm,
            last_rssi_inst_dbm: self.last_rssi_inst_dbm,
            has_rssi_inst: self.has_rssi_inst,
            chip_mode: self.chip_mode,
            device_errors,
        }
    }

    /// Sample non-packet health indicators while the radio is idle.
    pub fn sample_health(&mut self) {
        if let Ok((status, _irq)) = self.get_status_snapshot() {
            self.chip_mode = status_chip_mode(status);
        }
        if self.chip_mode == 0x04 || self.chip_mode == 0x05 {
            return;
        }

        if let Ok(sample) = self.get_rssi_inst() {
            self.last_rssi_inst_dbm = sample;
            self.has_rssi_inst = true;
            let cap = self.noise_floor_ring.len();
            let cursor = self.noise_floor_ring_cursor as usize;
            self.noise_floor_ring[cursor] = sample;
            self.noise_floor_ring_cursor = ((cursor + 1) % cap) as u8;
            if (self.noise_floor_ring_len as usize) < cap {
                self.noise_floor_ring_len = self.noise_floor_ring_len.saturating_add(1);
            }
            let len = self.noise_floor_ring_len as usize;
            let mut min_sample = sample;
            for value in &self.noise_floor_ring[..len] {
                if *value < min_sample {
                    min_sample = *value;
                }
            }
            self.last_noise_floor_dbm = min_sample;
        }

        if let Ok(errors) = self.get_errors()
            && errors != 0
        {
            self.device_errors |= errors & !IGNORED_STICKY_DEVICE_ERRORS;
            let _ = self.clear_errors();
        }
    }

    /// Re-run the profile init sequence and restore continuous RX.
    pub async fn reinit(&mut self) -> Result<(), Lr2021Error> {
        self.configure().await?;
        self.start_rx()
    }
}
