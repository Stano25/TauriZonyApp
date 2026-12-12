//! Prepojenie výpočtov pokrytia s tabuľkami v šablónach XLSX.

mod db;
mod standard;

use super::{
    csv_io::read_record_and_grid, FiveGRecord, GridSquare, GsmRecord, LteRecord, RecordFilter,
};
use crate::errors;
use crate::excel::{
    fill_row, fill_row_db, get_positions_of_table, get_rows_of_table, update_excel_cell,
    update_excel_cell_smart,
};
use db::{
    calculate_protocol_db_5g_data, calculate_protocol_db_gsm_data, calculate_protocol_db_lte_data,
};
use standard::{calculate_protocol_5g_data, calculate_protocol_data};
use std::{fs, path::PathBuf};

/// Textové značky použité pri vyhľadávaní buniek v šablóne.
const CITY_CELL: &str = "Meraná obec:";
const DATE_CELL: &str = "Dátum merania:";
const ANTENNA_CELL: &str = "Korekcia výšky antény (dB):";
const ENVIRONMENT_CELL: &str = "Korekcia vnútorného prostredia (dB):";
const GSM_TABLE_START_CELL: &str = "GSM";
const LTE_TABLE_START_CELL: &str = "LTE";
const NR_5G_TABLE_START_CELL: &str = "5G NR";
const ZONES_PEOPLE_CELL: &str = "Celkový počet zón 100x100m/obyvateľov:";

