use nalgebra::{Matrix3, Quaternion, UnitQuaternion, Vector3};

/// `[m, r_ECI(3), v_ECI(3), q_body_to_ECI(wxyz), omega_body(3)]`.
pub type State6 = [f64; 14];

pub fn quaternion(y: &State6) -> UnitQuaternion<f64> {
    UnitQuaternion::new_normalize(Quaternion::new(y[7], y[8], y[9], y[10]))
}

pub fn body_rates(y: &State6) -> Vector3<f64> {
    Vector3::new(y[11], y[12], y[13])
}

/// Rigid-body part of the 6DoF equations. `force_body` excludes gravity;
/// `gravity_eci` is an acceleration. `inertia_dot` and `jet_moment` retain
/// the variable-mass terms instead of silently dropping them.
#[allow(clippy::too_many_arguments)]
pub fn rigid_body_derivative(
    y: &State6,
    mass_flow_kg_s: f64,
    force_body: Vector3<f64>,
    gravity_eci: Vector3<f64>,
    moment_body: Vector3<f64>,
    inertia: Matrix3<f64>,
    inertia_dot: Matrix3<f64>,
    jet_moment: Vector3<f64>,
) -> State6 {
    let q = quaternion(y);
    let w = body_rates(y);
    let v = Vector3::new(y[4], y[5], y[6]);
    let h = inertia * w;
    let w_dot = inertia
        .lu()
        .solve(&(moment_body - w.cross(&h) - inertia_dot * w - jet_moment))
        .unwrap_or_else(Vector3::zeros);
    // qdot = 1/2 q ⊗ (0,w), scalar first Hamilton convention.
    let qq = q.into_inner();
    let qdot = qq * Quaternion::from_parts(0.0, w) * 0.5;
    let a = if y[0] > 0.0 {
        q.transform_vector(&force_body) / y[0] + gravity_eci
    } else {
        gravity_eci
    };
    [
        -mass_flow_kg_s,
        v.x,
        v.y,
        v.z,
        a.x,
        a.y,
        a.z,
        qdot.w,
        qdot.i,
        qdot.j,
        qdot.k,
        w_dot.x,
        w_dot.y,
        w_dot.z,
    ]
}

/// Quaternion projection after an RK step.  It is intentionally explicit so
/// callers can record pre-projection norm drift in provenance.
pub fn renormalize(y: &mut State6) -> f64 {
    let norm = (y[7] * y[7] + y[8] * y[8] + y[9] * y[9] + y[10] * y[10]).sqrt();
    if norm.is_finite() && norm > 0.0 {
        for x in &mut y[7..11] {
            *x /= norm;
        }
    }
    (norm - 1.0).abs()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::math::integrator::RungeKutta4;
    use approx::assert_relative_eq;

    #[test]
    fn constant_torque_spins_up() {
        let y = [
            1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0,
        ];
        let i = Matrix3::identity() * 2.0;
        let out = RungeKutta4.integrate_const(
            y,
            0.0,
            4.0,
            0.01,
            |_, s| {
                rigid_body_derivative(
                    s,
                    0.0,
                    Vector3::zeros(),
                    Vector3::zeros(),
                    Vector3::new(0.0, 0.0, 3.0),
                    i,
                    Matrix3::zeros(),
                    Vector3::zeros(),
                )
            },
            |_, _| {},
        );
        assert_relative_eq!(out[13], 6.0, epsilon = 1e-10);
    }

    #[test]
    fn quaternion_norm_is_projected() {
        let mut y = [0.0; 14];
        y[7] = 2.0;
        assert_relative_eq!(renormalize(&mut y), 1.0, epsilon = 1e-15);
        assert_relative_eq!(y[7], 1.0, epsilon = 1e-15);
    }
}
