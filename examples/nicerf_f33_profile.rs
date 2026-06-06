use muninn_lr2021::LR2021_PROFILE_NICERF_F33_2G4_US915_ABSOLUTE_MAX as PROFILE;

fn main() {
    let pa = PROFILE.pa;
    println!("profile: {}", PROFILE.name);
    println!("spi: {} Hz", PROFILE.spi_hz);
    println!("rx path: {} boost: {}", PROFILE.rx_path, PROFILE.rx_boost);
    println!(
        "pa: {} duty={} slices={} raw={} label={}dBm ramp={:#04X}",
        pa.name, pa.lf_duty, pa.lf_slices, pa.tx_power_raw, pa.label_dbm, pa.ramp
    );
    println!(
        "timeouts: rx={:#08X} tx={:#08X} soft={}ms",
        PROFILE.rx_timeout_ticks, PROFILE.tx_timeout_ticks, PROFILE.tx_soft_timeout_ms
    );
    if let Some(tcxo) = PROFILE.tcxo {
        println!(
            "tcxo: {} raw={} host_delay={}ms",
            tcxo.label, tcxo.startup_ticks, tcxo.host_delay_ms
        );
    }
    if let Some(rf_switch) = PROFILE.rf_switch {
        println!(
            "rf switch: DIO{} tx_lf={} rx_lf={} tx_hf={} rx_hf={} standby={}",
            rf_switch.dio,
            rf_switch.tx_lf,
            rf_switch.rx_lf,
            rf_switch.tx_hf,
            rf_switch.rx_hf,
            rf_switch.standby
        );
    }
}