/// Vyplní protokol LTE alebo 5G podľa dostupných súborov zón.
pub fn create_protocol(
    protocol_path: PathBuf,
    gsm_path: PathBuf,
    lte_path: PathBuf,
    fiveg_path: Option<PathBuf>,
    output_path: PathBuf,
    measured_city: String,
    total_power: f32,
    sinr: f32,
    rsrp: f32,
    antenna_height: f32,
    internal_environment: f32,
    nsa_mode: bool,
) -> Result<(), String> {
    fs::copy(protocol_path, &output_path)
        .map_err(|e| format!("Chyba pri kopírovaní protokolu: {}", errors::io(e)))?;

    let gsm_records = read_record_and_grid::<GsmRecord>(gsm_path)
        .map_err(|e| format!("Chyba pri čítaní GSM dát: {}", e))?;

    let lte_records = read_record_and_grid::<LteRecord>(lte_path)
        .map_err(|e| format!("Chyba pri čítaní LTE dát: {}", e))?;

    let (fiveg_records, have_5g) = if let Some(path) = fiveg_path {
        (
            read_record_and_grid::<FiveGRecord>(path)
                .map_err(|e| format!("Chyba pri čítaní 5G dát: {}", e))?,
            true,
        )
    } else {
        (Vec::new(), false)
    };

    update_excel_cell(&output_path, CITY_CELL, measured_city.trim())
        .map_err(|e| format!("Chyba pri aktualizácii Excelu: {}", e))?;
    let date = get_date_from_records(&gsm_records)
        .or_else(|| get_date_from_records(&lte_records))
        .or_else(|| Some(String::from("Neznámy dátum")))
        .unwrap();

    update_excel_cell(&output_path, DATE_CELL, date.as_str())
        .map_err(|e| format!("Chyba pri aktualizácii Excelu: {}", e))?;
    update_excel_cell(
        &output_path,
        ANTENNA_CELL,
        format!("{} dB", antenna_height).as_str(),
    )
    .map_err(|e| format!("Chyba pri aktualizácii Excelu: {}", e))?;
    update_excel_cell(
        &output_path,
        ENVIRONMENT_CELL,
        format!("{} dB", internal_environment).as_str(),
    )
    .map_err(|e| format!("Chyba pri aktualizácii Excelu: {}", e))?;

    let gsm_table_pos = get_positions_of_table(&output_path, GSM_TABLE_START_CELL)
        .map_err(|e| format!("Chyba pri získavaní pozície tabuľky GSM: {}", e))?;
    let gsm_table_rows = get_rows_of_table(&output_path, gsm_table_pos)
        .map_err(|e| format!("Chyba pri získavaní riadkov tabuľky GSM: {}", e))?;
    let (gsm_calculated_data, stats) = calculate_protocol_data::<GsmRecord>(
        &gsm_records,
        &gsm_table_rows,
        antenna_height,
        internal_environment,
        total_power,
        rsrp,
        sinr,
        false,
    );
    fill_row(&output_path, gsm_calculated_data)
        .map_err(|e| format!("Chyba pri vyplnení tabuľky: {}", e))?;
    let start_hight = if let Some(pos) = update_excel_cell_smart(
        &output_path,
        ZONES_PEOPLE_CELL,
        stats.as_str(),
        gsm_table_pos.1,
    )
    .map_err(|e| format!("Chyba pri aktualizácii Excelu: {}", e))?
    {
        pos + 1
    } else {
        1
    };

    let lte_table_pos = get_positions_of_table(&output_path, LTE_TABLE_START_CELL)
        .map_err(|e| format!("Chyba pri získavaní pozície tabuľky LTE: {}", e))?;
    let lte_table_rows = get_rows_of_table(&output_path, lte_table_pos)
        .map_err(|e| format!("Chyba pri získavaní riadkov tabuľky LTE: {}", e))?;
    let (lte_calculated_data, stats) = calculate_protocol_data::<LteRecord>(
        &lte_records,
        &lte_table_rows,
        antenna_height,
        internal_environment,
        total_power,
        rsrp,
        sinr,
        false,
    );
    fill_row(&output_path, lte_calculated_data)
        .map_err(|e| format!("Chyba pri vyplnení tabuľky: {}", e))?;
    let start_hight = if let Some(pos) = update_excel_cell_smart(
        &output_path,
        ZONES_PEOPLE_CELL,
        stats.as_str(),
        lte_table_pos.1,
    )
    .map_err(|e| format!("Chyba pri aktualizácii Excelu: {}", e))?
    {
        pos + 1
    } else {
        1
    };

    let nr_5g_table_pos = get_positions_of_table(&output_path, NR_5G_TABLE_START_CELL)
        .map_err(|e| format!("Chyba pri získavaní pozície tabuľky NR 5G: {}", e))?;
    let nr_5g_table_rows = get_rows_of_table(&output_path, nr_5g_table_pos)
        .map_err(|e| format!("Chyba pri získavaní riadkov tabuľky NR 5G: {}", e))?;
    let (nr_5g_calculated_data, stats) = if !have_5g {
        calculate_protocol_data::<LteRecord>(
            &lte_records,
            &nr_5g_table_rows,
            antenna_height,
            internal_environment,
            total_power,
            rsrp,
            sinr,
            true,
        )
    } else {
        calculate_protocol_5g_data(
            &fiveg_records,
            &lte_records,
            &nr_5g_table_rows,
            antenna_height,
            internal_environment,
            rsrp,
            sinr,
            nsa_mode,
        )
    };
    fill_row(&output_path, nr_5g_calculated_data)
        .map_err(|e| format!("Chyba pri vyplnení tabuľky: {}", e))?;
    let start_hight = if let Some(pos) = update_excel_cell_smart(
        &output_path,
        ZONES_PEOPLE_CELL,
        stats.as_str(),
        nr_5g_table_pos.1,
    )
    .map_err(|e| format!("Chyba pri aktualizácii Excelu: {}", e))?
    {
        pos + 1
    } else {
        1
    };
    Ok(())
}

