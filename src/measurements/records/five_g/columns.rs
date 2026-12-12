//! Mapovanie stĺpcov RSRP a SINR na polia merania 5G.

use super::FiveGRecord;
use std::sync::atomic::{AtomicU8, Ordering};

pub static FIVEG_RSRP_MODE: AtomicU8 = AtomicU8::new(0);
pub static FIVEG_SINR_MODE: AtomicU8 = AtomicU8::new(0);

/// Nastaví dvojicu stĺpcov používanú pri čítaní aj zápise meraní 5G.
pub fn set_fiveg_modes(rsrp: &str, sinr: &str) {
    let r = match rsrp {
        "SSS-RSRP" => 0,
        "DM_RS-RSRP" => 1,
        "PBCH-RSRP" => 2,
        "PSS-RSRP" => 3,
        "SSS_PBCH-RSRP" => 4,
        "SS_PBCH-RSRP" => 5,
        _ => 0,
    };
    FIVEG_RSRP_MODE.store(r, Ordering::Relaxed);

    let s = match sinr {
        "SSS-SINR" => 0,
        "DM_RS-SINR" => 1,
        "PBCH-SINR" => 2,
        "PSS-SINR" => 3,
        "SSS_PBCH-SINR" => 4,
        "SS_PBCH-SINR" => 5,
        _ => 0,
    };
    FIVEG_SINR_MODE.store(s, Ordering::Relaxed);
}

impl FiveGRecord {
    fn get_rsrp_by_mode(&self, mode: u8) -> Option<f64> {
        match mode {
            0 => self.sss_rsrp,
            1 => self.dm_rs_rsrp,
            2 => self.pbch_rsrp,
            3 => self.pss_rsrp,
            4 => self.sss_pbch_rsrp,
            5 => self.ss_pbch_rsrp,
            _ => self.sss_rsrp,
        }
    }

    fn get_sinr_by_mode(&self, mode: u8) -> Option<f64> {
        match mode {
            0 => self.sss_sinr,
            1 => self.dm_rs_sinr,
            2 => self.pbch_sinr,
            3 => self.pss_sinr,
            4 => self.sss_pbch_sinr,
            5 => self.ss_pbch_sinr,
            _ => self.sss_sinr,
        }
    }

    pub(super) fn set_rsrp_by_mode(&mut self, mode: u8, val: Option<f64>) {
        match mode {
            0 => self.sss_rsrp = val,
            1 => self.dm_rs_rsrp = val,
            2 => self.pbch_rsrp = val,
            3 => self.pss_rsrp = val,
            4 => self.sss_pbch_rsrp = val,
            5 => self.ss_pbch_rsrp = val,
            _ => self.sss_rsrp = val,
        }
    }

    pub(super) fn set_sinr_by_mode(&mut self, mode: u8, val: Option<f64>) {
        match mode {
            0 => self.sss_sinr = val,
            1 => self.dm_rs_sinr = val,
            2 => self.pbch_sinr = val,
            3 => self.pss_sinr = val,
            4 => self.sss_pbch_sinr = val,
            5 => self.ss_pbch_sinr = val,
            _ => self.sss_sinr = val,
        }
    }

    pub fn get_active_rsrp(&self) -> Option<f64> {
        self.get_rsrp_by_mode(FIVEG_RSRP_MODE.load(Ordering::Relaxed))
    }

    pub fn get_active_sinr(&self) -> Option<f64> {
        self.get_sinr_by_mode(FIVEG_SINR_MODE.load(Ordering::Relaxed))
    }

    pub fn set_active_rsrp(&mut self, val: Option<f64>) {
        self.set_rsrp_by_mode(FIVEG_RSRP_MODE.load(Ordering::Relaxed), val);
    }

    pub fn set_active_sinr(&mut self, val: Option<f64>) {
        self.set_sinr_by_mode(FIVEG_SINR_MODE.load(Ordering::Relaxed), val);
    }
}
