//! LTE merania vrátane príznaku dostupnosti 5G NR.

use super::super::filters::apply_filter_common;
use super::{PointComparation, RecordFilter, RecordValidator};
use serde::{Deserialize, Serialize};
use std::{error::Error, path::PathBuf};

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct LteRecord {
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
    #[serde(rename = "EARFCN")]
    pub earfcn: Option<u32>,
    #[serde(rename = "Frequency")]
    pub frequency: Option<u64>,
    #[serde(rename = "PCI")]
    pub pci: Option<u16>,
    #[serde(rename = "MCC")]
    pub mcc: Option<u16>,
    #[serde(rename = "MNC")]
    pub mnc: Option<u16>,
    #[serde(rename = "TAC")]
    pub tac: Option<u32>,
    #[serde(rename = "CI")]
    pub ci: Option<u32>,
    #[serde(rename = "eNodeB-ID")]
    pub enodeb_id: Option<u32>,
    #[serde(rename = "cellID")]
    pub cell_id: Option<u16>,
    #[serde(rename = "BW")]
    pub bandwidth: Option<f32>,
    #[serde(rename = "SymPerSlot")]
    pub sym_per_slot: Option<u8>,
    #[serde(rename = "Power")]
    pub power: Option<f64>,
    #[serde(rename = "SINR")]
    pub sinr: Option<f64>,
    #[serde(rename = "RSRP")]
    pub rsrp: Option<f64>,
    #[serde(rename = "RSRQ")]
    pub rsrq: Option<f32>,
    #[serde(rename = "4G-Drift")]
    pub drift_4g: Option<f32>,
    #[serde(rename = "Sigma-4G-Drift")]
    pub sigma_drift_4g: Option<f32>,
    #[serde(rename = "TimeOfArrival")]
    pub time_of_arrival: Option<f64>,
    #[serde(rename = "TimeOfArrivalFN")]
    pub time_of_arrival_fn: Option<u32>,
    #[serde(rename = "LTE-M")]
    pub lte_m: String,
    #[serde(rename = "5G NR")]
    pub nr_5g: String,
    #[serde(rename = "eNodeB Tx Ports")]
    pub enodeb_tx_ports: Option<u8>,
    #[serde(rename = "SIB2 eMBMS/DSS")]
    pub sib2_embms_dss: String,
    #[serde(rename = "MIB dl_Bandwidth(MHz)")]
    pub mib_dl_bandwidth: Option<f32>,
}

impl RecordValidator for LteRecord {
    fn is_valid(&self) -> bool {
        let rsrp = self.rsrp.unwrap_or(9999.0);
        let speed = self.speed.unwrap_or(0.0);

        self.latitude.is_some()
            && self.longitude.is_some()
            && self.mcc.is_some()
            && self.mnc.is_some()
            && self.sinr.is_some()
            && self.rsrp.is_some()
            && rsrp < 40.0
            && speed <= 150.0
            && self.pci.is_some()
    }
}

impl RecordFilter for LteRecord {
    fn get_mcc(&self) -> Option<u16> {
        self.mcc
    }

    fn get_mnc(&self) -> Option<u16> {
        self.mnc
    }

    fn get_freq(&self) -> Option<u64> {
        self.frequency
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
        None
    }

    fn get_rsrp(&self) -> Option<f64> {
        self.rsrp
    }

    fn get_sinr(&self) -> Option<f64> {
        self.sinr
    }

    fn get_5g_nr(&self) -> Option<String> {
        Some(self.nr_5g.clone())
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

    fn get_time(&self) -> String {
        self.time.clone()
    }

    fn get_pci(&self) -> Option<u16> {
        self.pci
    }

    fn get_signal_strength(&self) -> f64 {
        self.rsrp.unwrap_or(-999.0)
    }

    fn create_summary(records: &[Self]) -> Self {
        if records.is_empty() {
            return records[0].clone();
        }

        let first = &records[0];

        let fixed_mcc = first.mcc;
        let fixed_mnc = first.mnc;
        let fixed_freq = first.frequency;

        let first_date = records
            .iter()
            .find(|r| !r.date.is_empty())
            .map(|r| r.date.clone())
            .unwrap_or_default();
        let first_time = records
            .iter()
            .find(|r| !r.time.is_empty())
            .map(|r| r.time.clone())
            .unwrap_or_default();

        let first_utc = records.iter().find_map(|r| r.utc);
        let first_lat = records.first().and_then(|r| r.latitude);
        let first_lon = records.first().and_then(|r| r.longitude);

        let count = records.len() as f64;

        let sum_rsrp: f64 = records.iter().filter_map(|r| r.rsrp).sum();
        let avg_rsrp = if count > 0.0 {
            (sum_rsrp / count * 100.0).round() / 100.0
        } else {
            0.0
        };

        let sum_sinr: f64 = records.iter().filter_map(|r| r.sinr).sum();
        let avg_sinr = if count > 0.0 {
            (sum_sinr / count * 100.0).round() / 100.0
        } else {
            0.0
        };

        let sum_power: f64 = records.iter().filter_map(|r| r.power).sum();
        let avg_power = if count > 0.0 {
            (sum_power / count * 100.0).round() / 100.0
        } else {
            0.0
        };

        let mut summary = first.clone();
        summary.date = first_date;
        summary.time = first_time;
        summary.utc = first_utc;
        summary.latitude = first_lat;
        summary.longitude = first_lon;

        summary.rsrp = Some(avg_rsrp);
        summary.sinr = Some(avg_sinr);
        summary.power = Some(avg_power);

        summary
    }

    fn create_dummy(&self, mcc: u16, mnc: u16) -> Self {
        LteRecord {
            date: self.date.clone(),
            time: self.time.clone(),
            latitude: self.latitude,
            longitude: self.longitude,
            altitude: self.altitude,

            mcc: Some(mcc),
            mnc: Some(mnc),

            power: Some(-174.0),
            rsrp: Some(-174.0),
            sinr: Some(-100.0),

            utc: None,
            speed: None,
            heading: None,
            num_sat: None,
            earfcn: None,
            frequency: None,
            pci: None,
            tac: None,
            ci: None,
            enodeb_id: None,
            cell_id: None,
            bandwidth: None,
            sym_per_slot: None,
            rsrq: None,
            drift_4g: None,
            sigma_drift_4g: None,
            time_of_arrival: None,
            time_of_arrival_fn: None,
            lte_m: String::new(),
            nr_5g: String::new(),
            enodeb_tx_ports: None,
            sib2_embms_dss: String::new(),
            mib_dl_bandwidth: None,
        }
    }

    fn apply_custom_filter(
        records: Vec<Self>,
        filter_files: Option<Vec<PathBuf>>,
        create_duplicates: bool,
    ) -> Result<Vec<Self>, Box<dyn Error>> {
        apply_filter_common(records, filter_files, create_duplicates)
    }
}

impl PointComparation for LteRecord {
    fn is_secondary_above_threshold(&self, threshold: f32) -> bool {
        self.sinr.unwrap() > threshold as f64
    }

    fn is_primary_above_threshold_and_above_old(&self, threshold: f32, old_value: f64) -> bool {
        self.rsrp.unwrap() > threshold as f64 && self.rsrp.unwrap() > old_value
    }
}
