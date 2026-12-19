# kitplain-hono:1 (written 11 Dec 2026, not built). The job's own runtime and the end commit's packages; no source.
# Context: made by tools/make-context.sh hono-w1-3 <ctx> (the end commit's package.json and yarn.lock only).
FROM node:16-bullseye-slim@sha256:d0612de981085d97da2a3e65ee77e806063f4238262d6f5855fd6564584cf1c0
WORKDIR /work
COPY package.json yarn.lock ./
RUN yarn install --frozen-lockfile --non-interactive && yarn cache clean \
 && rm -f package.json yarn.lock node_modules/.yarn-integrity && ls -A /work
