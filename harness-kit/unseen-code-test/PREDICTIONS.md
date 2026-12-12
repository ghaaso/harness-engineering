# Predictions, written before any of your runs (12 December 2026)

Written from the formula and the facts as they stood on 12 December 2026, before anything ran on your machine. The
SHA-256 of this file is in `README.md`; the commit on the owner's line that carries it is the seal. Do not edit this
file: a correction is a new file beside it. Each prediction says the measure it is read by and what would refute it.
Marks: [m] measured, [c] computed by a program, [assumed] reasoned without a measurement. "Here" is the owner's PC.

## The anchor

**P1.** Your anchor's pace b on the Hono job lies between 0.73 and 2.45 s a counted place (1.34 s here, divided and
multiplied by 1.83, the largest gap seen between two plain runs of one job [m, kit v3's logs]). Read by: b in the
anchor's `numbers.md`. Refuted if outside: then your machine and account differ from this PC by more than one run's
spread, and only R can be compared.

**P2.** The anchor finishes (judge FINISHED) in one run, with no resume [m here: one run, one stop, done]. Read by:
the run sheet.

## The pace on code the models have not seen

**P3.** On every one of your jobs the plain session is slower per counted place than on the anchor: R = b(job) /
b(anchor) above 1 [assumed: on well-known code the sessions wrote from recall, which the facts call a lower bound].
Read by: R for each job. Refuted by any job with R at or below 1.

**P4.** The median R over your jobs is at least 2 [assumed: the recall paces here are 1.34 and 2.23 s; the owner's own
long tasks read from his logs ran at 21 s a place at the middle, an upper bound since a transcript undercounts places
and much of that time was commands]. Read by: the median of R. Refuted below 2.

**P5.** The time to the first edit is longer on your jobs than the 357 s middle of the two recalled runs here (261 and
488 s) [assumed: reading before the first edit is longer on code a model has not seen]. Read by: the median first-edit
time in your jobs' `numbers.md`. Refuted at or below 357 s.

**P6.** A plain session counts 0.51 to 0.71 M tokens a minute of its wall time [m here, two runs; the same model].
Read by: total tokens / T for each pace run. Refuted if the median over your runs is outside that band.

## The split

**P7.** On each job you chose as able to pay, at least two of its three plans give a lower figure (the heaviest
chain's share by the plan's own ties) of at most 3 % [m here: 0.5 to 1.5 % on nine plans]. Read by:
`count-plan.mjs`. Refuted if two of three plans of a job give more than 3 %.

**P8.** On every job, the upper figure (with the authors' links the plan holds apart, cautious reading) is at least
ten points above the lower figure [m here: 28 to 43 % against 0.5 to 1.5 %]: the old gap between the two readings is
reproduced on unseen code. Read by: `count-authors.mjs`. Refuted on a job whose gap is under ten points.

**P9.** Your counted places are 2.0 to 3.6 times a plan's own count of places on each job [c here, three jobs]. Read
by: counted places / the plan's places. Refuted by the middle plan of any job outside that band.

**P10.** A head plans a job in 453 x (n / 620)^0.55 seconds at the centre, n your job's counted places, within the
band 329 x (n / 620)^0.3 to 680 x (n / 620)^0.8 [c here from nine plans at 573 to 646 places; the exponent is
assumed]. Read by: the head's wall time. Refuted if the middle head of a job lies outside the band.

## The gate and the route

**P11.** On the job you chose as one that should not pay, the sealed figure is 1.00 (the gate keeps the plain
session) [c: a job that is one tied piece or a single fast change gives no speed-up by the formula]. Read by: the
seal. Refuted if its sealed figure leaves the plain session.

**P12.** A run of the route by hand counts 1.1 to 1.9 times the tokens of a plain run of the same job [c, the
formula's count for the coarse grain]. Read by: the tokens of the route's runs (every session of the run summed)
over the mean of the two plain runs. Refuted outside that band.

**P13.** Where a job passes stop or go 3, its measured speed-up in the route by hand lies within the spread of its two
runs around the sealed figure: the formula's own refutation line [c]. Read by: stop or go 4 in `ROAD.md`. Refuted on
the first paying job if it does not.

## Not predicted

Whether any of your jobs passes stop or go 3: nothing measured on code the models have not seen allows a number.

DONE
