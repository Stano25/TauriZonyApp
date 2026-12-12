//! Pravidlá operátorov načítané z textových súborov.

use super::RecordFilter;
use crate::errors;
use regex::Regex;
use std::{error::Error, fs, path::PathBuf};

struct FilterRule {
    target_mcc: u16,
    target_mncs: Vec<u16>,
    freq_ranges: Vec<(u64, u64)>,
}

/// Vyhľadá súbory .txt priamo v zvolenom priečinku.
pub(super) fn get_txt_from_file(filter_path: PathBuf) -> Result<Vec<PathBuf>, Box<dyn Error>> {
    let mut filter_files: Vec<PathBuf> = Vec::new();

    let entries = fs::read_dir(filter_path).map_err(errors::io)?;

    for entry in entries {
        let entry = entry.map_err(errors::io)?;
        let path = entry.path();

        if path.is_file() {
            if let Some(extension) = path.extension() {
                if extension == "txt" {
                    filter_files.push(path);
                }
            }
        }
    }

    Ok(filter_files)
}

/// Z hlavičky pravidla prečíta MCC a MNC, z ďalších častí rozsahy frekvencií.
fn parse_filter_rules(filter_files: &[PathBuf]) -> Result<Vec<FilterRule>, Box<dyn Error>> {
    let re_mcc =
        Regex::new(r#""MCC"\s*=\s*(\d+)"#).map_err(|_| "Neplatný výraz na čítanie filtra.")?;
    let re_mnc =
        Regex::new(r#""MNC"\s*=\s*(\d+)"#).map_err(|_| "Neplatný výraz na čítanie filtra.")?;
    let re_freq_range = Regex::new(r#""Frequency"\s*=\s*(\d+)-(\d+)"#)
        .map_err(|_| "Neplatný výraz na čítanie filtra.")?;
    let mut rules = Vec::new();

    for filter_file in filter_files {
        let content = std::fs::read_to_string(filter_file).map_err(|e| {
            format!(
                "Chyba pri čítaní filtra {}: {}",
                filter_file.display(),
                errors::io(e)
            )
        })?;
        let parts: Vec<&str> = content.split("OR").collect();
        if parts.is_empty() {
            continue;
        }

        let header = parts[0];
        let target_mcc = match re_mcc.captures(header) {
            Some(c) => c[1]
                .parse::<u16>()
                .map_err(|_| format!("Neplatné číslo vo filtri {}.", filter_file.display()))?,
            None => continue,
        };

        let target_mncs: Vec<u16> = re_mnc
            .captures_iter(header)
            .map(|c| c[1].parse::<u16>())
            .collect::<Result<Vec<_>, _>>()
            .map_err(|_| format!("Neplatné číslo vo filtri {}.", filter_file.display()))?;

        if target_mncs.is_empty() {
            continue;
        }

        let mut ranges = Vec::new();
        for part in parts.iter().skip(1) {
            if let Some(caps) = re_freq_range.captures(part) {
                let start = caps[1]
                    .parse::<u64>()
                    .map_err(|_| format!("Neplatné číslo vo filtri {}.", filter_file.display()))?;
                let end = caps[2]
                    .parse::<u64>()
                    .map_err(|_| format!("Neplatné číslo vo filtri {}.", filter_file.display()))?;
                ranges.push((start, end));
            }
        }

        if !ranges.is_empty() {
            rules.push(FilterRule {
                target_mcc,
                target_mncs,
                freq_ranges: ranges,
            });
        }
    }

    Ok(rules)
}

/// Priradí merania operátorom podľa frekvencie a voľby duplikovania.
pub(super) fn apply_filter_common<T: RecordFilter + Clone>(
    records: Vec<T>,
    filter_files: Option<Vec<PathBuf>>,
    create_duplicates: bool,
) -> Result<Vec<T>, Box<dyn Error>> {
    let filter_vec = match filter_files {
        Some(v) => v,
        None => return Ok(records),
    };

    let rules = parse_filter_rules(&filter_vec)?;
    if rules.is_empty() {
        return Ok(records);
    }

    let mut output = Vec::with_capacity(records.len());
    for record in records {
        let freq_opt = record.get_freq();
        let matched_rules: Vec<&FilterRule> = if let Some(freq) = freq_opt {
            rules
                .iter()
                .filter(|r| r.freq_ranges.iter().any(|&(s, e)| freq >= s && freq <= e))
                .collect()
        } else {
            Vec::new()
        };

        if matched_rules.is_empty() {
            output.push(record);
        } else {
            if create_duplicates {
                output.push(record.clone());
            }
            for rule in &matched_rules {
                for &mnc in &rule.target_mncs {
                    let mut new_rec = record.clone();
                    new_rec.set_mcc(rule.target_mcc);
                    new_rec.set_mnc(mnc);
                    output.push(new_rec);
                }
            }
        }
    }

    Ok(output)
}
