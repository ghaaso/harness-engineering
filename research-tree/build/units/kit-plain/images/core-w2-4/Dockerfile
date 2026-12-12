# kitplain-core:1 (written 11 Dec 2026, not built). Node 10 (chosen: see DOWNLOADS.md) and the end commit's packages.
# Context: tools/make-context.sh core-w2-4 <ctx> (the end's package.json, yarn.lock and each packages/*/package.json:
# yarn workspaces need them to install). After the install the manifests and the workspace links are removed, so no
# file of the authors' later code is in the image; jest finds @vue/* by the moduleNameMapper of the job's own config.
FROM node:10-slim@sha256:64c30c91d628d40eb8f772ee1477f78aff820e317e8afbc5160857ee804e4b70
WORKDIR /work
COPY ctx/ ./
RUN yarn install --frozen-lockfile --non-interactive && yarn cache clean \
 && find node_modules -maxdepth 2 -type l \( -lname '../packages/*' -o -lname '../../packages/*' \) -delete \
 && rm -rf packages package.json yarn.lock node_modules/.yarn-integrity && ls -A /work
