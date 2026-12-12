//! Merania 5G s voliteľnými stĺpcami pre RSRP a SINR.

use super::super::filters::apply_filter_common;
use super::{PointComparation, RecordFilter, RecordValidator};
use serde::{Deserialize, Serialize};
use std::{error::Error, path::PathBuf};

mod columns;
pub use columns::{set_fiveg_modes, FIVEG_RSRP_MODE, FIVEG_SINR_MODE};

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct FiveGRecord {
    #[serde(rename = "Date")]
    pub date: String,
    #[serde(rename = "Time")]
    pub time: String,
    #[serde(rename = "UTC")]
    pub utc: Option<i64>,
    #[serde(rename = "Latitude")]
    pub latitude: Option<f64>,
    #[serde(rename = "Longitude")]
    pub longitude: Option<f64>,
    #[serde(rename = "Altitude")]
    pub altitude: Option<f64>,
    #[serde(rename = "Speed")]
    pub speed: Option<f32>,
    #[serde(rename = "Heading")]
    pub heading: Option<f32>,
    #[serde(rename = "#Sat")]
    pub num_sat: Option<u8>,
    #[serde(rename = "NR-ARFCN")]
    pub nr_arfcn: Option<u32>,
    #[serde(rename = "SSRef")]
    pub ss_ref: Option<u64>,
    #[serde(rename = "Band")]
    pub band: Option<u16>,
    #[serde(rename = "PCI")]
    pub pci: Option<u16>,
    #[serde(rename = "SSB Idx")]
    pub ssb_idx: Option<u8>,
    #[serde(rename = "SSB Idx Mod8")]
    pub ssb_idx_mod8: Option<u8>,
    #[serde(rename = "SSB-RSSI")]
    pub ssb_rssi: Option<f64>,
    #[serde(rename = "SSS-SINR")]
    pub sss_sinr: Option<f64>,
    #[serde(rename = "SSS-RSRP")]
    pub sss_rsrp: Option<f64>,
    #[serde(rename = "SSS-RSRQ")]
    pub sss_rsrq: Option<f64>,
    #[serde(rename = "SSS-RePower")]
    pub sss_re_power: Option<f64>,
    #[serde(rename = "MCC")]
    pub mcc: Option<u16>,
    #[serde(rename = "MNC")]
    pub mnc: Option<u16>,
    #[serde(rename = "LAC")]
    pub lac: Option<u32>,
    #[serde(rename = "RNC-CellID(H)")]
    pub rnc_cell_id_h: Option<String>,
    #[serde(rename = "RNC-CellID(D)")]
    pub rnc_cell_id_d: Option<String>,
    #[serde(rename = "ToA(PPS)")]
    pub toa_pps: Option<f64>,
    #[serde(rename = "ToA(CIR)")]
    pub toa_cir: Option<f64>,
    #[serde(rename = "MIB_Sfn")]
    pub mib_sfn: Option<u32>,
    #[serde(rename = "MIB_ScsCommon30or120kHz")]
    pub mib_scs_common: Option<String>,
    #[serde(rename = "MIB_SsbSubcarrierOffset")]
    pub mib_ssb_subcarrier_offset: Option<u16>,
    #[serde(rename = "MIB_DmrsTypeAPositionPos3")]
    pub mib_dmrs_type_a_pos3: Option<String>,
    #[serde(rename = "MIB_PdcchConfigSib1")]
    pub mib_pdcch_config_sib1: Option<u32>,
    #[serde(rename = "MIB_CellNotBarred")]
    pub mib_cell_not_barred: Option<String>,
    #[serde(rename = "MIB_IntraFreqReselectionNotAllowed")]
    pub mib_intra_freq_reselection: Option<String>,
    #[serde(rename = "DM_RS-SINR")]
    pub dm_rs_sinr: Option<f64>,
    #[serde(rename = "DM_RS-RSRP")]
    pub dm_rs_rsrp: Option<f64>,
    #[serde(rename = "DM_RS-RSRQ")]
    pub dm_rs_rsrq: Option<f64>,
    #[serde(rename = "DM_RS-RePower")]
    pub dm_rs_re_power: Option<f64>,
    #[serde(rename = "PBCH-SINR")]
    pub pbch_sinr: Option<f64>,
    #[serde(rename = "PBCH-RSRP")]
    pub pbch_rsrp: Option<f64>,
    #[serde(rename = "PBCH-RSRQ")]
    pub pbch_rsrq: Option<f64>,
    #[serde(rename = "PBCH-RePower")]
    pub pbch_re_power: Option<f64>,
    #[serde(rename = "PSS-SINR")]
    pub pss_sinr: Option<f64>,
    #[serde(rename = "PSS-RSRP")]
    pub pss_rsrp: Option<f64>,
    #[serde(rename = "PSS-RSRQ")]
    pub pss_rsrq: Option<f64>,
    #[serde(rename = "PSS-RePower")]
    pub pss_re_power: Option<f64>,
    #[serde(rename = "SSS_PBCH-SINR")]
    pub sss_pbch_sinr: Option<f64>,
    #[serde(rename = "SSS_PBCH-RSRP")]
    pub sss_pbch_rsrp: Option<f64>,
    #[serde(rename = "SSS_PBCH-RSRQ")]
    pub sss_pbch_rsrq: Option<f64>,
    #[serde(rename = "SSS_PBCH-RePower")]
    pub sss_pbch_re_power: Option<f64>,
    #[serde(rename = "SS_PBCH-SINR")]
    pub ss_pbch_sinr: Option<f64>,
    #[serde(rename = "SS_PBCH-RSRP")]
    pub ss_pbch_rsrp: Option<f64>,
    #[serde(rename = "SS_PBCH-RSRQ")]
    pub ss_pbch_rsrq: Option<f64>,
    #[serde(rename = "SS_PBCH-RePower")]
    pub ss_pbch_re_power: Option<f64>,
    #[serde(rename = "PSS_CI-DtoL")]
    pub pss_ci_dtol: Option<f64>,
    #[serde(rename = "PSS_CI-DtoH")]
    pub pss_ci_dtoh: Option<f64>,
    #[serde(rename = "SSS_CI-DtoL")]
    pub sss_ci_dtol: Option<f64>,
    #[serde(rename = "SSS_CI-DtoH")]
    pub sss_ci_dtoh: Option<f64>,
    #[serde(rename = "DeviceID")]
    pub device_id: Option<u16>,
    #[serde(rename = "Add. PLMNs")]
    pub add_plmns: Option<String>,
}

