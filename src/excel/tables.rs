//! Súradnice tabuliek z calamine sú od nuly, bunky v umya-spreadsheet od jednotky.

use crate::errors;
use calamine::{open_workbook, Data, Reader, Xlsx};
use std::{collections::HashMap, path::PathBuf};

/// Nájde stĺpec a riadok nadpisu tabuľky na prvom hárku.
pub fn get_positions_of_table(
    file_path: &PathBuf,
    table_name: &str,
) -> Result<(u32, u32), Box<dyn std::error::Error>> {
    let mut workbook: Xlsx<_> = open_workbook(file_path).map_err(errors::workbook)?;

    if let Some(Ok(range)) = workbook.worksheet_range_at(0) {
        for (row_idx, row) in range.rows().enumerate() {
            for (col_idx, cell) in row.iter().enumerate() {
                let obsah = match cell {
                    Data::Empty => String::new(),
                    val => val.to_string(),
                };

                if obsah.contains(table_name) {
                    return Ok((col_idx as u32, row_idx as u32));
                }
            }
        }
    }

    Err(format!("Tabuľka obsahujúca {} sa nenašla.", table_name).into())
}

/// Priradí súvislému bloku riadkov operátorov ich MCC a MNC.
pub fn get_rows_of_table(
    file_path: &PathBuf,
    table_pos: (u32, u32),
) -> Result<HashMap<(u32, u32), (u16, u16)>, Box<dyn std::error::Error>> {
    let mut map = HashMap::new();

    let mut inside_table = false;

    let mut workbook: Xlsx<_> = open_workbook(file_path).map_err(errors::workbook)?;

    if let Some(Ok(range)) = workbook.worksheet_range_at(0) {
        let target_col = table_pos.0 as u32;
        let start_row = table_pos.1 as u32;

        for row_idx in start_row..range.height() as u32 {
            let cell = range.get_value((row_idx, target_col));

            let raw_text = cell.map(|c| c.to_string()).unwrap_or_default();

            let obsah: Vec<&str> = raw_text.trim().split(' ').collect();

            if obsah.get(0).unwrap_or(&"None").parse::<u16>().is_ok()
                && obsah.get(1).unwrap_or(&"None").parse::<u16>().is_ok()
            {
                inside_table = true;
                map.insert(
                    (target_col, row_idx),
                    (
                        obsah
                            .get(0)
                            .unwrap()
                            .parse::<u16>()
                            .map_err(|_| "Neplatný kód operátora v tabuľke.")?,
                        obsah
                            .get(1)
                            .unwrap()
                            .parse::<u16>()
                            .map_err(|_| "Neplatný kód operátora v tabuľke.")?,
                    ),
                );
            } else {
                if inside_table {
                    break;
                }
            }
        }
    }

    Ok(map)
}

/// Do štandardnej tabuľky zapisuje dvojice hodnôt.
pub fn fill_row(
    file_path: &PathBuf,
    rows_info: HashMap<(u32, u32), Vec<(f32, i32)>>,
) -> Result<(), Box<dyn std::error::Error>> {
    let mut book = umya_spreadsheet::reader::xlsx::read(file_path)
        .map_err(|e| format!("Chyba pri čítaní Excelu: {}", errors::excel(e)))?;

    let sheet = book
        .get_sheet_mut(&0)
        .ok_or("Súbor neobsahuje žiadne hárky")?;

    for ((start_col, row), data_vec) in rows_info {
        let mut current_col = start_col + 1;
        let target_row = row + 1;

        for value in data_vec.iter() {
            current_col += 1;

            sheet
                .get_cell_mut((current_col, target_row))
                .set_value_number(value.0);

            current_col += 1;
            sheet
                .get_cell_mut((current_col, target_row))
                .set_value_number(value.1);
        }
    }

    let _ = umya_spreadsheet::writer::xlsx::write(&book, file_path)
        .map_err(|e| format!("Chyba pri ukladaní Excelu: {}", errors::excel(e)))?;

    Ok(())
}

/// Do tabuľky DB zapisuje samostatné číselné hodnoty.
pub fn fill_row_db(
    file_path: &PathBuf,
    rows_info: HashMap<(u32, u32), Vec<f64>>,
) -> Result<(), Box<dyn std::error::Error>> {
    let mut book = umya_spreadsheet::reader::xlsx::read(file_path)
        .map_err(|e| format!("Chyba pri čítaní Excelu: {}", errors::excel(e)))?;

    let sheet = book
        .get_sheet_mut(&0)
        .ok_or("Súbor neobsahuje žiadne hárky")?;

    for ((start_col, row), data_vec) in rows_info {
        let mut current_col = start_col + 1;
        let target_row = row + 1;

        for value in data_vec.iter() {
            current_col += 1;
            sheet
                .get_cell_mut((current_col, target_row))
                .set_value_number(*value);
        }
    }

    let _ = umya_spreadsheet::writer::xlsx::write(&book, file_path)
        .map_err(|e| format!("Chyba pri ukladaní Excelu: {}", errors::excel(e)))?;

    Ok(())
}
