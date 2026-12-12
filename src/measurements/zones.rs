//! Zoskupenie meraní v mriežke 100 × 100 m a výber operátorov.

use super::{
    csv_io::{get_headers, read_data_from_csv},
    filters::get_txt_from_file,
    RecordFilter, RecordValidator,
};
use crate::errors;
use crate::utm::{to_utm_wgs84, wsg84_utm_to_lat_lon};
use serde::{de::DeserializeOwned, Deserialize, Serialize};
use std::{
    collections::{HashMap, HashSet},
    error::Error,
    io::Write,
    path::PathBuf,
};

/// Riadok definície zóny vrátane súradníc stredu a počtu obyvateľov.
#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct GridSquare {
    #[serde(rename = "ID")]
    pub id: u32,
    #[serde(rename = "POKRYTI")]
    pub pokryti: i32,
    #[serde(rename = "POCET_OBYV")]
    pub pocet_obyv: i32,
    #[serde(rename = "KOD_OBEC")]
    pub kod_obec: Option<i32>,
    #[serde(rename = "KOD_OKRES")]
    pub kod_okres: String,
    #[serde(rename = "SILNICE")]
    pub silnice: i32,
    #[serde(rename = "ZELEZNICE")]
    pub zeleznice: i32,
    #[serde(rename = "X_UTM")]
    pub x_utm: i32,
    #[serde(rename = "Y_UTM")]
    pub y_utm: i32,
}

/// Prepojí merania s mriežkou a zapíše vybrané záznamy spolu s údajmi zóny.
pub fn process_dataset<T>(
    grid_path: PathBuf,
    input: PathBuf,
    output: PathBuf,
    generate_missing_operators: bool,
    only_best_operator: bool,
    min_best_operator_sinr: Option<f32>,
    use_filter: bool,
    filter_path: PathBuf,
    create_duplicates: bool,
) -> Result<(), String>
where
    T: DeserializeOwned + Serialize + RecordFilter + RecordValidator + Clone,
{
    let (grid_map, grid_map_info) =
        get_grid_map(grid_path).map_err(|e| format!("Chyba pri načítaní mriežky: {}", e))?;

    let records =
        read_data_from_csv::<T>(input).map_err(|e| format!("Chyba pri čítaní CSV dát: {}", e))?;

    let filter_files = if use_filter {
        Some(
            get_txt_from_file(filter_path)
                .map_err(|e| format!("Chyba načítania filtrov: {}", e))?,
        )
    } else {
        None
    };

    let filtered_records = T::apply_custom_filter(records, filter_files, create_duplicates)
        .map_err(|e| format!("Chyba pri aplikácii filtra: {}", e))?;

    let records_hash = map_records_to_grid(grid_map, filtered_records)
        .map_err(|e| format!("Chyba pri priraďovaní k mriežke: {}", e))?;

    let mut best_records_map = get_best_records::<T>(records_hash);
    if only_best_operator {
        best_records_map = filter_only_best_operator(best_records_map, min_best_operator_sinr);
    } else if generate_missing_operators {
        best_records_map = generate_missing_records(best_records_map);
    }

    save_records_to_csv(output, &best_records_map, grid_map_info)
        .map_err(|e| format!("Chyba pri ukladaní CSV súboru: {}", e))?;

    Ok(())
}

/// Vytvorí index podľa súradníc UTM a druhý podľa identifikátora zóny.
pub fn get_grid_map(
    grid_path: PathBuf,
) -> Result<(HashMap<(i32, i32), u32>, HashMap<u32, GridSquare>), Box<dyn Error>> {
    let mut grid_map: HashMap<(i32, i32), u32> = HashMap::new();
    let mut grid_map_info: HashMap<u32, GridSquare> = HashMap::new();

    let mut rdr = csv::ReaderBuilder::new()
        .has_headers(true)
        .delimiter(b',')
        .from_path(grid_path)
        .map_err(errors::csv)?;

    for result in rdr.deserialize() {
        let record: GridSquare = result.map_err(errors::csv)?;
        grid_map.insert((record.x_utm, record.y_utm), record.id);
        grid_map_info.insert(record.id, record);
    }
    Ok((grid_map, grid_map_info))
}

