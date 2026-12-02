# Harness kit v2

The design of how the kit runs one job, from the request to the result. Handed over on 2 December 2026 to be
implemented and tested.

**Nothing in this folder is built. Nothing was run or tested.** It is a design with its reasons. The tests in
`ARCHITECTURE.md` section 10 are what decides whether it holds.

![Harness kit v2: one job, from the request to the result](diagram/harness-kit-v2.png)

## What is here

| file | what it is |
|---|---|
| `ARCHITECTURE.md` | The whole design in one document: what it is, the eleven parts, the three lanes, the record of the work, the rules, what keeps the user's code safe, what happens when a worker stops, what is expected, how it is to be tested, what would prove it wrong, what the platform must provide, and the failure modes found so far |
| `diagram/harness-kit-v2.png`, `.svg` | The picture above, 1840 x 720 |
| `diagram/harness-kit-v2.drawio` | The same diagram, editable in draw.io. One cell per step |
| `diagram/build-diagram.mjs` | The generator: one layout, written out as SVG and as draw.io |

## Read in this order

1. The picture.
2. `ARCHITECTURE.md` sections 1 to 3: the idea, the words, the pipeline on one page.
3. Section 13, the failure modes, before any building.
4. Section 10, the test steps. They are also the order of building: the first thing to build and measure is whether
   a worker started from prepared material really is sooner. Everything else hangs on that.
5. Sections 4 to 9 and 12 while building each part.

## The picture in words

Seven steps in a row: code map and memory, gate, plan and load, write, check, land, hand back. Under the gate, the
one-session lane for a small job or a job of judgment. Under steps 3 to 6, the work's own record and the dispatcher.
Blue is a program with no model in it; amber is model sessions; green is both. The green strip marks what may be
started in excess, raced or thrown away; the red strip marks what is kept. The three gates are marked on steps 3, 6
and 7. Dashed arrows are work going back.

## How v2 relates to kit v1

Kit v1 (`../harness-kit/`) holds sessions to rules and limits and lands several writers through the tests. It does not
run a job. v2 is the design of the job itself. Nothing of v2 is wired to v1 yet; `ARCHITECTURE.md` section 16 lists
the v1 parts that v2 can stand on.

## Rebuild the picture

```
node harness-kit-v2/diagram/build-diagram.mjs
bash docs/program/pipeline-diagram/build/shoot.sh harness-kit-v2/diagram/harness-kit-v2.svg harness-kit-v2/diagram/harness-kit-v2.png
```

The PNG was looked at whole after the last build. The draw.io file was not opened in draw.io (the program is not on
the machine it was made on); its arrows are routed by draw.io, so they will not lie exactly as in the picture.

## Where the reasons are

`ARCHITECTURE.md` section 14 lists every decision (D80 to D103) with its standing in v2, and section 17 says where
the full decision records, the audits and the field files are.
