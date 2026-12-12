//! Práca so šablónami Excelu. Výpočty pokrytia zostávajú v module measurements.

mod cells;
mod measurements;
mod tables;

pub use cells::{update_excel_cell, update_excel_cell_smart};
pub use measurements::{write_measurements_to_excel, write_measurements_to_excel_mobile};
pub use tables::{fill_row, fill_row_db, get_positions_of_table, get_rows_of_table};
