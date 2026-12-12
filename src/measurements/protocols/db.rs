//! Výpočet hodnôt pre jednotlivé stĺpce protokolu DB.

use super::super::records::has_5g_nr_yes;
use super::GsmRecord;
use super::{FiveGRecord, GridSquare, LteRecord, RecordFilter};
use std::collections::{HashMap, HashSet};

/// Vyhodnotí GSM podľa TotalPower a korekcií merania.
pub(super) fn calculate_protocol_db_gsm_data(
    records: &Vec<(GsmRecord, GridSquare)>,
    table_rows: &HashMap<(u32, u32), (u16, u16)>,
    correction_height_value: f32,
    correction_environment_value: f32,
    total_power_value: f32,
) -> (HashMap<(u32, u32), Vec<f64>>, String) {
    let mut result = HashMap::new();

    let limit = total_power_value + correction_height_value + correction_environment_value;

    let mut all_zones_count = 0;
    let mut all_people_count: i32 = 0;

    for (pos, (mcc, mnc)) in table_rows {
        let all_records: Vec<&(GsmRecord, GridSquare)> = records
            .iter()
            .filter(|(record, _)| record.get_mcc() == Some(*mcc) && record.get_mnc() == Some(*mnc))
            .collect();

        let total_zones = all_records.len() as f64;
        all_zones_count = total_zones as i32;

        let total_people: i32 = all_records
            .iter()
            .map(|(_, square)| square.pocet_obyv)
            .sum();
        all_people_count = total_people;

        let covered_records: Vec<&&(GsmRecord, GridSquare)> = all_records
            .iter()
            .filter(|(record, _)| record.get_total_power().unwrap_or(-999.0) as f32 >= limit)
            .collect();

        let covered_zones = covered_records.len() as f64;
        let uncovered_zones = total_zones - covered_zones;

        let covered_people: i32 = covered_records
            .iter()
            .map(|(_, square)| square.pocet_obyv)
            .sum();
        let uncovered_people = total_people - covered_people;

        let fill = if total_zones > 0.0 {
            vec![
                uncovered_zones / total_zones,
                covered_zones,
                uncovered_zones,
                if total_people > 0 {
                    uncovered_people as f64 / total_people as f64
                } else {
                    0.0
                },
                covered_people as f64,
                uncovered_people as f64,
            ]
        } else {
            vec![0.0, 0.0, 0.0, 0.0, 0.0, 0.0]
        };

        result.insert(*pos, fill);
    }

    (
        result,
        if records.len() > 0 {
            format!("{}/{}", all_zones_count, all_people_count)
        } else {
            String::from("0/0")
        },
    )
}

/// Vyhodnotí LTE podľa prahov RSRP a SINR.
pub(super) fn calculate_protocol_db_lte_data(
    records: &Vec<(LteRecord, GridSquare)>,
    table_rows: &HashMap<(u32, u32), (u16, u16)>,
    correction_height_value: f32,
    correction_environment_value: f32,
    rsrp_value: f32,
    sinr_value: f32,
) -> (HashMap<(u32, u32), Vec<f64>>, String) {
    let mut result = HashMap::new();

    let limit = rsrp_value + correction_height_value + correction_environment_value;

    let mut all_zones_count = 0;
    let mut all_people_count: i32 = 0;

    for (pos, (mcc, mnc)) in table_rows {
        let all_records: Vec<&(LteRecord, GridSquare)> = records
            .iter()
            .filter(|(record, _)| record.get_mcc() == Some(*mcc) && record.get_mnc() == Some(*mnc))
            .collect();

        let total_zones = all_records.len() as f64;
        all_zones_count = total_zones as i32;

        let total_people: i32 = all_records
            .iter()
            .map(|(_, square)| square.pocet_obyv)
            .sum();
        all_people_count = total_people;

        let covered_records: Vec<&&(LteRecord, GridSquare)> = all_records
            .iter()
            .filter(|(record, _)| {
                record.get_rsrp().unwrap_or(-999.0) as f32 >= limit
                    && record.get_sinr().unwrap_or(-999.0) as f32 >= sinr_value
            })
            .collect();

        let covered_zones = covered_records.len() as f64;
        let uncovered_zones = total_zones - covered_zones;

        let covered_people: i32 = covered_records
            .iter()
            .map(|(_, square)| square.pocet_obyv)
            .sum();
        let uncovered_people = total_people - covered_people;

        let fill = if total_zones > 0.0 {
            vec![
                uncovered_zones / total_zones,
                covered_zones,
                uncovered_zones,
                if total_people > 0 {
                    uncovered_people as f64 / total_people as f64
                } else {
                    0.0
                },
                covered_people as f64,
                uncovered_people as f64,
            ]
        } else {
            vec![0.0, 0.0, 0.0, 0.0, 0.0, 0.0]
        };

        result.insert(*pos, fill);
    }

    (
        result,
        if records.len() > 0 {
            format!("{}/{}", all_zones_count, all_people_count)
        } else {
            String::from("0/0")
        },
    )
}

