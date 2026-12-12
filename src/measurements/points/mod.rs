//! Spracovanie samostatných meraní a párov LTE + 5G pre NSA.

mod export;
mod selection;

use super::{
    csv_io::read_data_from_csv, filters::get_txt_from_file, records::has_5g_nr_yes, FiveGRecord,
    LteRecord, PointComparation, RecordFilter, RecordValidator,
};
use crate::errors;
use crate::excel::{write_measurements_to_excel, write_measurements_to_excel_mobile};
use export::{
    get_mobile_records_vec, get_records_vec, save_mobile_points_to_csv, save_points_to_csv,
};
use geo::{Distance, Geodesic, Point as GeoPoint};
use selection::{
    align_records_to_points, assign_records_point, generate_missing_point_records,
    get_best_point_records,
};
use serde::{de::DeserializeOwned, Serialize};
use std::{
    collections::HashMap,
    fs,
    hash::{Hash, Hasher},
    path::PathBuf,
};

/// Poskytuje cesty k obom meraniam rovnakého NSA bodu.
pub trait MobilePathProvider: Clone {
    fn lte_pathbuf(&self) -> PathBuf;
    fn g5_pathbuf(&self) -> PathBuf;
}

/// Vyhodnotí každý súbor samostatne a spojí body do spoločného výstupu.
pub fn process_point_dataset<T>(
    input: Vec<PathBuf>,
    output: PathBuf,
    filter_path: PathBuf,
    protocol_path: Option<PathBuf>,
    second_output: PathBuf,
    use_filter: bool,
    max_distance: f64,
    generate_missing_operators: bool,
    threshold_sinr: f32,
    threshold_rsrp: f32,
    create_duplicates: bool,
) -> Result<(), String>
where
    T: DeserializeOwned + Serialize + RecordFilter + RecordValidator + Clone + PointComparation,
{
    let (protocol_path, create_protocol) = if let Some(path) = protocol_path {
        (path, true)
    } else {
        (PathBuf::new(), false)
    };

    let filter_files = if use_filter {
        Some(
            get_txt_from_file(filter_path)
                .map_err(|e| format!("Chyba načítania filtrov: {}", e))?,
        )
    } else {
        None
    };

    let mut all_final_records: HashMap<(Point, u16, u16), T> = HashMap::new();

    for path in input {
        let raw_records = match read_data_from_csv::<T>(path.clone()) {
            Ok(records) => records,
            Err(e) => return Err(format!("Chyba pri čítaní CSV {:?}: {}", path, e)),
        };

        if raw_records.is_empty() {
            continue;
        }

        let filtered_records =
            T::apply_custom_filter(raw_records, filter_files.clone(), create_duplicates)
                .map_err(|e| format!("Chyba pri aplikácii filtra pre {:?}: {}", path, e))?;

        let hesh_records = assign_records_point::<T>(filtered_records, max_distance)
            .map_err(|e| format!("Chyba pri priraďovaní k mriežke pre {:?}: {}", path, e))?;

        let best_records = if generate_missing_operators {
            let temp = get_best_point_records::<T>(hesh_records, threshold_sinr, threshold_rsrp);
            generate_missing_point_records::<T>(temp)
        } else {
            get_best_point_records::<T>(hesh_records, threshold_sinr, threshold_rsrp)
        };

        let aligned_records = align_records_to_points::<T>(best_records);

        all_final_records.extend(aligned_records);
    }

    save_points_to_csv::<T>(output, &all_final_records)
        .map_err(|e| format!("Chyba pri ukladaní CSV súboru: {}", e))?;

    if !create_protocol {
        return Ok(());
    }

    if second_output.as_os_str().is_empty() {
        return Err("Je zapnuté generovanie 5G/LTE protokolu, ale nezadali ste cieľovú cestu k súboru XLSX.".to_string());
    }

    fs::copy(protocol_path, &second_output)
        .map_err(|e| format!("Chyba pri kopírovaní protokolu: {}", errors::io(e)))?;

    let mut record_points_vec = get_records_vec(&all_final_records);

    write_measurements_to_excel(&second_output, &record_points_vec)
        .map_err(|e| format!("Chyba pri zápise do Excelu: {}", e))?;

    Ok(())
}

