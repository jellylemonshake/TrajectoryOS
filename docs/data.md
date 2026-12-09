# External research data

TrajectoryOS deliberately does not embed mutable scientific-data tables.
Baseline runs need no external file and remain unchanged. Research features
that require external data stay disabled until the user supplies it.

## Leap seconds and EOP

For UTC-to-TAI/TT conversion, obtain the current `leap-seconds.list` from an
official IERS or NIST distribution and retain its source URL, publication date
and checksum with the case. `LeapSeconds::parse_ntp_list` accepts its data
records as `NTP-seconds TAI-minus-UTC`, ignores comment lines, and rejects
unordered/malformed records. It intentionally embeds no values, preventing a
silent stale-table result.

IERS publishes current EOP and time-scale services at
<https://www.iers.org/iers/en/dataproducts/tools/webservices/webservice>.
Earth-orientation and polar-motion application is not implemented yet; merely
loading a table must not be described as applying IAU 2006/2000A corrections.

`EarthOrientationTable::parse_four_columns` accepts a reduced, auditable
four-column extraction (`MJD UTC`, `x pole`, `y pole`, `UT1-UTC`) from the
official source. It validates ordered finite samples and linearly interpolates
them. This is data plumbing only: baseline frames still use constant Earth
rotation until the cited IAU transform is implemented and verified.

The table can derive a two-part UT1 Julian date from `UT1-UTC`; it does not
infer missing EOP values and it does not alter a baseline run.
