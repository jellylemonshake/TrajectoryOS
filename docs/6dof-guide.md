# 6DoF guide

6DoF is opt-in: set `"dynamics": { "mode": "6dof" }`. A real run must provide each stage's `mass_properties` (`source: "supplied"`, CG and all three principal inertias), `aero.moments`, and `control`. Omission is a validation error with its JSON path; the simulator must never infer them.

`estimate: "uniform_cylinder"` exists only for demonstrations. It labels the properties as `estimated`; such output must not be described as validated or more accurate.

Interpret 6DoF results alongside the 3DoF baseline. Examine alpha/beta and `q * alpha`, body rates, moments, and gimbal saturation before treating a change in apogee or impact as physical. The optimizer remains a 3DoF tool.
