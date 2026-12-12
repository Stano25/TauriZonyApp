//! Spoločné rozhranie pre merania GSM, LTE a 5G.

mod five_g;
mod gsm;
mod lte;

pub use five_g::{set_fiveg_modes, FiveGRecord, FIVEG_RSRP_MODE, FIVEG_SINR_MODE};
pub use gsm::GsmRecord;
pub use lte::LteRecord;

use std::{error::Error, path::PathBuf};

/// Určuje, ktoré merania možno zaradiť do spracovania.
pub trait RecordValidator {
    fn is_valid(&self) -> bool;
}

/// Sprístupňuje identifikátory siete, polohu a silu signálu naprieč technológiami.
pub trait RecordFilter: Clone + Sized {
    fn get_mcc(&self) -> Option<u16>;
    fn get_mnc(&self) -> Option<u16>;
    fn get_freq(&self) -> Option<u64>;
    fn get_lat(&self) -> Option<f64>;
    fn get_lon(&self) -> Option<f64>;
    fn get_date(&self) -> String;
    fn get_total_power(&self) -> Option<f64>;
    fn get_rsrp(&self) -> Option<f64>;
    fn get_sinr(&self) -> Option<f64>;
    fn get_5g_nr(&self) -> Option<String>;
    fn get_pci(&self) -> Option<u16>;
    fn get_time(&self) -> String;

    fn set_lat(&mut self, val: f64);
    fn set_lon(&mut self, val: f64);
    fn set_mcc(&mut self, val: u16);
    fn set_mnc(&mut self, val: u16);

    fn get_signal_strength(&self) -> f64;

    /// Zhrnie neprázdnu skupinu meraní jednej bunky pred porovnaním signálu.
    fn create_summary(records: &[Self]) -> Self;

    /// Doplní chýbajúceho operátora na polohe vzorového záznamu.
    fn create_dummy(&self, mcc: u16, mnc: u16) -> Self;

    fn apply_custom_filter(
        records: Vec<Self>,
        filter_files: Option<Vec<PathBuf>>,
        _create_duplicates: bool,
    ) -> Result<Vec<Self>, Box<dyn Error>> {
        Ok(records)
    }
}

/// Porovnáva signál meracích bodov s prahmi pre danú technológiu.
pub trait PointComparation: Clone {
    fn is_secondary_above_threshold(&self, threshold: f32) -> bool;
    fn is_primary_above_threshold_and_above_old(&self, threshold: f32, old_value: f64) -> bool;
}

/// Rozpozná hodnoty príznaku 5G NR z LTE exportu.
pub(super) fn has_5g_nr_yes(value: Option<&str>) -> bool {
    match value {
        Some(raw) => {
            let clean = raw.trim().to_ascii_lowercase();
            clean == "yes" || clean == "true" || clean == "1"
        }
        None => false,
    }
}
