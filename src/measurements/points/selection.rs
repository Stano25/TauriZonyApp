//! Výber meraní v okolí stredu bodu.

use super::{Point, PointComparation, RecordFilter};
use std::{
    collections::{HashMap, HashSet},
    error::Error,
};

/// Určí stred zo všetkých polôh a zoskupí merania v zadanom polomere.
pub(super) fn assign_records_point<T>(
    records: Vec<T>,
    max_distance: f64,
) -> Result<HashMap<Point, HashMap<(u16, u16, u64, u16), Vec<T>>>, Box<dyn Error>>
where
    T: RecordFilter + Clone,
{
    let mut sum_lat = 0.0;
    let mut sum_lon = 0.0;
    let mut count = 0;

    for record in &records {
        if let (Some(lat), Some(lon)) = (record.get_lat(), record.get_lon()) {
            sum_lat += lat;
            sum_lon += lon;
            count += 1;
        }
    }

    if count == 0 {
        return Ok(HashMap::new());
    }

    let avg_lat = sum_lat / count as f64;
    let avg_lon = sum_lon / count as f64;

    let center_point = Point::new(avg_lat, avg_lon);

    let mut cells_map: HashMap<(u16, u16, u64, u16), Vec<T>> = HashMap::new();

    for record in records {
        if let (Some(lat), Some(lon), Some(mcc), Some(mnc), Some(freq), Some(pci)) = (
            record.get_lat(),
            record.get_lon(),
            record.get_mcc(),
            record.get_mnc(),
            record.get_freq(),
            record.get_pci(),
        ) {
            let current_point = Point::new(lat, lon);

            if center_point.distance_to(&current_point) <= max_distance {
                let cell_key = (mcc, mnc, freq, pci);

                cells_map
                    .entry(cell_key)
                    .or_insert_with(Vec::new)
                    .push(record);
            }
        }
    }

    let mut hash_map: HashMap<Point, HashMap<(u16, u16, u64, u16), Vec<T>>> = HashMap::new();

    if !cells_map.is_empty() {
        hash_map.insert(center_point, cells_map);
    }

    Ok(hash_map)
}

/// Porovná súhrny buniek pre každú kombináciu bodu a operátora.
pub(super) fn get_best_point_records<T>(
    records_hash: HashMap<Point, HashMap<(u16, u16, u64, u16), Vec<T>>>,
    threshold_sinr: f32,
    threshold_rsrp: f32,
) -> HashMap<(Point, u16, u16), T>
where
    T: RecordFilter + Clone + PointComparation,
{
    let mut best_records_map: HashMap<(Point, u16, u16), T> = HashMap::new();

    for (point, inner_map) in records_hash {
        for ((mcc, mnc, _freq, _pci), records_vec) in inner_map {
            let mut found_best = false;
            if records_vec.is_empty() {
                continue;
            }

            let summary_record = T::create_summary(&records_vec);

            let key = (point, mcc, mnc);

            best_records_map
                .entry(key.clone())
                .and_modify(|current_best| {
                    if summary_record.is_secondary_above_threshold(threshold_sinr)
                        && summary_record.is_primary_above_threshold_and_above_old(
                            threshold_rsrp,
                            current_best.get_signal_strength(),
                        )
                    {
                        *current_best = summary_record.clone();
                        found_best = true;
                    }
                })
                .or_insert(summary_record.clone());

            // Ak sa záznam nevymenil podľa prahov, ešte sa porovná samotná sila signálu.
            if !found_best {
                best_records_map
                    .entry(key)
                    .and_modify(|current_best| {
                        if summary_record.get_signal_strength() > current_best.get_signal_strength()
                        {
                            *current_best = summary_record.clone();
                        }
                    })
                    .or_insert(summary_record);
            }
        }
    }

    best_records_map
}

/// Doplní vzorové záznamy pre operátorov, ktorí v bode chýbajú.
pub(super) fn generate_missing_point_records<T>(
    best_records_map: HashMap<(Point, u16, u16), T>,
) -> HashMap<(Point, u16, u16), T>
where
    T: RecordFilter + Clone,
{
    let mut templates: HashMap<Point, T> = HashMap::new();

    let mut best_records_map = best_records_map;

    let mut target_mccs_mncs: HashMap<u16, HashSet<u16>> =
        HashMap::from([(231, HashSet::from([1, 2, 3, 6]))]);

    for ((point, mcc, mnc), record) in &best_records_map {
        if !templates.contains_key(point) {
            templates.insert(*point, record.clone());
        }

        target_mccs_mncs.entry(*mcc).or_default().insert(*mnc);
    }

    for (point, template) in templates {
        for (target_mcc, mncs) in &target_mccs_mncs {
            for target_mnc in mncs {
                let check_key = (point, *target_mcc, *target_mnc);

                if !best_records_map.contains_key(&check_key) {
                    let map_key = (point, *target_mcc, *target_mnc);

                    let dummy = template.create_dummy(*target_mcc, *target_mnc);

                    best_records_map.insert(map_key, dummy);
                }
            }
        }
    }

    best_records_map
}

/// Nastaví súradnice vybraných záznamov na spoločný stred bodu.
pub(super) fn align_records_to_points<T>(
    mut best_records_map: HashMap<(Point, u16, u16), T>,
) -> HashMap<(Point, u16, u16), T>
where
    T: RecordFilter,
{
    for ((point, _mcc, _mnc), record) in best_records_map.iter_mut() {
        record.set_lat(point.lat);
        record.set_lon(point.lon);
    }

    best_records_map
}
