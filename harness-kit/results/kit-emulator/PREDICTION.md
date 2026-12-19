# Prediction for the test by hand, from the kit emulator, version 2 (11 December 2026)

This was written before any timed result of the test by hand was read. No KIT-UNITS-TEST or UNITS-TEST file was
opened.

Every figure is an **estimate** from the emulator (`kit-sandbox/scripts/v2/emulator/emulate.mjs predict`; raw figures
in `kit-sandbox/runs2/emulator/prediction.json`). Validation of version 2: own counts within 1.3 on all four logged
runs. Left out, the error is 2.36 against a bar of 1.8 (a miss, after one revision), so absolute times can be off by
about that factor.

## Inputs

- **Hono:** 328 places in units of 112, 50, 74 and 92, planner 223 s (measured), 3 seams.
- **Black:** 219 places in units of 70, 88 and 61, planner 356 s (measured), 7 seams.
- **Check times:** Fomi's, as measured, times 0.5 to 2. Nothing has been measured on Hono or Black.
- **Plain session:** start 125 to 198 s and b of 1.47 to 3.98 s a place. The same b is used in both arms.
- **UNITS bands:** unit work 1 to 1.15 x b; tool share 0.25 to 0.5 on 4 slots; mending chance 0.2 to 0.8 and mending
  size 1 to 5 % of places.
- **Not modelled:** the seams, except through the mending band.
- **Settings:** 400 draws at the mid of every band, and 200 draws at each band end, one band at a time.

## Prediction (minutes)

The median is at the mid of every band (b 2.73, start 162 s, checks x 1).

| job | arm | median (10th to 90th) | range of the median over the band ends | the band that moves it most |
|---|---|---|---|---|
| Hono | UNITS | **16.5** (14.7 to 23.1) | 13.9 to 22.0 | mending chance (15.5 to 22.0); b (13.9 to 19.0); checks (14.4 to 20.6) |
| Hono | PLAIN | **17.6** | 10.7 to 24.4 | b (10.7 to 24.4) |
| Black | UNITS | **17.6** (15.9 to 23.8) | 15.5 to 22.7 | mending chance (16.7 to 22.7); checks (15.5 to 21.5); b (15.5 to 19.4) |
| Black | PLAIN | **12.6** | 8.1 to 17.2 | b (8.1 to 17.2) |
| Hono | kit RAN (for information) | 96.8 (85.7 to 177.8) | 70.4 to 151.1 | checks |
| Hono | kit ALL16 (for information) | 22.0 (20.9 to 22.9) | 19.9 to 26.7 | checks |
| Black | kit RAN (for information) | 66.3 (60.6 to 121.4) | 48.7 to 103.1 | checks |
| Black | kit ALL16 (for information) | 18.1 (16.9 to 18.9) | 16.1 to 22.4 | checks |

## What it says

- **Hono:** UNITS and PLAIN are about even at the mid (16.5 against 17.6 minutes). UNITS comes out ahead when b is
  above about 2.4 s a place, and behind below that.
- **Black:** PLAIN is ahead (12.6 against 17.6) over the whole b band. Its units are small against a session's start
  and its planner is slow.
- **The kit as built (RAN)** is 4 to 6 times slower than either arm.

## What would refute it

Either of these refutes the prediction:

- On either job, a measured arm falls outside its range of band ends, widened by its own 10th to 90th. That is
  roughly UNITS 13 to 25 minutes and PLAIN 10 to 25 (Hono) or 8 to 18 (Black).
- On Black, UNITS beats PLAIN.
