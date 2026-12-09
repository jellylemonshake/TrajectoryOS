use nalgebra::{Matrix3, Vector3};

/// Provenance attached to every 6DoF result.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MassPropertiesSource {
    Supplied,
    Estimated,
}

/// Instantaneous properties about the CG in body axes.
#[derive(Debug, Clone)]
pub struct MassProperties {
    pub mass_kg: f64,
    pub cg_body_m: Vector3<f64>,
    pub inertia_kg_m2: Matrix3<f64>,
    pub source: MassPropertiesSource,
}

impl MassProperties {
    /// Clearly-labelled sample-data helper.  It is not a substitute for a
    /// measured mass-properties table: propellant is assumed to burn evenly.
    pub fn uniform_cylinder(mass_kg: f64, length_m: f64, diameter_m: f64) -> Self {
        let r = diameter_m * 0.5;
        Self {
            mass_kg,
            cg_body_m: Vector3::zeros(),
            inertia_kg_m2: Matrix3::from_diagonal(&Vector3::new(
                0.5 * mass_kg * r * r,
                mass_kg * (3.0 * r * r + length_m * length_m) / 12.0,
                mass_kg * (3.0 * r * r + length_m * length_m) / 12.0,
            )),
            source: MassPropertiesSource::Estimated,
        }
    }
}
