# Image of hono-w1-3

The job's own runtime (Node 16, yarn 1) and the end commit's packages installed, no source. The network is on for the
build of the image only; every run uses the image with the network off. Build with `node ../../tools/run/image.mjs . --build`
(from this folder).

The recipe (the fenced block marked dockerfile; `image.mjs` writes it into a context folder):

```dockerfile
FROM node:16-bullseye-slim@sha256:d0612de981085d97da2a3e65ee77e806063f4238262d6f5855fd6564584cf1c0
WORKDIR /work
COPY package.json yarn.lock ./
RUN yarn install --frozen-lockfile --non-interactive && yarn cache clean \
 && rm -f package.json yarn.lock node_modules/.yarn-integrity && ls -A /work
```

The files of the end commit the install needs (taken with git into the context; one path a line):

```context-files
package.json
yarn.lock
```

The packages stay in `/work/node_modules`; each command of a run starts with them linked into the copy of the run
folder (`/t/node_modules`). The recipe removes only the install's own two files and its integrity marker, and no link
or program of the test runner (`node_modules/.bin` stays).

DONE