/// Zaokrúhli súradnice v pásme 34U na stred štvorca a zoskupí merania podľa siete, frekvencie a PCI.
fn map_records_to_grid<T>(
    grid_map: HashMap<(i32, i32), u32>,
    records: Vec<T>,
) -> Result<HashMap<(u32, u16, u16, u64, u16), Vec<T>>, Box<dyn Error>>
where
    T: RecordFilter + Clone,
{
    let mut records_hash: HashMap<(u32, u16, u16, u64, u16), Vec<T>> = HashMap::new();

    for mut record in records {
        let longitude = record.get_lon().unwrap();
        let latitude = record.get_lat().unwrap();

        // Všetky merania musia používať rovnaké pásmo ako referenčná mriežka.
        let zone: u8 = 34;
        let zone_letter: char = 'U';

        let mut found_id: Option<u32> = None;

        let (northing, easting, _) = to_utm_wgs84(latitude, longitude, zone);

        let x_snap = (easting / 100.0).round() as i32 * 100;
        let y_snap = (northing / 100.0).round() as i32 * 100;

        if let Some(&square_id) = grid_map.get(&(x_snap, y_snap)) {
            found_id = Some(square_id);
        }

        match found_id {
            Some(sq) => {
                let (lat, lon) =
                    wsg84_utm_to_lat_lon(x_snap as f64, y_snap as f64, zone, zone_letter).unwrap();

                record.set_lat(lat);
                record.set_lon(lon);

                let mcc = record.get_mcc().unwrap();
                let mnc = record.get_mnc().unwrap();
                let freq = record.get_freq().unwrap();
                let pci = record.get_pci().unwrap();

                records_hash
                    .entry((sq, mcc, mnc, freq, pci))
                    .or_insert_with(Vec::new)
                    .push(record);
            }
            None => (),
        }
    }

    Ok(records_hash)
}

/// Pre každého operátora v zóne vyberie najsilnejší súhrnný záznam.
fn get_best_records<T>(
    records_hash: HashMap<(u32, u16, u16, u64, u16), Vec<T>>,
) -> HashMap<(u32, u16, u16), T>
where
    T: RecordFilter + Clone,
{
    let mut best_records_map: HashMap<(u32, u16, u16), T> = HashMap::new();

    for ((grid_id, mcc, mnc, _freq, _pci), records_vec) in records_hash {
        if records_vec.is_empty() {
            continue;
        }

        let summary_record = T::create_summary(&records_vec);

        let key = (grid_id, mcc, mnc);

        best_records_map
            .entry(key)
            .and_modify(|current_best| {
                if summary_record.get_signal_strength() > current_best.get_signal_strength() {
                    *current_best = summary_record.clone();
                }
            })
            .or_insert(summary_record);
    }

    best_records_map
}

