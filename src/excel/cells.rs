//! Vyhľadávanie popisov a zápis vedľa samostatných aj zlúčených buniek.

use crate::errors;
use std::path::PathBuf;

fn column_name_to_number(name: &str) -> u32 {
    let mut result: u32 = 0;
    for c in name.chars() {
        if c.is_ascii_uppercase() {
            result = result * 26 + (c as u32 - 'A' as u32 + 1);
        }
    }
    result
}

fn parse_coordinate(coord: &str) -> (u32, u32) {
    let alpha_part: String = coord.chars().take_while(|c| c.is_alphabetic()).collect();
    let num_part: String = coord.chars().skip_while(|c| c.is_alphabetic()).collect();

    let col = column_name_to_number(&alpha_part);
    let row = num_part.parse::<u32>().unwrap_or(0);
    (col, row)
}

fn parse_range(range: &str) -> (u32, u32, u32, u32) {
    let parts: Vec<&str> = range.split(':').collect();
    if parts.len() == 2 {
        let (s_col, s_row) = parse_coordinate(parts[0]);
        let (e_col, e_row) = parse_coordinate(parts[1]);
        (s_col, s_row, e_col, e_row)
    } else {
        let (c, r) = parse_coordinate(parts[0]);
        (c, r, c, r)
    }
}

/// Zapíše hodnotu napravo od prvého nájdeného popisu.
pub fn update_excel_cell(
    file_path: &PathBuf,
    search_text: &str,
    new_value: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    let mut book = umya_spreadsheet::reader::xlsx::read(file_path)
        .map_err(|e| format!("Chyba pri čítaní Excelu: {}", errors::excel(e)))?;

    let sheet = book
        .get_sheet_mut(&0)
        .ok_or("Súbor neobsahuje žiadne hárky")?;

    let mut found_col: u32 = 0;
    let mut found_row: u32 = 0;
    let mut found = false;

    for cell in sheet.get_cell_collection() {
        let val = cell.get_value();
        if val.trim().contains(search_text.trim()) {
            found_col = *cell.get_coordinate().get_col_num();
            found_row = *cell.get_coordinate().get_row_num();
            found = true;
            break;
        }
    }

    if found {
        let mut target_col = found_col + 1;

        let merge_cells = sheet.get_merge_cells();

        for range_obj in merge_cells {
            let range_str = range_obj.get_range();

            let (min_col, min_row, max_col, max_row) = parse_range(range_str.as_str());

            if found_col >= min_col
                && found_col <= max_col
                && found_row >= min_row
                && found_row <= max_row
            {
                target_col = max_col + 1;
                break;
            }
        }
        sheet
            .get_cell_mut((target_col, found_row))
            .set_value(new_value);

        let _ = umya_spreadsheet::writer::xlsx::write(&book, file_path)
            .map_err(|e| format!("Chyba pri ukladaní Excelu: {}", errors::excel(e)))?;
    } else {
        println!("Text '{}' sa v súbore nenašiel.", search_text);
    }

    Ok(())
}

/// Pri opakovanom popise vyberie najbližší výskyt od začiatku danej tabuľky.
pub fn update_excel_cell_smart(
    file_path: &PathBuf,
    search_text: &str,
    new_value: &str,
    start_from_row: u32,
) -> Result<Option<u32>, Box<dyn std::error::Error>> {
    let mut book = umya_spreadsheet::reader::xlsx::read(file_path)
        .map_err(|e| format!("Chyba pri čítaní Excelu: {}", errors::excel(e)))?;

    let sheet = book
        .get_sheet_mut(&0)
        .ok_or("Súbor neobsahuje žiadne hárky")?;

    let clean_search = search_text
        .replace(|c: char| c.is_whitespace(), "")
        .to_lowercase();

    let mut candidates: Vec<(u32, u32)> = Vec::new();

    for cell in sheet.get_cell_collection() {
        let current_row = *cell.get_coordinate().get_row_num();

        if current_row < start_from_row {
            continue;
        }

        let val = cell.get_value();
        if val.is_empty() {
            continue;
        }

        let clean_val = val.replace(|c: char| c.is_whitespace(), "").to_lowercase();

        if clean_val.contains(&clean_search) {
            candidates.push((current_row, *cell.get_coordinate().get_col_num()));
        }
    }

    candidates.sort_by_key(|k| k.0);

    if let Some((found_row, found_col)) = candidates.first() {
        let found_row = *found_row;
        let found_col = *found_col;

        let mut target_col = found_col + 1;

        let merge_cells = sheet.get_merge_cells();
        for range_obj in merge_cells {
            let range_str = range_obj.get_range();
            let (min_col, min_row, max_col, max_row) = parse_range(range_str.as_str());

            if found_col >= min_col
                && found_col <= max_col
                && found_row >= min_row
                && found_row <= max_row
            {
                target_col = max_col + 1;
                break;
            }
        }

        sheet
            .get_cell_mut((target_col, found_row))
            .set_value(new_value);

        let _ = umya_spreadsheet::writer::xlsx::write(&book, file_path)
            .map_err(|e| format!("Chyba pri ukladaní Excelu: {}", errors::excel(e)))?;

        return Ok(Some(found_row));
    } else {
        println!(
            "Text '{}' sa nenašiel od riadku {}.",
            search_text, start_from_row
        );
        return Ok(None);
    }
}
