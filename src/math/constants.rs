/// WGS 84 semi-major axis [m]. Source: NGA, *World Geodetic System 1984*
/// defining parameters: <https://earth-info.nga.mil/?action=wgs84&dir=wgs84>.
pub const WGS84_A: f64 = 6_378_137.0;

/// WGS 84 flattening [-]. Same NGA source as [`WGS84_A`].
pub const WGS84_F: f64 = 1.0 / 298.257_223_563;

/// WGS 84 ellipsoid eccentricity squared [-].
pub const WGS84_E2: f64 = WGS84_F * (2.0 - WGS84_F);

/// WGS 84 geocentric gravitational constant (atmosphere included) [m^3/s^2].
/// Source: NGA WGS 84 defining parameters (not the GPS-user GM).
pub const MU_EARTH: f64 = 3.986_004_418e14;

/// WGS 84 nominal mean Earth angular velocity [rad/s]. Source: NGA WGS 84.
pub const OMEGA_EARTH: f64 = 7.292_115_9e-5;

/// Conventional standard acceleration of free fall [m/s^2]. Source: 3rd CGPM
/// (1901), Declaration 2: <https://www.bipm.org/en/committees/cg/cgpm/3-1901/resolution-2>.
pub const G0: f64 = 9.80665;

/// Gas constant for dry air [J/(kg K)].
pub const R_DRY_AIR: f64 = 287.05287;

/// Standard atmosphere conditions at sea level.
pub const STD_PRESSURE_SL: f64 = 101_325.0;
pub const STD_TEMPERATURE_SL: f64 = 288.15;
pub const STD_DENSITY_SL: f64 = 1.225;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wgs84_defining_parameters_match_nga_publication() {
        assert_eq!(WGS84_A, 6_378_137.0);
        assert_eq!(1.0 / WGS84_F, 298.257_223_563);
        assert_eq!(MU_EARTH, 3.986_004_418e14);
        assert_eq!(OMEGA_EARTH, 7.292_115_9e-5);
    }

    #[test]
    fn conventional_standard_gravity_matches_cgpm() {
        assert_eq!(G0, 9.80665);
    }
}