impl RecordValidator for FiveGRecord {
    fn is_valid(&self) -> bool {
        self.latitude.is_some()
            && self.longitude.is_some()
            && self.get_active_rsrp().is_some()
            && self.get_active_sinr().is_some()
            && self.pci.is_some()
    }
}

impl RecordFilter for FiveGRecord {
    fn get_mcc(&self) -> Option<u16> {
        self.mcc
    }

    fn get_mnc(&self) -> Option<u16> {
        self.mnc
    }

    fn get_freq(&self) -> Option<u64> {
        self.ss_ref
    }

    fn get_lat(&self) -> Option<f64> {
        self.latitude
    }

    fn get_lon(&self) -> Option<f64> {
        self.longitude
    }

    fn get_date(&self) -> String {
        self.date.clone()
    }

    fn get_total_power(&self) -> Option<f64> {
        self.sss_re_power
    }

    fn get_rsrp(&self) -> Option<f64> {
        self.get_active_rsrp()
    }

    fn get_sinr(&self) -> Option<f64> {
        self.get_active_sinr()
    }

    fn get_5g_nr(&self) -> Option<String> {
        None
    }

    fn get_time(&self) -> String {
        self.time.clone()
    }

    fn set_lat(&mut self, val: f64) {
        self.latitude = Some(val);
    }

    fn set_lon(&mut self, val: f64) {
        self.longitude = Some(val);
    }

    fn set_mcc(&mut self, val: u16) {
        self.mcc = Some(val);
    }

    fn set_mnc(&mut self, val: u16) {
        self.mnc = Some(val);
    }

    fn get_signal_strength(&self) -> f64 {
        self.get_active_rsrp().unwrap_or(-999.0)
    }

    fn get_pci(&self) -> Option<u16> {
        self.pci
    }

