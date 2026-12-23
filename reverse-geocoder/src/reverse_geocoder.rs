//! A library for fast, offline reverse geocoding. The location data are from [GeoNames](http://www.geonames.org/).
//!
//! # Usage
//! ```
//! use reverse_geocoder::{ReverseGeocoder, SearchResult};
//!
//! let geocoder = ReverseGeocoder::new();
//! let coords = (40.7831, -73.9712);
//! let search_result: SearchResult = geocoder.search(coords);
//! println!("Distance {}", search_result.distance);
//! println!("Record {}", search_result.record);
//! ```

use kiddo::{ImmutableKdTree, SquaredEuclidean};
use serde::{Deserialize, Serialize};
use std::fmt;
use std::fs::File;
use std::io::Read;
use std::path::Path;

/// A parsed location.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Record {
    /// Latitude
    pub lat: f64,
    /// Longitude
    pub lon: f64,
    /// Location name
    pub name: String,
    /// Administrative district 1
    pub admin1: String,
    /// Administrative district 2
    pub admin2: String,
    /// Country Code
    pub cc: String,
}

impl Record {
    /// This location as 3D cartesian coordinates on a unit sphere.
    pub fn as_xyz(&self) -> [f64; 3] {
        degrees_lat_lng_to_unit_sphere(self.lat, self.lon)
    }
}

impl fmt::Display for Record {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "({}, {}): {}, {}, {}, {}",
            self.lat, self.lon, self.name, self.admin1, self.admin2, self.cc
        )
    }
}

/// Converts Earth surface co-ordinates in degrees of latitude and longitude to 3D cartesian coordinates on a unit sphere
pub fn degrees_lat_lng_to_unit_sphere(lat: f64, lng: f64) -> [f64; 3] {
    // convert from degrees to radians
    let lat = lat.to_radians();
    let lng = lng.to_radians();

    // convert from ra/dec to xyz coords on unit sphere
    [lat.cos() * lng.cos(), lat.cos() * lng.sin(), lat.sin()]
}

/// Search result from querying a lat/long.
#[derive(Debug, Serialize, Clone)]
pub struct SearchResult<'a> {
    /// Squared straight-line (chord) distance from the given lat/long on a unit sphere.
    /// This is not in kilometres or degrees.
    pub distance: f64,
    /// Closest place information.
    pub record: &'a Record,
}

/// A reverse geocoder.
pub struct ReverseGeocoder {
    locations: Vec<Record>,
    tree: ImmutableKdTree<f64, 3>,
}

impl ReverseGeocoder {
    /// Create a new reverse geocoder from the built-in cities.csv.
    pub fn new() -> ReverseGeocoder {
        let cities = include_str!("../cities.csv");
        Self::from_reader(cities.as_bytes()).expect("built-in cities.csv is valid")
    }

    /// Create a new reverse geocoder from a CSV file with the header
    /// `lat,lon,name,admin1,admin2,cc`.
    ///
    /// Returns an error if the file can't be read or parsed, or has no records.
    pub fn from_path<P: AsRef<Path>>(file_path: P) -> Result<ReverseGeocoder, std::io::Error> {
        Self::from_reader(File::open(file_path)?)
    }

    fn from_reader<R: Read>(reader: R) -> Result<ReverseGeocoder, std::io::Error> {
        let locations = csv::Reader::from_reader(reader)
            .into_deserialize()
            .collect::<Result<Vec<Record>, _>>()?;

        if locations.is_empty() {
            return Err(std::io::Error::other("Need one or more records"));
        }

        let points: Vec<_> = locations.iter().map(Record::as_xyz).collect();
        let tree = ImmutableKdTree::new_from_slice(&points).map_err(std::io::Error::other)?;

        Ok(ReverseGeocoder { locations, tree })
    }

    /// Search for the closest record to a given (latitude, longitude).
    pub fn search(&self, loc: (f64, f64)) -> SearchResult<'_> {
        let query = degrees_lat_lng_to_unit_sphere(loc.0, loc.1);
        let nearest_neighbor = self
            .tree
            .query(&query)
            .nearest_one::<SquaredEuclidean<f64>>()
            .execute();

        SearchResult {
            distance: nearest_neighbor.distance,
            record: &self.locations[nearest_neighbor.item as usize],
        }
    }
}

impl Default for ReverseGeocoder {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_finds_4_places() {
        let geocoder = ReverseGeocoder::new();

        let manhattan = geocoder.search((40.7831, -73.9712));
        assert_eq!(manhattan.record.name, "Manhattan");

        let slp = geocoder.search((44.962786, -93.344722));

        assert_eq!(slp.record.name, "Saint Louis Park");

        // [44.894519, -93.308702] is 60 St W @ Penn Ave S, Minneapolis, Minnesota; however, this is physically closer to Richfield
        let mpls = geocoder.search((44.894519, -93.308702));
        assert_eq!(mpls.record.name, "Richfield");

        // [44.887055, -93.334204] is HWY 62 and Valley View Road, which is in Edina
        let edina = geocoder.search((44.887055, -93.334204));
        assert_eq!(edina.record.name, "Edina");
    }

    #[test]
    fn it_loads_locations_from_a_path() -> Result<(), std::io::Error> {
        let geocoder = ReverseGeocoder::from_path("./cities.csv")?;
        geocoder.search((45.0, 54.0));
        Ok(())
    }

    #[test]
    fn it_handles_a_nearly_blank_file() {
        let geocoder = ReverseGeocoder::from_path("./nearly-blank.csv");
        assert!(geocoder.is_err());
    }

    #[test]
    fn it_handles_a_blank_file() {
        let geocoder = ReverseGeocoder::from_path("./blank.csv");
        assert!(geocoder.is_err());
    }

    #[test]
    fn it_handles_an_infinite_coordinate() {
        let geocoder = ReverseGeocoder::new();
        geocoder.search((f64::INFINITY, 54.0));
    }

    #[test]
    fn it_handles_a_nan_coordinate() {
        let geocoder = ReverseGeocoder::new();
        geocoder.search((f64::NAN, 54.0));
    }

    #[test]
    fn it_matches_a_brute_force_search() {
        let geocoder = ReverseGeocoder::new();
        for lat in (-90..=90).step_by(15) {
            for lon in (-180..=180).step_by(30) {
                let (lat, lon) = (f64::from(lat), f64::from(lon));
                let query = degrees_lat_lng_to_unit_sphere(lat, lon);
                let expected = geocoder
                    .locations
                    .iter()
                    .map(|record| {
                        let point = record.as_xyz();
                        (0..3).map(|i| (point[i] - query[i]).powi(2)).sum::<f64>()
                    })
                    .fold(f64::INFINITY, f64::min);

                let result = geocoder.search((lat, lon));
                assert!((result.distance - expected).abs() < 1e-12, "({lat}, {lon})");
            }
        }
    }
}