/// Pri NSA overí LTE kotvu pre daného operátora aj identifikátor zóny.
pub(super) fn calculate_protocol_db_5g_data(
    fiveg_records: &Vec<(FiveGRecord, GridSquare)>,
    lte_records: &Vec<(LteRecord, GridSquare)>,
    table_rows: &HashMap<(u32, u32), (u16, u16)>,
    correction_height_value: f32,
    correction_environment_value: f32,
    rsrp_value: f32,
    sinr_value: f32,
    nsa_mode: bool,
) -> (HashMap<(u32, u32), Vec<f64>>, String) {
    let mut result = HashMap::new();

    let limit = rsrp_value + correction_height_value + correction_environment_value;

    let mut all_zones_count = 0;
    let mut all_people_count: i32 = 0;

    let mut lte_covered_squares: HashMap<(u16, u16), HashSet<u32>> = HashMap::new();
    if nsa_mode {
        for (record, grid) in lte_records {
            if let (Some(mcc), Some(mnc)) = (record.get_mcc(), record.get_mnc()) {
                if record.get_rsrp().unwrap_or(-999.0) as f32 >= limit
                    && record.get_sinr().unwrap_or(-999.0) as f32 >= sinr_value
                    && has_5g_nr_yes(record.get_5g_nr().as_deref())
                {
                    lte_covered_squares
                        .entry((mcc, mnc))
                        .or_insert_with(HashSet::new)
                        .insert(grid.id);
                }
            }
        }
    }

    for (pos, (mcc, mnc)) in table_rows {
        let all_records: Vec<&(FiveGRecord, GridSquare)> = fiveg_records
            .iter()
            .filter(|(record, _)| record.get_mcc() == Some(*mcc) && record.get_mnc() == Some(*mnc))
            .collect();

        let total_zones = all_records.len() as f64;
        all_zones_count = total_zones as i32;

        let total_people: i32 = all_records
            .iter()
            .map(|(_, square)| square.pocet_obyv)
            .sum();
        all_people_count = total_people;

        let covered_records: Vec<&&(FiveGRecord, GridSquare)> = all_records
            .iter()
            .filter(|(record, grid)| {
                record.get_rsrp().unwrap_or(-999.0) as f32 >= limit
                    && record.get_sinr().unwrap_or(-999.0) as f32 >= sinr_value
                    && (!nsa_mode
                        || lte_covered_squares
                            .get(&(*mcc, *mnc))
                            .map_or(false, |set| set.contains(&grid.id)))
            })
            .collect();

        let covered_zones = covered_records.len() as f64;
        let uncovered_zones = total_zones - covered_zones;

        let covered_people: i32 = covered_records
            .iter()
            .map(|(_, square)| square.pocet_obyv)
            .sum();
        let uncovered_people = total_people - covered_people;

        let fill = if total_zones > 0.0 {
            vec![
                uncovered_zones / total_zones,
                covered_zones,
                uncovered_zones,
                if total_people > 0 {
                    uncovered_people as f64 / total_people as f64
                } else {
                    0.0
                },
                covered_people as f64,
                uncovered_people as f64,
            ]
        } else {
            vec![0.0, 0.0, 0.0, 0.0, 0.0, 0.0]
        };

        result.insert(*pos, fill);
    }

    (
        result,
        if fiveg_records.len() > 0 {
            format!("{}/{}", all_zones_count, all_people_count)
        } else {
            String::from("0/0")
        },
    )
}