    fn create_summary(records: &[Self]) -> Self {
        if records.is_empty() {
            return records[0].clone();
        }

        let first = &records[0];

        let first_date = records
            .iter()
            .find(|r| !r.date.is_empty())
            .map(|r| r.date.clone())
            .unwrap_or_else(|| first.date.clone());

        let first_time = records
            .iter()
            .find(|r| !r.time.is_empty())
            .map(|r| r.time.clone())
            .unwrap_or_else(|| first.time.clone());

        let mut summary = first.clone();
        summary.date = first_date;
        summary.time = first_time;

        // Každý stĺpec má vlastný počet dostupných vzoriek.
        let calculate_avg = |extractor: fn(&Self) -> Option<f64>| -> Option<f64> {
            let (sum, count) = records
                .iter()
                .filter_map(extractor)
                .fold((0.0, 0.0), |(acc_sum, acc_count), val| {
                    (acc_sum + val, acc_count + 1.0)
                });

            if count > 0.0 {
                Some((sum / count * 100.0).round() / 100.0)
            } else {
                None
            }
        };

        summary.set_rsrp_by_mode(0, calculate_avg(|r| r.sss_rsrp));
        summary.set_sinr_by_mode(0, calculate_avg(|r| r.sss_sinr));
        summary.set_rsrp_by_mode(1, calculate_avg(|r| r.dm_rs_rsrp));
        summary.set_sinr_by_mode(1, calculate_avg(|r| r.dm_rs_sinr));
        summary.set_rsrp_by_mode(2, calculate_avg(|r| r.pbch_rsrp));
        summary.set_sinr_by_mode(2, calculate_avg(|r| r.pbch_sinr));
        summary.set_rsrp_by_mode(3, calculate_avg(|r| r.pss_rsrp));
        summary.set_sinr_by_mode(3, calculate_avg(|r| r.pss_sinr));
        summary.set_rsrp_by_mode(4, calculate_avg(|r| r.sss_pbch_rsrp));
        summary.set_sinr_by_mode(4, calculate_avg(|r| r.sss_pbch_sinr));
        summary.set_rsrp_by_mode(5, calculate_avg(|r| r.ss_pbch_rsrp));
        summary.set_sinr_by_mode(5, calculate_avg(|r| r.ss_pbch_sinr));

        summary.sss_rsrq = calculate_avg(|r| r.sss_rsrq);
        summary.sss_re_power = calculate_avg(|r| r.sss_re_power);
        summary
    }

    fn create_dummy(&self, mcc: u16, mnc: u16) -> Self {
        let mut dummy = FiveGRecord {
            date: self.date.clone(),
            time: self.time.clone(),
            latitude: self.latitude,
            longitude: self.longitude,
            altitude: self.altitude,

            mcc: Some(mcc),
            mnc: Some(mnc),

            sss_rsrp: None,
            sss_sinr: None,

            utc: None,
            speed: None,
            heading: None,
            num_sat: None,
            nr_arfcn: None,
            ss_ref: None,
            band: None,
            pci: None,
            ssb_idx: None,
            ssb_idx_mod8: None,
            ssb_rssi: None,

            sss_rsrq: None,
            sss_re_power: None,

            lac: None,
            rnc_cell_id_h: None,
            rnc_cell_id_d: None,
            toa_pps: None,
            toa_cir: None,

            mib_sfn: None,
            mib_scs_common: None,
            mib_ssb_subcarrier_offset: None,
            mib_dmrs_type_a_pos3: None,
            mib_pdcch_config_sib1: None,
            mib_cell_not_barred: None,
            mib_intra_freq_reselection: None,

            dm_rs_sinr: None,
            dm_rs_rsrp: None,
            dm_rs_rsrq: None,
            dm_rs_re_power: None,

            pbch_sinr: None,
            pbch_rsrp: None,
            pbch_rsrq: None,
            pbch_re_power: None,

            pss_sinr: None,
            pss_rsrp: None,
            pss_rsrq: None,
            pss_re_power: None,

            sss_pbch_sinr: None,
            sss_pbch_rsrp: None,
            sss_pbch_rsrq: None,
            sss_pbch_re_power: None,

            ss_pbch_sinr: None,
            ss_pbch_rsrp: None,
            ss_pbch_rsrq: None,
            ss_pbch_re_power: None,

            pss_ci_dtol: None,
            pss_ci_dtoh: None,
            sss_ci_dtol: None,
            sss_ci_dtoh: None,

            device_id: None,
            add_plmns: None,
        };
        dummy.set_active_rsrp(Some(-174.0));
        dummy.set_active_sinr(Some(-100.0));
        dummy
    }

    fn apply_custom_filter(
        records: Vec<Self>,
        filter_files: Option<Vec<PathBuf>>,
        create_duplicates: bool,
    ) -> Result<Vec<Self>, Box<dyn Error>> {
        apply_filter_common(records, filter_files, create_duplicates)
    }
}

impl PointComparation for FiveGRecord {
    fn is_secondary_above_threshold(&self, threshold: f32) -> bool {
        self.get_active_sinr().unwrap_or(-999.0) > threshold as f64
    }

    fn is_primary_above_threshold_and_above_old(&self, threshold: f32, old_value: f64) -> bool {
        let active_rsrp = self.get_active_rsrp().unwrap_or(-999.0);
        active_rsrp > threshold as f64 && active_rsrp > old_value
    }
}
