//! Platform-independent hardware telemetry data structures and compact formatters.

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DriveSpaceSample {
    pub letter: char,
    pub free_bytes: u64,
    pub total_bytes: u64,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct TelemetrySample {
    pub cpu_pct: f32,
    pub cpu_ghz: f32,
    pub ram_pct: f32,
    pub ram_used_bytes: u64,
    pub ram_total_bytes: u64,
    pub ram_avail_bytes: u64,
    pub gpu_available: bool,
    pub gpu_pct: f32,
    pub gpu_vram_used_bytes: u64,
    pub gpu_vram_total_bytes: u64,
    pub net_down_bps: f64,
    pub net_up_bps: f64,
    pub ssd_available: bool,
    pub ssd_read_bps: f64,
    pub ssd_write_bps: f64,
    pub ssd_active_pct: f32,
    pub ssd_drives: Vec<DriveSpaceSample>,
}

/// Formats bytes/sec into ultra-compact throughput (`0B`, `420B`, `12K`, `1.4M`, `1.2G`).
pub fn format_rate_bytes(bps: f64) -> String {
    if !bps.is_finite() || bps <= 0.5 {
        return "0B".into();
    }
    const KB: f64 = 1024.0;
    const MB: f64 = 1024.0 * 1024.0;
    const GB: f64 = 1024.0 * 1024.0 * 1024.0;
    if bps < KB {
        format!("{}B", bps.round().clamp(1.0, 1023.0) as u64)
    } else if bps < MB {
        let kb = bps / KB;
        if kb < 10.0 {
            format!("{kb:.1}K")
        } else {
            format!("{}K", kb.round().min(999.0) as u64)
        }
    } else if bps < GB {
        let mb = bps / MB;
        if mb < 100.0 {
            format!("{mb:.1}M")
        } else {
            format!("{}M", mb.round().min(999.0) as u64)
        }
    } else {
        let gb = bps / GB;
        if gb < 100.0 {
            format!("{gb:.1}G")
        } else {
            format!("{}G", gb.round() as u64)
        }
    }
}

/// Formats bytes/sec as bits/sec (`0b`, `84Kb`, `12Mb`, `1.2Gb`).
pub fn format_rate_bits(bps: f64) -> String {
    if !bps.is_finite() || bps <= 0.125 {
        return "0b".into();
    }
    let bits = bps * 8.0;
    const KB: f64 = 1000.0;
    const MB: f64 = 1_000_000.0;
    const GB: f64 = 1_000_000_000.0;
    if bits < KB {
        format!("{}b", bits.round().clamp(1.0, 999.0) as u64)
    } else if bits < MB {
        let kb = bits / KB;
        if kb < 10.0 {
            format!("{kb:.1}Kb")
        } else {
            format!("{}Kb", kb.round().min(999.0) as u64)
        }
    } else if bits < GB {
        let mb = bits / MB;
        if mb < 100.0 {
            format!("{mb:.1}Mb")
        } else {
            format!("{}Mb", mb.round().min(999.0) as u64)
        }
    } else {
        let gb = bits / GB;
        if gb < 100.0 {
            format!("{gb:.1}Gb")
        } else {
            format!("{}Gb", gb.round() as u64)
        }
    }
}

/// Formats gigabytes concisely (`0.0G`, `8.4G`, `16G`).
pub fn format_gb(bytes: u64) -> String {
    let gb = (bytes as f64) / (1024.0 * 1024.0 * 1024.0);
    if !gb.is_finite() || gb <= 0.0 {
        "0G".into()
    } else if gb < 10.0 {
        format!("{gb:.1}G")
    } else {
        format!("{}G", gb.round() as u64)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rate_and_gb_formatters_cover_all_scales() {
        assert_eq!(format_rate_bytes(0.0), "0B");
        assert_eq!(format_rate_bytes(420.0), "420B");
        assert_eq!(format_rate_bytes(12.0 * 1024.0), "12K");
        assert_eq!(format_rate_bytes(1.4 * 1024.0 * 1024.0), "1.4M");
        assert_eq!(format_rate_bytes(1.2 * 1024.0 * 1024.0 * 1024.0), "1.2G");

        assert_eq!(format_rate_bits(0.0), "0b");
        assert_eq!(format_rate_bits(10_500.0), "84Kb");
        assert_eq!(format_rate_bits(1_500_000.0), "12.0Mb");
        assert_eq!(format_rate_bits(150_000_000.0), "1.2Gb");
        assert_eq!(format_gb(1024 * 1024 * 1024 * 1024), "1024G");
    }
}
