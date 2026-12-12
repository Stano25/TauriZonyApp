//! Zápis bodov do CSV a príprava riadkov pre Excel.

use super::super::csv_io::get_headers;
use super::{FiveGRecord, Point, RecordFilter, RecordPoint, RecordPointMobile};
use crate::errors;
use serde::Serialize;
use std::{collections::HashMap, error::Error, io::Write, path::PathBuf};

/// Zapíše vybrané merania jednotlivých operátorov.
pub(super) fn save_points_to_csv<T>(
    file_path: PathBuf,
    records: &HashMap<(Point, u16, u16), T>,
) -> Result<(), Box<dyn Error>>
where
    T: Serialize,
{
    let mut file = std::fs::File::create(file_path).map_err(errors::io)?;

    writeln!(file, "").map_err(errors::io)?;

    let mut wtr = csv::WriterBuilder::new()
        .has_headers(true)
        .delimiter(b';')
        .from_writer(file);

    for record in records.values() {
        wtr.serialize(record).map_err(errors::csv)?;
    }

    wtr.flush().map_err(errors::io)?;
    Ok(())
}

#[derive(Serialize)]
struct MobileNrCsvRow {
    #[serde(rename = "5G nr")]
    nr_5g: i32,
}

/// Rozšíri CSV meraní o príznak 5G NR z LTE kotvy.
pub(super) fn save_mobile_points_to_csv(
    file_path: PathBuf,
    records: &HashMap<(Point, u16, u16), FiveGRecord>,
    nr_map: &HashMap<(Point, u16, u16), i32>,
) -> Result<(), Box<dyn Error>> {
    let mut file = std::fs::File::create(file_path).map_err(errors::io)?;
    writeln!(file, "").map_err(errors::io)?;

    let mut wtr = csv::WriterBuilder::new()
        .has_headers(false)
        .delimiter(b';')
        .from_writer(file);

    if let Some((key, sample_record)) = records.iter().next() {
        let mut headers = get_headers(sample_record)?;
        headers.push("5G nr".to_string());
        wtr.write_record(&headers).map_err(errors::csv)?;

        let first_nr = nr_map.get(key).cloned().unwrap_or(0);
        wtr.serialize((sample_record, MobileNrCsvRow { nr_5g: first_nr }))
            .map_err(errors::csv)?;

        for (iter_key, record) in records.iter().skip(1) {
            let nr_value = nr_map.get(iter_key).cloned().unwrap_or(0);
            wtr.serialize((record, MobileNrCsvRow { nr_5g: nr_value }))
                .map_err(errors::csv)?;
        }
    }

    wtr.flush().map_err(errors::io)?;
    Ok(())
}

/// Zlúči operátorov na rovnakých súradniciach do jedného riadka pre Excel.
pub(super) fn get_records_vec<T>(records_hash: &HashMap<(Point, u16, u16), T>) -> Vec<RecordPoint>
where
    T: RecordFilter + Clone,
{
    let mut record_points_vec: Vec<RecordPoint> = Vec::new();

    for ((_point_key, mcc, mnc), record) in records_hash {
        let r_lat = record.get_lat().unwrap_or(0.0);
        let r_lon = record.get_lon().unwrap_or(0.0);
        let r_rsrp = record.get_rsrp().unwrap_or(-140.0);
        let r_sinr = record.get_sinr().unwrap_or(-20.0);

        let r_freq_mhz = record.get_freq().unwrap_or(0) as f64 / 1_000_000.0;

        let existing_point = record_points_vec
            .iter_mut()
            .find(|rp| rp.lat == r_lat && rp.lon == r_lon);

        match existing_point {
            Some(point) => {
                point
                    .values
                    .insert((*mcc, *mnc), (r_rsrp, r_sinr, r_freq_mhz));
            }
            None => {
                let mut vals = HashMap::new();
                vals.insert((*mcc, *mnc), (r_rsrp, r_sinr, r_freq_mhz));

                let new_point = RecordPoint {
                    date: record.get_date(),
                    time: record.get_time(),
                    lat: r_lat,
                    lon: r_lon,
                    values: vals,
                };
                record_points_vec.push(new_point);
            }
        }
    }

    record_points_vec
}

/// Pripraví riadky NSA vrátane príznaku NR pre každého operátora.
pub(super) fn get_mobile_records_vec(
    records_hash: &HashMap<(Point, u16, u16), FiveGRecord>,
    nr_map: &HashMap<(Point, u16, u16), i32>,
) -> Vec<RecordPointMobile> {
    let mut record_points_vec: Vec<RecordPointMobile> = Vec::new();

    for ((point_key, mcc, mnc), record) in records_hash {
        let r_lat = record.get_lat().unwrap_or(point_key.lat);
        let r_lon = record.get_lon().unwrap_or(point_key.lon);
        let r_rsrp = record.get_rsrp().unwrap_or(-140.0);
        let r_sinr = record.get_sinr().unwrap_or(-20.0);
        let r_freq_mhz = record.get_freq().unwrap_or(0) as f64 / 1_000_000.0;
        let nr_flag = nr_map.get(&(*point_key, *mcc, *mnc)).cloned().unwrap_or(0);

        let existing_point = record_points_vec
            .iter_mut()
            .find(|rp| rp.lat == r_lat && rp.lon == r_lon);

        match existing_point {
            Some(point) => {
                point
                    .values
                    .insert((*mcc, *mnc), (r_rsrp, r_sinr, r_freq_mhz, nr_flag));
            }
            None => {
                let mut vals = HashMap::new();
                vals.insert((*mcc, *mnc), (r_rsrp, r_sinr, r_freq_mhz, nr_flag));

                record_points_vec.push(RecordPointMobile {
                    date: record.get_date(),
                    time: record.get_time(),
                    lat: r_lat,
                    lon: r_lon,
                    values: vals,
                });
            }
        }
    }

    record_points_vec
}
