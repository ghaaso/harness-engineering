# Kit pipeline diagram, second design (2 December 2026)

The picture behind `docs/program/hypotheses/KIT-ARCHITECTURE-B-HYPOTHESIS-2026-12-02.md`, section 3: one job from the
request to the result. It shows a design. Nothing in it is built or tested.

| File | Contents |
|---|---|
| `kit-pipeline-b.drawio` | The diagram, editable in draw.io. One cell per step, the small parts listed inside it. |
| `kit-pipeline-b.svg`, `kit-pipeline-b.png` | The same diagram as a picture, 1840 x 720. |
| `build-diagram-b.mjs` | The generator: one layout, written out as SVG and as draw.io. |

Seven steps in a row (code map and memory, gate, plan and load, write, check, land, hand back). Under the gate the
one-session lane for a small job or a job of judgment. Under steps 3 to 6 the work's own record and the dispatcher.
Blue is a program with no model in it; amber is model sessions; green is both. The green strip marks what may be
wasted or thrown away; the red strip marks what is kept. Dashed arrows are work going back.

## Rebuild

```
node docs/program/hypotheses/kit-architecture-b/build-diagram-b.mjs
bash docs/program/pipeline-diagram/build/shoot.sh docs/program/hypotheses/kit-architecture-b/kit-pipeline-b.svg docs/program/hypotheses/kit-architecture-b/kit-pipeline-b.png
```

## What was and was not checked

- The PNG was looked at whole after the last build.
- The draw.io file was not opened in draw.io: the program is not on this PC, and project content is not sent to the
  web app. It is written in the same form as the first design's diagram. Its arrows are routed by draw.io, so they
  will not lie exactly as in the picture.
