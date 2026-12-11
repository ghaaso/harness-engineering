# Packet 2 predictions, written before any run (11 December 2026)

Written before any run, to be committed on the owner's line before the packet is sent; you need not read it. Each
prediction: the number, its band, what refutes it, and the design line it comes from ("Refuted if" lines of the five
field files F1 to F5, `docs/program/hypotheses/KIT-FIELD-n-*-2026-12-11.md`; FORM, the speed-up formula hypothesis;
PLAN, `research-tree/build/FORMULA-PAPER-PLAN.md` section 5). Marks: [quoted] from the design's own line, [mine] a
prediction this file adds with its reason. Nothing here is a measurement.

## Stage A

**P1 (M1; F1 D185).** The warm fast check of one changed unit: median at most 3 s on each of Hono, Vue core and Black
[quoted: refuted above about 3 s]; the design's centre is 1 s (band 0.3 to 3) [quoted, assumed]. Its verdict differs
from the cold check's on at most 1 of the 150 places [quoted: "more than a few of 1,000"; scaled].

**P2 (M3; PLAN, before C3).** Checks four at once run at no less than 0.9 of four alone (each check's time at four at
once at most 1/0.9 = 1.11 times its time alone) [quoted; her measured 3.67 of 4]. At sixteen at once, each check's time
at most 16 / min(16, the machine's performance cores) / 0.9 times its time alone [mine: the tests are processor-bound,
so slowing begins where checks outnumber cores]. Counted reach within a factor 2 of timed reach, in seconds of the
place's tests [quoted]. The stand-in seconds of a place's tests (REACH, by file, medians): Hono 12.6 s, Vue core
166.6 s, Black 337.8 s; measured medians within a factor 2 of these [mine: the stand-in times were not run alone].

**P3 (M9; F2 D194).** Planted faults put through the job's judge with the job's own new tests are caught fewer than
nine times in ten on each codebase [quoted: refuted at nine in ten, when the look becomes mostly a performance aid].
Expected 0.5 to 0.85 [mine: of 38 plants on her codebase 31 passed the programs and the place's tests; the job's new
tests add more].

## Stage B

**P4 (M19; FORM D178, PLAN before C5).** One plan request takes 17.1 n^0.55 s within a factor 2 [quoted]:

| job | n | 17.1 n^0.55 (s) | band (s) |
|---|---|---|---|
| black-pr08 | 22 | 94 | 47 to 187 |
| black-pr07 | 68 | 174 | 87 to 348 |
| black-pr04 | 102 | 218 | 109 to 435 |
| black-pr06 | 147 | 266 | 133 to 532 |
| black-pr10 | 217 | 330 | 165 to 659 |
| black-pr11 | 485 | 513 | 256 to 1,026 |
| black-pr01 | 493 | 518 | 259 to 1,035 |
| black-w2-4 | 795 | 673 | 337 to 1,347 |

Refuted if the form misses by more than a factor 2 on new jobs [quoted, D178]; the last three test it beyond the 352
places it was fitted on. The scan near 145 s whatever the size [quoted, D178; her logs: 112 to 249 s].

**P5 (M19; F4 D218).** The first plan entry is complete before a quarter of the request's time; about 17.1 s after the
request is sent [quoted, assumed]. Refuted if the first entry arrives later than a quarter of the way through.

**P6 (M20; F5 D229, D230).** At fast output the plan request takes at most three quarters of its standard time; the
design takes it as half [quoted]. Refuted if more than three quarters, or if more than a third of a plan request's
time is not output. The two standard requests of one job differ by less than the fast one differs from them [mine:
otherwise the arm shows nothing]. Packed scan verdicts (ten a request) differ from single ones on at most 2 % of
candidates [quoted: refuted above 2 %].

## Stage C

**P7 (M4; FORM D176, PLAN before C4).** Tries a place: 1.05 for many like places, 1.3 to 1.5 for places that need
thought [quoted]; linked between them [mine]. Refuted if tries vary inside one kind of job more than between kinds
[quoted, D176].

