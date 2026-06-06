use muninn_lr2021::{RADIOLIB_LF_PA_MIN_DBM, RADIOLIB_LF_PA_TABLE, generic_lf_pa_profile};

fn main() {
    for requested_dbm in [0, 10, 14, 22] {
        let Some(pa) = generic_lf_pa_profile(requested_dbm) else {
            println!("{requested_dbm} dBm is outside the generic LF PA table");
            continue;
        };
        println!(
            "{requested_dbm:>3} dBm -> duty={} slices={} raw={} ramp={:#04X}",
            pa.lf_duty, pa.lf_slices, pa.tx_power_raw, pa.ramp
        );
    }

    println!(
        "generic table covers {}..{} dBm",
        RADIOLIB_LF_PA_MIN_DBM,
        RADIOLIB_LF_PA_MIN_DBM + RADIOLIB_LF_PA_TABLE.len() as i8 - 1
    );
}
