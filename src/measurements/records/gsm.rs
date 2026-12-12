//! GSM merania a výber signálu podľa TotalPower.

use super::{RecordFilter, RecordValidator};
use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct GsmRecord {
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
    #[serde(rename = "ARFCN")]
    pub arfcn: Option<u16>,
    #[serde(rename = "Frequency")]
    pub frequency: Option<u64>,
    #[serde(rename = "MCC")]
    pub mcc: Option<u16>,
    #[serde(rename = "MNC")]
    pub mnc: Option<u16>,
    #[serde(rename = "LAC")]
    pub lac: Option<u32>,
    #[serde(rename = "CI")]
    pub ci: Option<u32>,
    #[serde(rename = "BSIC")]
    pub bsic: Option<u8>,
    #[serde(rename = "TotalPower")]
    pub total_power: Option<f64>,
    #[serde(rename = "SCHPower")]
    pub sch_power: Option<f64>,
    #[serde(rename = "C2I")]
    pub c2i: Option<f32>,
    #[serde(rename = "DeviceID")]
    pub device_id: Option<u16>,
}

impl RecordValidator for GsmRecord {
    fn is_valid(&self) -> bool {
        let total_power = self.total_power.unwrap_or(9999.0);
        let sch_power = self.sch_power.unwrap_or(9999.0);
        let speed = self.speed.unwrap_or(0.0);

        self.latitude.is_some()
            && self.longitude.is_some()
            && self.mcc.is_some()
            && self.mnc.is_some()
            && self.frequency.is_some()
            && self.total_power.is_some()
            && self.sch_power.is_some()
            && total_power < 40.0
            && sch_power < 40.0
            && speed <= 150.0
    }
}

impl RecordFilter for GsmRecord {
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
        self.total_power
    }

    fn get_rsrp(&self) -> Option<f64> {
        None
    }

    fn get_sinr(&self) -> Option<f64> {
        None
    }

    fn get_5g_nr(&self) -> Option<String> {
        None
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
        Some(u16::MAX)
    }

    fn get_signal_strength(&self) -> f64 {
        self.total_power.unwrap_or(-999.0)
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
            .unwrap_or_default();
        let first_time = records
            .iter()
            .find(|r| !r.time.is_empty())
            .map(|r| r.time.clone())
            .unwrap_or_default();

        let count = records.len() as f64;
        let sum_total: f64 = records.iter().filter_map(|r| r.total_power).sum();
        let avg_total = if count > 0.0 {
            (sum_total / count * 100.0).round() / 100.0
        } else {
            0.0
        };

        let sum_sch: f64 = records.iter().filter_map(|r| r.sch_power).sum();
        let avg_sch = if count > 0.0 {
            (sum_sch / count * 100.0).round() / 100.0
        } else {
            0.0
        };

        let mut summary = first.clone();
        summary.date = first_date;
        summary.time = first_time;
        summary.total_power = Some(avg_total);
        summary.sch_power = Some(avg_sch);

        summary
    }

    fn create_dummy(&self, mcc: u16, mnc: u16) -> Self {
        GsmRecord {
            date: self.date.clone(),
            time: self.time.clone(),
            latitude: self.latitude,
            longitude: self.longitude,
            altitude: self.altitude,

            mcc: Some(mcc),
            mnc: Some(mnc),

            total_power: Some(-174.0),
            sch_power: Some(-174.0),

            utc: None,
            frequency: None,
            speed: None,
            heading: None,
            num_sat: None,
            arfcn: None,
            lac: None,
            ci: None,
            bsic: None,
            c2i: None,
            device_id: None,
        }
    }
}