/// Vyberie najsilnejšieho operátora spĺňajúceho prah SINR.
/// Ak prah nesplní nikto, zostáva operátor s najsilnejším signálom.
fn filter_only_best_operator<T>(
    best_records_map: HashMap<(u32, u16, u16), T>,
    min_sinr_threshold: Option<f32>,
) -> HashMap<(u32, u16, u16), T>
where
    T: RecordFilter + Clone,
{
    let mut result: HashMap<(u32, u16, u16), T> = HashMap::new();

    let mut groups: HashMap<u32, Vec<((u16, u16), T)>> = HashMap::new();
    for ((grid_id, mcc, mnc), record) in best_records_map {
        groups
            .entry(grid_id)
            .or_default()
            .push(((mcc, mnc), record));
    }

    for (grid_id, mut operators) in groups {
        if operators.is_empty() {
            continue;
        }

        let mut best_idx = 0;
        let mut best_strength = f64::NEG_INFINITY;
        for (i, (_, record)) in operators.iter().enumerate() {
            let strength = record.get_signal_strength();
            if strength > best_strength {
                best_strength = strength;
                best_idx = i;
            }
        }

        let mut chosen_idx = best_idx;

        if let Some(threshold) = min_sinr_threshold {
            let best_sinr_ok = operators[best_idx]
                .1
                .get_sinr()
                .map_or(false, |sinr| sinr >= threshold as f64);

            if !best_sinr_ok {
                let mut fallback_idx: Option<usize> = None;
                let mut fallback_strength = f64::NEG_INFINITY;
                for (i, (_, record)) in operators.iter().enumerate() {
                    let sinr_ok = record
                        .get_sinr()
                        .map_or(false, |sinr| sinr >= threshold as f64);
                    if sinr_ok {
                        let strength = record.get_signal_strength();
                        if strength > fallback_strength {
                            fallback_strength = strength;
                            fallback_idx = Some(i);
                        }
                    }
                }
                if let Some(idx) = fallback_idx {
                    chosen_idx = idx;
                }
            }
        }

        let ((mcc, mnc), record) = operators.swap_remove(chosen_idx);
        result.insert((grid_id, mcc, mnc), record);
    }

    result
}

/// Doplní chýbajúce dvojice MCC a MNC podľa vzorového záznamu zóny.
fn generate_missing_records<T>(
    best_records_map: HashMap<(u32, u16, u16), T>,
) -> HashMap<(u32, u16, u16), T>
where
    T: RecordFilter + Clone,
{
    let mut templates: HashMap<u32, T> = HashMap::new();

    let mut best_records_map = best_records_map;

    let mut target_mccs_mncs: HashMap<u16, HashSet<u16>> =
        HashMap::from([(231, HashSet::from([1, 2, 3, 6]))]);

    for ((grid_id, mcc, mnc), record) in &best_records_map {
        if !templates.contains_key(grid_id) {
            templates.insert(*grid_id, record.clone());
        }

        target_mccs_mncs.entry(*mcc).or_default().insert(*mnc);
    }

    for (grid_id, template) in templates {
        for (target_mcc, mncs) in &target_mccs_mncs {
            for target_mnc in mncs {
                let check_key = (grid_id, *target_mcc, *target_mnc);

                if !best_records_map.contains_key(&check_key) {
                    let map_key = (grid_id, *target_mcc, *target_mnc);

                    let dummy = template.create_dummy(*target_mcc, *target_mnc);

                    best_records_map.insert(map_key, dummy);
                }
            }
        }
    }

    best_records_map
}

/// Spojí stĺpce merania a štvorca do jedného riadka CSV.
fn save_records_to_csv<T>(
    file_path: PathBuf,
    records: &HashMap<(u32, u16, u16), T>,
    grid_map_info: HashMap<u32, GridSquare>,
) -> Result<(), Box<dyn Error>>
where
    T: Serialize,
{
    let mut file = std::fs::File::create(file_path).map_err(errors::io)?;
    writeln!(file, "").map_err(errors::io)?;

    let mut wtr = csv::WriterBuilder::new()
        .has_headers(false)
        .delimiter(b';')
        .from_writer(file);

    let first_valid_entry = records.iter().find_map(|((grid_id, _, _), record)| {
        grid_map_info.get(grid_id).map(|grid| (record, grid))
    });

    if let Some((sample_record, sample_grid)) = first_valid_entry {
        let headers_rec = get_headers(sample_record)?;
        let headers_grid = get_headers(sample_grid)?;

        let mut all_headers = headers_rec;
        all_headers.extend(headers_grid);

        wtr.write_record(&all_headers).map_err(errors::csv)?;
    }

    for ((grid_id, _mnc, _lac), record) in records {
        if let Some(grid) = grid_map_info.get(grid_id) {
            wtr.serialize((record, grid)).map_err(errors::csv)?;
        }
    }

    wtr.flush().map_err(errors::io)?;
    Ok(())
}
