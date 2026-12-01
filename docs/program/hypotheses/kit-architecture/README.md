# Kit pipeline diagram (2 December 2026)

The picture behind `docs/program/hypotheses/KIT-ARCHITECTURE-HYPOTHESIS-2026-12-02.md`, section 3: the chosen
pipeline, one job from the request to the result. It shows a design. Nothing in it is built or tested.

| File | Contents |
|---|---|
| `kit-pipeline.drawio` | The diagram, editable in draw.io (the desktop app or the VS Code extension). One cell per step, the small parts listed inside it. |
| `kit-pipeline.svg`, `kit-pipeline.png` | The same diagram as a picture, 1840 x 730. |
| `build-diagram.mjs` | The generator: one layout, written out as SVG and as draw.io. |

Seven steps in a row (code map, size gate, shared decisions, writing, check at every write, joining, hand-back),
the dispatcher under the four middle steps, and the one-session lane for a small job. Blue is a program with no
model in it; amber is model sessions. Dashed arrows are the three ways work goes back.

## Rebuild

```
node docs/program/hypotheses/kit-architecture/build-diagram.mjs
bash docs/program/pipeline-diagram/build/shoot.sh docs/program/hypotheses/kit-architecture/kit-pipeline.svg docs/program/hypotheses/kit-architecture/kit-pipeline.png
```

## What was and was not checked

- The PNG was looked at whole after the last build.
- The draw.io file was not opened in draw.io: the program is not on this PC, and project content is not sent to the
  web app. It is written in the same form as the earlier diagrams of this repository, which were opened there with
  placeholder content. Its arrows are routed by draw.io, so they will not lie exactly as in the picture.