/// K výsledkom 5G doplní príznak NR z LTE merania rovnakého operátora.
pub fn process_multiple_points_dataset<P>(
    input: Vec<P>,
    output: PathBuf,
    filter_path: PathBuf,
    protocol_path: Option<PathBuf>,
    second_output: PathBuf,
    use_filter: bool,
    max_distance: f64,
    _generate_missing_operators: bool,
    threshold_sinr: f32,
    threshold_rsrp: f32,
    create_duplicates: bool,
) -> Result<(), String>
where
    P: MobilePathProvider,
{
    let (protocol_path, create_protocol) = if let Some(path) = protocol_path {
        (path, true)
    } else {
        (PathBuf::new(), false)
    };

    let filter_files = if use_filter {
        Some(
            get_txt_from_file(filter_path)
                .map_err(|e| format!("Chyba načítania filtrov: {}", e))?,
        )
    } else {
        None
    };

    let mut all_final_records: HashMap<(Point, u16, u16), FiveGRecord> = HashMap::new();
    let mut all_nr_map: HashMap<(Point, u16, u16), i32> = HashMap::new();

    for mobile_entry in input {
        let lte_path = mobile_entry.lte_pathbuf();
        let g5_path = mobile_entry.g5_pathbuf();

        let lte_raw_records = read_data_from_csv::<LteRecord>(lte_path.clone())
            .map_err(|e| format!("Chyba pri čítaní LTE CSV {:?}: {}", lte_path, e))?;

        if lte_raw_records.is_empty() {
            continue;
        }

        let lte_filtered_records = LteRecord::apply_custom_filter(
            lte_raw_records,
            filter_files.clone(),
            create_duplicates,
        )
        .map_err(|e| format!("Chyba pri aplikácii LTE filtra pre {:?}: {}", lte_path, e))?;

        let lte_hash_records =
            assign_records_point::<LteRecord>(lte_filtered_records, max_distance)
                .map_err(|e| format!("Chyba pri mapovaní LTE bodov pre {:?}: {}", lte_path, e))?;

        // Pre každého operátora stačí jediný kladný príznak NR v rámci tohto bodu.
        let mut lte_nr_map: HashMap<(u16, u16), bool> = HashMap::new();
        for (_point, inner_map) in &lte_hash_records {
            for ((mcc, mnc, _freq, _pci), records_vec) in inner_map {
                let op_key = (*mcc, *mnc);
                if *lte_nr_map.get(&op_key).unwrap_or(&false) {
                    continue;
                }
                for r in records_vec {
                    if has_5g_nr_yes(r.get_5g_nr().as_deref()) {
                        lte_nr_map.insert(op_key, true);
                        break;
                    }
                }
                lte_nr_map.entry(op_key).or_insert(false);
            }
        }

        let g5_raw_records = read_data_from_csv::<FiveGRecord>(g5_path.clone())
            .map_err(|e| format!("Chyba pri čítaní 5G CSV {:?}: {}", g5_path, e))?;

        let g5_filtered_records = FiveGRecord::apply_custom_filter(
            g5_raw_records,
            filter_files.clone(),
            create_duplicates,
        )
        .map_err(|e| format!("Chyba pri aplikácii 5G filtra pre {:?}: {}", g5_path, e))?;

        let g5_hash_records =
            assign_records_point::<FiveGRecord>(g5_filtered_records, max_distance)
                .map_err(|e| format!("Chyba pri mapovaní 5G bodov pre {:?}: {}", g5_path, e))?;

        let g5_temp_records =
            get_best_point_records::<FiveGRecord>(g5_hash_records, threshold_sinr, threshold_rsrp);
        let g5_best_records = generate_missing_point_records::<FiveGRecord>(g5_temp_records);

        let aligned_records = align_records_to_points::<FiveGRecord>(g5_best_records);

        for ((point, mcc, mnc), rec) in aligned_records {
            let has_nr = *lte_nr_map.get(&(mcc, mnc)).unwrap_or(&false);
            let nr_value = if has_nr { 1 } else { 0 };

            all_nr_map.insert((point, mcc, mnc), nr_value);
            all_final_records.insert((point, mcc, mnc), rec);
        }
    }

    save_mobile_points_to_csv(output, &all_final_records, &all_nr_map)
        .map_err(|e| format!("Chyba pri ukladaní NSA 5G CSV súboru: {}", e))?;

    if !create_protocol {
        return Ok(());
    }

    if second_output.as_os_str().is_empty() {
        return Err(
            "Je zapnuté generovanie NSA 5G protokolu, ale nezadali ste cieľovú cestu k súboru XLSX."
                .to_string(),
        );
    }

    fs::copy(protocol_path, &second_output)
        .map_err(|e| format!("Chyba pri kopírovaní protokolu: {}", errors::io(e)))?;

    let record_points_vec = get_mobile_records_vec(&all_final_records, &all_nr_map);

    write_measurements_to_excel_mobile(&second_output, &record_points_vec)
        .map_err(|e| format!("Chyba pri zápise NSA 5G meraní do Excelu: {}", e))?;

    Ok(())
}

/// Hodnoty bodu pre Excel v poradí RSRP, SINR a frekvencia v MHz.
pub struct RecordPoint {
    pub date: String,
    pub time: String,
    pub lat: f64,
    pub lon: f64,
    pub values: HashMap<(u16, u16), (f64, f64, f64)>,
}

/// NSA variant dopĺňa ku každej trojici hodnôt príznak 5G NR.
pub struct RecordPointMobile {
    pub date: String,
    pub time: String,
    pub lat: f64,
    pub lon: f64,
    pub values: HashMap<(u16, u16), (f64, f64, f64, i32)>,
}

/// Súradnice bodu slúžia aj ako kľúč pri spájaní výsledkov.
#[derive(Debug, Clone, Copy)]
struct Point {
    lat: f64,
    lon: f64,
}

impl Point {
    fn new(lat: f64, lon: f64) -> Self {
        Self { lat, lon }
    }

    fn distance_to(&self, other: &Point) -> f64 {
        Geodesic.distance(
            GeoPoint::new(self.lon, self.lat),
            GeoPoint::new(other.lon, other.lat),
        )
    }
}

/// Rovnosť aj hash používajú presné bitové hodnoty súradníc.
impl PartialEq for Point {
    fn eq(&self, other: &Self) -> bool {
        self.lat.to_bits() == other.lat.to_bits() && self.lon.to_bits() == other.lon.to_bits()
    }
}

impl Eq for Point {}

impl Hash for Point {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.lat.to_bits().hash(state);
        self.lon.to_bits().hash(state);
    }
}
