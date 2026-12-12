//! Spoločné čítanie meraní a zón. Poradie stĺpcov určuje serializácia záznamu.

use super::{GridSquare, RecordFilter, RecordValidator};
use crate::errors;
use serde::{de::DeserializeOwned, Serialize};
use std::{
    error::Error,
    fs::File,
    io::{BufRead, BufReader, Read},
    path::PathBuf,
};

/// Nájde hlavičku merania, rozpozná oddeľovač a ponechá platné záznamy.
pub(super) fn read_data_from_csv<T>(input: PathBuf) -> Result<Vec<T>, Box<dyn Error>>
where
    T: DeserializeOwned + RecordValidator,
{
    let mut file = File::open(input).map_err(errors::io)?;
    let mut buffer = Vec::new();
    file.read_to_end(&mut buffer).map_err(errors::io)?;

    if buffer.starts_with(b"\xEF\xBB\xBF") {
        buffer.drain(0..3);
    }

    let content = String::from_utf8_lossy(&buffer);

    let mut reader = BufReader::new(std::io::Cursor::new(content.as_bytes()));
    let mut header_line = String::new();
    let mut found = false;

    while reader.read_line(&mut header_line).map_err(errors::io)? > 0 {
        if header_line.contains("Date")
            && header_line.contains("Time")
            && header_line.contains("UTC")
        {
            found = true;
            break;
        }
        header_line.clear();
    }

    let delimiter = if header_line.contains(';') {
        b';'
    } else if header_line.contains('\t') {
        b'\t'
    } else {
        b','
    };

    let chain = std::io::Cursor::new(header_line.into_bytes()).chain(reader);

    let mut csv_rdr = csv::ReaderBuilder::new()
        .delimiter(delimiter)
        .trim(csv::Trim::All)
        .flexible(true)
        .from_reader(chain);

    let mut records = Vec::new();
    let mut skipped_count = 0;
    let mut error_count = 0;
    let mut first_error: Option<csv::Error> = None;

    for result in csv_rdr.deserialize() {
        match result {
            Ok(record) => {
                let rec: T = record;
                if rec.is_valid() {
                    records.push(rec);
                } else {
                    skipped_count += 1;
                }
            }
            Err(e) => {
                error_count += 1;
                if first_error.is_none() {
                    first_error = Some(e);
                }
            }
        }
    }
    Ok(records)
}

/// Načíta dvojice merania a štvorca zo súboru vygenerovaných zón.
pub(super) fn read_record_and_grid<T>(
    file_path: PathBuf,
) -> Result<Vec<(T, GridSquare)>, Box<dyn Error>>
where
    T: DeserializeOwned + RecordFilter,
{
    let mut file =
        File::open(file_path).map_err(|e| format!("Nedá sa otvoriť súbor: {}", errors::io(e)))?;
    let mut buffer = Vec::new();
    file.read_to_end(&mut buffer).map_err(errors::io)?;

    if buffer.starts_with(b"\xEF\xBB\xBF") {
        buffer.drain(0..3);
    }

    let content = String::from_utf8_lossy(&buffer);

    let mut reader = BufReader::new(std::io::Cursor::new(content.as_bytes()));
    let mut header_line = String::new();
    let mut found = false;

    while reader.read_line(&mut header_line).map_err(errors::io)? > 0 {
        if header_line.contains("Date")
            && header_line.contains("Time")
            && header_line.contains("UTC")
        {
            found = true;
            break;
        }
        header_line.clear();
    }

    if !found {
        return Err("Hlavička CSV nebola nájdená.".into());
    }

    let delimiter = if header_line.contains(';') {
        b';'
    } else if header_line.contains('\t') {
        b'\t'
    } else {
        b','
    };

    let chain = std::io::Cursor::new(header_line.into_bytes()).chain(reader);

    let mut csv_rdr = csv::ReaderBuilder::new()
        .delimiter(delimiter)
        .trim(csv::Trim::All)
        .flexible(true)
        .from_reader(chain);

    let headers = csv_rdr.headers().map_err(errors::csv)?.clone();

    let mut data_pairs = Vec::new();
    let mut skipped_count = 0;
    let mut error_count = 0;

    for result in csv_rdr.records() {
        match result {
            Ok(record) => {
                let record_res: Result<T, _> = record.deserialize(Some(&headers));

                let grid_res: Result<GridSquare, _> = record.deserialize(Some(&headers));

                match (record_res, grid_res) {
                    (Ok(record), Ok(grid)) => {
                        data_pairs.push((record, grid));
                    }
                    (Err(_), _) | (_, Err(_)) => {
                        error_count += 1;
                    }
                }
            }
            Err(_) => error_count += 1,
        }
    }

    Ok(data_pairs)
}

/// Získa názvy stĺpcov v poradí, v akom ich zapisuje CSV serializátor.
pub(super) fn get_headers<T>(item: &T) -> Result<Vec<String>, Box<dyn Error>>
where
    T: Serialize,
{
    let mut wtr = csv::WriterBuilder::new().from_writer(vec![]);

    wtr.serialize(item).map_err(errors::csv)?;

    let data = String::from_utf8(wtr.into_inner().map_err(|e| errors::io(e.into_error()))?)
        .map_err(|_| "Hlavička CSV nemá platné kódovanie UTF-8.")?;

    let mut rdr = csv::ReaderBuilder::new()
        .has_headers(false)
        .from_reader(data.as_bytes());

    if let Some(result) = rdr.records().next() {
        let record = result.map_err(errors::csv)?;
        return Ok(record.iter().map(|s| s.to_string()).collect());
    }

    Ok(vec![])
}
