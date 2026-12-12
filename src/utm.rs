// Adapted from the `utm` crate (https://github.com/gadomski/utm).
// Copyright (c) 2015 Peter J. Gadomski
// SPDX-License-Identifier: MIT
// See ../LICENSE for the license text.

//! Prevod medzi zemepisnými súradnicami a súradnicami UTM.

mod forward;
mod inverse;

pub use forward::to_utm_wgs84;
pub use inverse::wsg84_utm_to_lat_lon;

const ZONE_LETTERS: &'static str = "CDEFGHJKLMNPQRSTUVWXX";

struct Ellipsoid {
    a: f64,
    f: f64,
}
#[derive(Debug, PartialEq)]
pub enum WSG84ToLatLonError {
    EastingOutOfRange,
    NorthingOutOfRange,
    ZoneNumOutOfRange,
    ZoneLetterOutOfRange,
}

const WGS84: Ellipsoid = Ellipsoid {
    a: 6378137.0,
    f: 1.0 / 298.257222101,
};

/// Určí číslo pásma UTM zo zemepisnej dĺžky v stupňoch.
pub fn get_zone_from_lon(lon: f64) -> u8 {
    ((lon + 180.0) / 6.0).floor() as u8 + 1
}

/// Vráti písmeno pásma pre podporovanú zemepisnú šírku.
pub fn lat_to_zone_letter(latitude: f64) -> Option<char> {
    if -80. <= latitude && latitude <= 84. {
        let (_, c) = ZONE_LETTERS
            .char_indices()
            .nth(((latitude + 80.) / 8.).floor() as usize)
            .unwrap();
        return Some(c);
    }
    return None;
}