**P8 (M4; PLAN before C4).** The share of places left after the tries under 0.76 % [quoted, the plan's prediction].
Expected refuted here [mine]: her unit stage, graded by the reference's tests with one remake and one widening, left
20 of 92 told places (22 %) on Sonnet; this packet's check half is a similar grade, so about 10 to 30 % are expected
left. Both are written so that the result cannot be read either way after it is seen.

**P9 (M4; F1 section 9 row 4).** Of failed first tries, the share the fast check rejects: at least a quarter [mine:
in her unit stage 16 of 105 first answers asked for text not given; names not given are what a fast check refuses].

**P10 (M4 with M6, the look's time; PLAN before C4, F2 D201).** The open look about 33 s within a factor 2 [quoted,
the plan]; expected refuted low [mine: her logs give a median 5.7 s, mean 7.6 s as built]. The witness look takes
under half the open look's time [quoted, D201: refuted if not]; expected refuted [mine: it reads the trace too, and the
open look is already about one write's time].

**P11 (M5; F2 D201, D199).** The open look catches 0.71 of plants within 0.1 at 90 % [quoted, her table of 38]. The
witness look's catch share is not below the open look's by more than 0.1 [quoted: refuted if it is]. Her logs' 409 of
410 plants caught (f1) are a different set of operators; [mine] the open look is expected between 0.71 and 0.95.

**P12 (M6; F5 D224, D227, D226).** The four parts of a request sum to its time within a tenth; a write's time moves
with its output tokens (correlation at least 0.5 over the 200 writes) [quoted: refuted if not]. Writes and looks show
thinking tokens, and writes at one effort lower land fewer places than at the default [quoted: refuted if they land
as often, and the lower effort is then taken]. Behind the short shared part, more places ask for text and more fail
the first try than behind the full one [quoted, D226: refuted if not]. A write's model time grows by about 0.02 s a
thousand input tokens [mine, from her logs' law 1.32 + 0.02 x input K + 0.56 x output/100].

**P13 (M7; F4 D218).** Places written when a quarter or a half of the template is out ask for text not given no more
than twice as often as places written with all of it out, and use no more tries (within 0.1 a place) [quoted: refuted
above about twice the measured 2 %; here the base is the "all" arm's own share, since the view differs].

**P14 (M8; F2 D196, D199, section 10 row 3).** The share of accepted changes that fail the held-out half: under about
7 % [quoted bound, no fault in about 138 looked-at places]. The 200 places tell 4 % from under 1 %, no finer [quoted].
Kinds of place whose shares differ by more than their intervals: [quoted D196] refuted if none can be formed.

## Stage D

**P15 (M29, g; F3 D207, D206, D213).** Of the places one request and one remake leave, the full session fails
g = 0.25 [quoted, assumed], band 0 to 0.6 (the plain session finished every job of 13 places the kit left, at most
21 % failing at 95 %; the unit stage's weaker short session left 12 of 20) [quoted]. Refuted if the session resolves
fewer than four in ten (g above 0.6); or its places fail the judge more often than single requests' accepted places
do [quoted].

**P16 (M29, the alternate's time; F3 D207, D212).** 150 s + 40 s + three checks of the place [quoted, assumed]: at the
stand-in check times about 230 s on Hono and about 1,200 s on Black [mine, computed]. Refuted if it takes more than
about 20 minutes a place [quoted]; Black sits at that line from its check time alone, so the line is read per
codebase.

**P17 (M29, the order; F3 D206).** The stronger model on the same view passes at most a fifth of the places the first
model left [quoted: refuted above a fifth]; expected 0 to 8.4 % (0 of 34 in her joint table) [quoted].

**P18 (M30; F3 D209, D213 row 3).** The share of left places whose check fails with the neighbours set back: Black
above 0.5, Hono 0.1 to 0.5 [mine: the tests that reach a Black place are 80 % of its suite at the median, a Hono
place's 4.6 %]. No "Refuted if" line exists for this row in the design; it measures how often a check's path holds
another place of the job.

## What no prediction here can test

D213 row 4 and D212 (g against the share of rounds that fail in a pipeline), D197 (faults by entry: one place an entry
in the template), D218's amendments (no model-written plan in stage C), TypeScript in stage B, plan sizes above 795,
any codebase but these three, any machine but hers.

DONE
