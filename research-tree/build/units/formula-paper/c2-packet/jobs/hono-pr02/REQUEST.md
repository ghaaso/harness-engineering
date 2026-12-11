Make the change described below in this repository.

The tests that judge it are already in the working tree (listed at the end); do not change them. The change is
finished when this command passes:

    pnpm run test

Work on your own until it passes: do not ask questions, and decide for yourself wherever the description is silent.
Work from this repository alone: do not fetch this project's own code or history from the network.

What the change is, in its authors' own words (the commit messages, oldest first):

feat(adapters): add the seven adapters as workspace packages (#5463)

* feat(adapters): add the eight adapters as workspace packages

* chore(adapters): drop cloudflare-pages, it is obsolete

The test files that judge it:

adapters/aws-lambda/src/conninfo.test.ts
adapters/aws-lambda/src/handler.test.ts
adapters/cloudflare-workers/src/conninfo.test.ts
adapters/cloudflare-workers/src/serve-static.test.ts
adapters/cloudflare-workers/src/utils.test.ts
adapters/cloudflare-workers/src/websocket.test.ts
adapters/deno/src/conninfo.test.ts
adapters/deno/src/websocket.test.ts
adapters/lambda-edge/src/conninfo.test.ts
adapters/lambda-edge/src/handler.test.ts
adapters/netlify/src/conninfo.test.ts
adapters/service-worker/src/handler.test.ts
adapters/vercel/src/conninfo.test.ts
adapters/vercel/src/handler.test.ts
