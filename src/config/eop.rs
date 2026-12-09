//! Optional Earth-orientation parameters from an external IERS-style file.
//!
//! Values are deliberately parsed but not applied by the baseline frame
//! transform. Applying them requires the separate IAU 2006/2000A model.

use super::{JulianDate, UtcTime};

/// Earth-orientation parameters at a UTC modified Julian date.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EarthOrientation {
    pub mjd_utc: f64,
    /// Polar motion about the terrestrial X axis [arcsec].
    pub x_pole_arcsec: f64,
    /// Polar motion about the terrestrial Y axis [arcsec].
    pub y_pole_arcsec: f64,
    /// UT1 minus UTC [s].
    pub ut1_minus_utc_s: f64,
}

/// Sorted EOP samples. The accepted portable format is whitespace or
/// comma-separated `MJD x_pole_arcsec y_pole_arcsec UT1-UTC_s`; users should
/// extract these four columns from an official IERS Bulletin A/B file and
/// retain the original file/checksum with their case.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct EarthOrientationTable {
    rows: Vec<EarthOrientation>,
}

impl EarthOrientationTable {
    pub fn parse_four_columns(text: &str) -> Result<Self, String> {
        let mut rows = Vec::new();
        for (line_no, raw) in text.lines().enumerate() {
            let line = raw.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let fields: Vec<&str> = line
                .split(|c: char| c.is_ascii_whitespace() || c == ',')
                .filter(|s| !s.is_empty())
                .collect();
            if fields.len() != 4 {
                return Err(format!("line {}: expected four EOP columns", line_no + 1));
            }
            let parse = |index: usize| {
                fields[index]
                    .parse::<f64>()
                    .map_err(|_| format!("line {}: invalid numeric EOP value", line_no + 1))
            };
            let row = EarthOrientation {
                mjd_utc: parse(0)?,
                x_pole_arcsec: parse(1)?,
                y_pole_arcsec: parse(2)?,
                ut1_minus_utc_s: parse(3)?,
            };
            if !row.mjd_utc.is_finite()
                || !row.x_pole_arcsec.is_finite()
                || !row.y_pole_arcsec.is_finite()
                || !row.ut1_minus_utc_s.is_finite()
            {
                return Err(format!("line {}: EOP values must be finite", line_no + 1));
            }
            if rows
                .last()
                .is_some_and(|previous: &EarthOrientation| previous.mjd_utc >= row.mjd_utc)
            {
                return Err(format!("line {}: MJD values must ascend", line_no + 1));
            }
            rows.push(row);
        }
        if rows.is_empty() {
            return Err("EOP file has no data rows".into());
        }
        Ok(Self { rows })
    }

    /// Linear interpolation between samples, clamped at the supplied range.
    pub fn at_mjd(&self, mjd_utc: f64) -> EarthOrientation {
        let i = self.rows.partition_point(|row| row.mjd_utc <= mjd_utc);
        if i == 0 {
            return self.rows[0];
        }
        if i == self.rows.len() {
            return self.rows[i - 1];
        }
        let a = self.rows[i - 1];
        let b = self.rows[i];
        let f = (mjd_utc - a.mjd_utc) / (b.mjd_utc - a.mjd_utc);
        EarthOrientation {
            mjd_utc,
            x_pole_arcsec: a.x_pole_arcsec + f * (b.x_pole_arcsec - a.x_pole_arcsec),
            y_pole_arcsec: a.y_pole_arcsec + f * (b.y_pole_arcsec - a.y_pole_arcsec),
            ut1_minus_utc_s: a.ut1_minus_utc_s + f * (b.ut1_minus_utc_s - a.ut1_minus_utc_s),
        }
    }

    /// UT1 Julian date from UTC plus the supplied `UT1-UTC` correction.
    /// This does not itself rotate any frame; callers must select and verify
    /// an Earth-orientation model before using it in dynamics.
    pub fn ut1_julian_date(&self, utc: UtcTime) -> JulianDate {
        let utc_jd = utc.julian_date_two_part();
        let eop = self.at_mjd(utc_jd.day + utc_jd.fraction - 2_400_000.5);
        utc_jd.add_seconds(eop.ut1_minus_utc_s)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use approx::assert_relative_eq;

    #[test]
    fn parses_and_interpolates_a_reduced_official_file() {
        let table = EarthOrientationTable::parse_four_columns(
            "# MJD xp yp UT1-UTC\n60000, 0.1, 0.2, -0.03\n60001 0.3 0.4 -0.01\n",
        )
        .unwrap();
        let e = table.at_mjd(60000.5);
        assert_relative_eq!(e.x_pole_arcsec, 0.2);
        assert_relative_eq!(e.y_pole_arcsec, 0.3);
        assert_relative_eq!(e.ut1_minus_utc_s, -0.02);
        let utc = UtcTime::parse("2023-02-25T12:00:00Z").unwrap();
        // MJD 60000.5, therefore use the interpolated -0.02 second offset.
        let ut1 = table.ut1_julian_date(utc);
        assert_relative_eq!(ut1.day + ut1.fraction, utc.julian_date() - 0.02 / 86_400.0);
    }

    #[test]
    fn rejects_unordered_or_nonfinite_rows() {
        assert!(EarthOrientationTable::parse_four_columns("2 0 0 0\n1 0 0 0\n").is_err());
        assert!(EarthOrientationTable::parse_four_columns("1 NaN 0 0\n").is_err());
    }
}
