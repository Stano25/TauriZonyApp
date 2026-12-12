//! Pokrytie zón a obyvateľov pre štandardný protokol.

use super::super::records::has_5g_nr_yes;
use super::{FiveGRecord, GridSquare, LteRecord, RecordFilter};
use std::collections::{HashMap, HashSet};

/// Vyhodnotí pokrytie GSM alebo LTE s korekciami pre vonkajšie a vnútorné prostredie.
pub(super) fn calculate_protocol_data<T>(
    records: &Vec<(T, GridSquare)>,
    table_rows: &HashMap<(u32, u32), (u16, u16)>,
    correction_height_value: f32,
    correction_surauding_value: f32,
    total_power_value: f32,
    rsrp_value: f32,
    sinr_value: f32,
    nr_5g: bool,
) -> (HashMap<(u32, u32), Vec<(f32, i32)>>, String)
where
    T: RecordFilter,
{
    let mut result = HashMap::new();

    let is_lte_mode = records
        .first()
        .and_then(|(record, _)| record.get_rsrp())
        .is_some();

    let base_value = if is_lte_mode {
        rsrp_value
    } else {
        total_power_value
    };

    let limit_outside = base_value + correction_height_value;
    let limit_inside = base_value + correction_height_value + correction_surauding_value;

    let mut all_zones_count = 0;
    let mut all_people_count: i32 = 0;

    for (pos, (mcc, mnc)) in table_rows {
        let all_records = records
            .iter()
            .filter(|(record, _)| record.get_mcc() == Some(*mcc) && record.get_mnc() == Some(*mnc))
            .collect::<Vec<&(T, GridSquare)>>();
        let all_count = all_records.len() as f32;
        all_zones_count = all_count as i32;
        let all_count_people: i32 = all_records
            .iter()
            .map(|(_, square)| square.pocet_obyv)
            .sum();
        all_people_count = all_count_people;

        let valid_records_outside = if is_lte_mode && nr_5g {
            all_records
                .iter()
                .filter(|(record, _)| {
                    record.get_rsrp().unwrap() as f32 >= limit_outside
                        && record.get_sinr().unwrap() as f32 >= sinr_value
                        && has_5g_nr_yes(record.get_5g_nr().as_deref())
                })
                .collect::<Vec<&&(T, GridSquare)>>()
        } else if is_lte_mode {
            all_records
                .iter()
                .filter(|(record, _)| {
                    record.get_rsrp().unwrap() as f32 >= limit_outside
                        && record.get_sinr().unwrap() as f32 >= sinr_value
                })
                .collect::<Vec<&&(T, GridSquare)>>()
        } else {
            all_records
                .iter()
                .filter(|(record, _)| limit_outside <= record.get_total_power().unwrap() as f32)
                .collect::<Vec<&&(T, GridSquare)>>()
        };

        let valid_count_outside = valid_records_outside.len() as f32;
        let all_count_people_outside: i32 = valid_records_outside
            .iter()
            .map(|(_, square)| square.pocet_obyv)
            .sum();

        let valid_records_inside = if is_lte_mode && nr_5g {
            all_records
                .iter()
                .filter(|(record, _)| {
                    record.get_rsrp().unwrap() as f32 >= limit_inside
                        && record.get_sinr().unwrap() as f32 >= sinr_value
                        && has_5g_nr_yes(record.get_5g_nr().as_deref())
                })
                .collect::<Vec<&&(T, GridSquare)>>()
        } else if is_lte_mode {
            all_records
                .iter()
                .filter(|(record, _)| {
                    record.get_rsrp().unwrap() as f32 >= limit_inside
                        && record.get_sinr().unwrap() as f32 >= sinr_value
                })
                .collect::<Vec<&&(T, GridSquare)>>()
        } else {
            all_records
                .iter()
                .filter(|(record, _)| limit_inside <= record.get_total_power().unwrap() as f32)
                .collect::<Vec<&&(T, GridSquare)>>()
        };

        let valid_count_inside = valid_records_inside.len() as f32;
        let all_count_people_inside: i32 = valid_records_inside
            .iter()
            .map(|(_, square)| square.pocet_obyv)
            .sum();

        let fill = if all_count > 0.0 {
            vec![
                (valid_count_outside / all_count, valid_count_outside as i32),
                (valid_count_inside / all_count, valid_count_inside as i32),
                (
                    if all_count_people > 0 {
                        (all_count_people_outside as f32) / (all_count_people as f32)
                    } else {
                        0.0
                    },
                    all_count_people_outside,
                ),
                (
                    if all_count_people > 0 {
                        (all_count_people_inside as f32) / (all_count_people as f32)
                    } else {
                        0.0
                    },
                    all_count_people_inside,
                ),
            ]
        } else {
            vec![(0.0, 0), (0.0, 0), (0.0, 0), (0.0, 0)]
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

/// V režime NSA musí v rovnakej zóne vyhovovať aj LTE kotva s podporou NR.
pub(super) fn calculate_protocol_5g_data(
    records: &Vec<(FiveGRecord, GridSquare)>,
    lte_records: &Vec<(LteRecord, GridSquare)>,
    table_rows: &HashMap<(u32, u32), (u16, u16)>,
    correction_height_value: f32,
    correction_surauding_value: f32,
    rsrp_value: f32,
    sinr_value: f32,
    nsa_mode: bool,
) -> (HashMap<(u32, u32), Vec<(f32, i32)>>, String) {
    let mut result = HashMap::new();

    let limit_outside = rsrp_value + correction_height_value;
    let limit_inside = rsrp_value + correction_height_value + correction_surauding_value;

    let mut lte_valid_outside: HashMap<(u16, u16), HashSet<u32>> = HashMap::new();
    let mut lte_valid_inside: HashMap<(u16, u16), HashSet<u32>> = HashMap::new();

    if nsa_mode {
        for (record, grid) in lte_records {
            if has_5g_nr_yes(record.get_5g_nr().as_deref()) {
                if let (Some(mcc), Some(mnc)) = (record.get_mcc(), record.get_mnc()) {
                    if record.get_rsrp().unwrap_or(-999.0) as f32 >= limit_outside
                        && record.get_sinr().unwrap_or(-999.0) as f32 >= sinr_value
                    {
                        lte_valid_outside
                            .entry((mcc, mnc))
                            .or_insert_with(HashSet::new)
                            .insert(grid.id);
                    }
                    if record.get_rsrp().unwrap_or(-999.0) as f32 >= limit_inside
                        && record.get_sinr().unwrap_or(-999.0) as f32 >= sinr_value
                    {
                        lte_valid_inside
                            .entry((mcc, mnc))
                            .or_insert_with(HashSet::new)
                            .insert(grid.id);
                    }
                }
            }
        }
    }

    let mut all_zones_count = 0;
    let mut all_people_count: i32 = 0;

    for (pos, (mcc, mnc)) in table_rows {
        let all_records = records
            .iter()
            .filter(|(record, _)| record.get_mcc() == Some(*mcc) && record.get_mnc() == Some(*mnc))
            .collect::<Vec<&(FiveGRecord, GridSquare)>>();
        let all_count = all_records.len() as f32;
        all_zones_count = all_count as i32;
        let all_count_people: i32 = all_records
            .iter()
            .map(|(_, square)| square.pocet_obyv)
            .sum();

        all_people_count = all_count_people;

        let valid_records_outside = all_records
            .iter()
            .filter(|(record, grid)| {
                record.get_rsrp().unwrap() as f32 >= limit_outside
                    && record.get_sinr().unwrap() as f32 >= sinr_value
                    && (!nsa_mode
                        || lte_valid_outside
                            .get(&(*mcc, *mnc))
                            .map_or(false, |set| set.contains(&grid.id)))
            })
            .collect::<Vec<&&(FiveGRecord, GridSquare)>>();

        let valid_count_outside = valid_records_outside.len() as f32;
        let all_count_people_outside: i32 = valid_records_outside
            .iter()
            .map(|(_, square)| square.pocet_obyv)
            .sum();

        let valid_records_inside = all_records
            .iter()
            .filter(|(record, grid)| {
                record.get_rsrp().unwrap() as f32 >= limit_inside
                    && record.get_sinr().unwrap() as f32 >= sinr_value
                    && (!nsa_mode
                        || lte_valid_inside
                            .get(&(*mcc, *mnc))
                            .map_or(false, |set| set.contains(&grid.id)))
            })
            .collect::<Vec<&&(FiveGRecord, GridSquare)>>();

        let valid_count_inside = valid_records_inside.len() as f32;
        let all_count_people_inside: i32 = valid_records_inside
            .iter()
            .map(|(_, square)| square.pocet_obyv)
            .sum();

        let fill = if all_count > 0.0 {
            vec![
                (valid_count_outside / all_count, valid_count_outside as i32),
                (valid_count_inside / all_count, valid_count_inside as i32),
                (
                    if all_count_people > 0 {
                        (all_count_people_outside as f32) / (all_count_people as f32)
                    } else {
                        0.0
                    },
                    all_count_people_outside,
                ),
                (
                    if all_count_people > 0 {
                        (all_count_people_inside as f32) / (all_count_people as f32)
                    } else {
                        0.0
                    },
                    all_count_people_inside,
                ),
            ]
        } else {
            vec![(0.0, 0), (0.0, 0), (0.0, 0), (0.0, 0)]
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