/// Vyplní tabuľky LTE, 5G NR a GSM v šablóne DB.
pub fn create_protocol_db(
    protocol_path: PathBuf,
    gsm_path: PathBuf,
    lte_path: PathBuf,
    fiveg_path: PathBuf,
    output_path: PathBuf,
    measured_city: String,
    total_power: f32,
    sinr: f32,
    rsrp: f32,
    antenna_height: f32,
    internal_environment: f32,
    nsa_mode: bool,
) -> Result<(), String> {
    fs::copy(protocol_path, &output_path)
        .map_err(|e| format!("Chyba pri kopírovaní protokolu: {}", errors::io(e)))?;

    let gsm_records = read_record_and_grid::<GsmRecord>(gsm_path)
        .map_err(|e| format!("Chyba pri čítaní GSM dát: {}", e))?;

    let lte_records = read_record_and_grid::<LteRecord>(lte_path)
        .map_err(|e| format!("Chyba pri čítaní LTE dát: {}", e))?;

    let fiveg_records = read_record_and_grid::<FiveGRecord>(fiveg_path)
        .map_err(|e| format!("Chyba pri čítaní 5G dát: {}", e))?;

    update_excel_cell(&output_path, CITY_CELL, measured_city.trim())
        .map_err(|e| format!("Chyba pri aktualizácii Excelu: {}", e))?;

    let date = get_date_from_records(&gsm_records)
        .or_else(|| get_date_from_records(&lte_records))
        .or_else(|| get_date_from_records(&fiveg_records))
        .or_else(|| Some(String::from("Neznámy dátum")))
        .unwrap();
    update_excel_cell(&output_path, DATE_CELL, date.as_str())
        .map_err(|e| format!("Chyba pri aktualizácii Excelu: {}", e))?;

    update_excel_cell(
        &output_path,
        ANTENNA_CELL,
        format!("{} dB", antenna_height).as_str(),
    )
    .map_err(|e| format!("Chyba pri aktualizácii Excelu: {}", e))?;
    update_excel_cell(
        &output_path,
        ENVIRONMENT_CELL,
        format!("{} dB", internal_environment).as_str(),
    )
    .map_err(|e| format!("Chyba pri aktualizácii Excelu: {}", e))?;

    let lte_table_pos = get_positions_of_table(&output_path, LTE_TABLE_START_CELL)
        .map_err(|e| format!("Chyba pri získavaní pozície tabuľky LTE: {}", e))?;
    let lte_table_rows = get_rows_of_table(&output_path, lte_table_pos)
        .map_err(|e| format!("Chyba pri získavaní riadkov tabuľky LTE: {}", e))?;
    let (lte_data, stats) = calculate_protocol_db_lte_data(
        &lte_records,
        &lte_table_rows,
        antenna_height,
        internal_environment,
        rsrp,
        sinr,
    );
    fill_row_db(&output_path, lte_data)
        .map_err(|e| format!("Chyba pri vyplnení tabuľky: {}", e))?;
    let _ = update_excel_cell_smart(
        &output_path,
        ZONES_PEOPLE_CELL,
        stats.as_str(),
        lte_table_pos.1,
    )
    .map_err(|e| format!("Chyba pri aktualizácii Excelu: {}", e))?;

    let nr_5g_table_pos = get_positions_of_table(&output_path, NR_5G_TABLE_START_CELL)
        .map_err(|e| format!("Chyba pri získavaní pozície tabuľky NR 5G: {}", e))?;
    let nr_5g_table_rows = get_rows_of_table(&output_path, nr_5g_table_pos)
        .map_err(|e| format!("Chyba pri získavaní riadkov tabuľky NR 5G: {}", e))?;
    let (nr_5g_data, stats) = calculate_protocol_db_5g_data(
        &fiveg_records,
        &lte_records,
        &nr_5g_table_rows,
        antenna_height,
        internal_environment,
        rsrp,
        sinr,
        nsa_mode,
    );
    fill_row_db(&output_path, nr_5g_data)
        .map_err(|e| format!("Chyba pri vyplnení tabuľky: {}", e))?;
    let _ = update_excel_cell_smart(
        &output_path,
        ZONES_PEOPLE_CELL,
        stats.as_str(),
        nr_5g_table_pos.1,
    )
    .map_err(|e| format!("Chyba pri aktualizácii Excelu: {}", e))?;

    let gsm_table_pos = get_positions_of_table(&output_path, GSM_TABLE_START_CELL)
        .map_err(|e| format!("Chyba pri získavaní pozície tabuľky GSM: {}", e))?;
    let gsm_table_rows = get_rows_of_table(&output_path, gsm_table_pos)
        .map_err(|e| format!("Chyba pri získavaní riadkov tabuľky GSM: {}", e))?;
    let (gsm_data, stats) = calculate_protocol_db_gsm_data(
        &gsm_records,
        &gsm_table_rows,
        antenna_height,
        internal_environment,
        total_power,
    );
    fill_row_db(&output_path, gsm_data)
        .map_err(|e| format!("Chyba pri vyplnení tabuľky: {}", e))?;
    let _ = update_excel_cell_smart(
        &output_path,
        ZONES_PEOPLE_CELL,
        stats.as_str(),
        gsm_table_pos.1,
    )
    .map_err(|e| format!("Chyba pri aktualizácii Excelu: {}", e))?;

    Ok(())
}

/// Použije prvý neprázdny dátum merania.
fn get_date_from_records<T>(records: &Vec<(T, GridSquare)>) -> Option<String>
where
    T: RecordFilter,
{
    for (record, _) in records {
        if !record.get_date().is_empty() {
            return Some(record.get_date());
        }
    }
    None
}
