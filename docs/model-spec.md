# TrajectoryOS model specification

This documents the implemented baseline 3DoF solver, not validation against a
specific launch vehicle. Numerical, model, and parameter errors are distinct:
reducing integration error does not make uncertain mass, thrust, or aero data
correct.

## Frames and state

The state is `[m, r_ECI(3), v_ECI(3)]`. ECI coincides with ECEF at launch and
ECEF rotates around Z at a constant Earth rate. WGS84 geodetic LLH and local
NED are used for launch, atmosphere, wind, output and attitude. Precession,
nutation, polar motion and UT1-UTC corrections are not modelled.

```
dm/dt = -mdot
dr/dt = v
dv/dt = C_body_to_ECI (F_thrust_body + F_aero_body) / m + g_ECI(r)
```

Gravity is an axisymmetric WGS84/EGM96 J2 model. It excludes higher-order
harmonics, third bodies, solar radiation pressure and relativistic terms.

## Propulsion, attitude and aerodynamics

For an active engine, `F = max(F_vac - A_exit p_ambient, 0)` and
`mdot = F_vac / (Isp_vac g0)`. Thrust and Isp are constants or piecewise
linear stage-local tables. Commanded azimuth/elevation/roll are imposed
kinematically, with optional mounting offsets and gyro-bias drift; baseline
does not solve rotational dynamics, TVC response or attitude-control error.

Relative wind is Earth-relative velocity less configured local NED wind.
`q = 1/2 rho V_air^2`. Aerodynamics uses stage CA and a CN slope or
Mach-by-angle table. Normal force uses total AoA once. The optional thrust
trim is an instantaneous algebraic moment balance, not a rigid-body controller.

Atmosphere is USSA1976 by default or the legacy seven-layer model. Density and
wind tables are supported. Turbulence, viscosity/Reynolds effects, rarefied
flow and time-varying weather are not modelled.

## Constraints, events and numerics

Held-pad and rail motion use an Earth-fixed one-dimensional constraint.
Liftoff, rail exit, depletion, burnout, separation, apogee, Mach 1, maximum-q
and impact use the documented root/optimization searches. Released objects use
the existing 3DoF released-body model.

RK4 is default; Dormand-Prince 5(4) is available. Existing output grids and
event handling are retained. The optimizer is 3DoF and not a 6DoF verifier.

## Fidelity and limitations

| Area | Implemented baseline | Not modelled |
| --- | --- | --- |
| Translation | ECI point mass, J2 gravity | Higher gravity terms, third bodies |
| Attitude | Commanded kinematics | Rigid-body rotation, slosh, flexibility |
| Aerodynamics | CA/CN force tables | Moment/control-surface databases, heating |
| Environment | USSA1976/legacy, tabulated wind | EOP, turbulence, live weather |
| Numerics | RK4, DP5(4), event searches | Dense DOP853 |

## Suspected limitations to investigate

- `aero_stable` aligns instantly with airflow, eliminating the natural
  short-period mode and damping.
- The constant-rotation launch-aligned ECI convention is not GCRF/IAU Earth
  orientation.
- 2D impact ellipse coverage must be checked against chi-square scaling.
- The configured 6DoF schema/state foundation is incomplete and not executable.

