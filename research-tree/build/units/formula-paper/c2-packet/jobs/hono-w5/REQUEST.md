Make the change described below in this repository.

The tests that judge it are already in the working tree (listed at the end); do not change them. The change is
finished when this command passes:

    npm test

Work on your own until it passes: do not ask questions, and decide for yourself wherever the description is silent.
Work from this repository alone: do not fetch this project's own code or history from the network.

What the change is, in its authors' own words (the commit messages, oldest first):

chore: install np

chore: fixed `package.json`

v1.6.0-0

chore: add benchmark scripts for deno (#337)

docs: write about Deno

docs(readme): update readme in `deno_dist`

v1.6.0

docs(readme): update

docs(readme): add badge for denoland

chore: rm `*.ts.test` from deno_dist (#338)

feat: add `serve-static` middlware for deno (#339)

* feat: add `serve-static` middlware for deno

* make `getFilePath` into utils

* ignore deno ts files
chore: update deno_dist files

v1.6.1

refactor(deno): [BREAKING] obsolete `app.fire()` (#343)

v1.6.2

chore(benchmark): support for new version

refactor: use arrow func for `app.fetch` (#348)

feat(deno): export everythings from middlewares (#349)

docs: update readme

docs: i forgot `return`

v1.6.3

refactor(context): do not use exported `Env` (#352)

* refactor(context): do not use exported `Env`

* do not export env
chore: denoify

chore(deno): do not export `Env`

v1.6.4

chore: add keywords to `package.json`

Skip closing tag if it is an empty element (#378)

* skip closing tag if it is an empty element

* Format code

* Empty elements are closed by '/>'
chore(deno): denoify

feat: [WIP] new structure for support Deno and third-party middleware

[skip ci]

refactor: make `cookie` into Context/Request

fix: exclude `src/middleware.ts`

chore: denoify

docs: update readme

feat(request): add `parseBody()` method. body-parse middleware is obsolete (#363)

Close #362
refactor: denoify

test: add tests for Deno (#365)

Close #351
[BREAKING] feat: remove "graphql-server" middleware, will be obsolete (#366)

It might be *third-party middleware*.

Close #357
ci: setup CI for Deno (#367)

Close #364
feat(bun): add "serve-static" middleware (#370)

Close ##369 #368
test(deno): add test for jwt middleware (#375)

chore: denoify ignore

ci: add CI for Bun (#376)

* ci: add CI for Bun

Close #371

* fixed command
feat(bun): support `basic-auth` middleware (#387)

For supporting Basic Auth middleware for Bun, do not check types.
feat: Add compress middleware (#386)

* Add compress middleware

* Format code

* Update order of executions

* Add test

* Remove version check

* Remove node:stream/web

* Update dependency

* Remove version check
refactor(bun): throw error when use `jwt` middleware (#388)

`jwt` middleware is not supported Bun, yet.

Close #381
chore(prettier): remove `markdown-nocjsp` parser

Close #377

chore(deno): denoify

docs: update readme and create migration guide (#389)

Merge pull request #390 from honojs/next

update to v2.0.0
docs(deno): update README

v2.0.0

Add compress middleware (#392)

chore(deno): denoify

chore: fix typo in error class name (#393)

* chore: fix type in error class name

* chore: update usages in other places
refactor: the log middleware and its tests (#394)

* refactor: the log middleware and its tests

* fix: the time function in log middleware
fix(compress): add type for enconding name (#396)

refactor: remove useless `async` for a better performance on Bun (#397)

* fix(compress): add type for enconding name

* refactor: remove useless `async` for a better performance on Bun
test(bun): use `bun:test` (#398)

refactor(context): executionCtx always returns ExecutionContext. (#399)

chore(deno): denoify

refactor(deno): fix a definition of `FetchEvent`

chore(deno): rewrite `mod.ts` in `src`

v2.0.1

fix: Pass path along in the serve-static middleware when using cloudflare module worker (#400)

fix(logger): specify `console.log` for default print fn (#401)

refactor: Update context.ts (#402)

Allow typecast in context.get(), e.g.

```ts
const user = context.get<User>('user');
```
chore: add conf file to categorize the PRs on release note (#404)

Inspired by
https://github.com/r7kamura/github-label-presets
docs: rename `master` to `main` and remove README from middlewre directories (#405)

* chore: add conf file to categorize the PRs on release note

Inspired by
https://github.com/r7kamura/github-label-presets

* docs: rename `master` to `main` and remove README from middlewre directories

If you want read the document about the middleware,
please refer to the website <https://honojs.dev/>
chore(deno): denoify

v2.0.2

fix(package.json): export compress middleware (#409)

chore(package.json): remove mustache

It's not needed.

chore(ci): fix branch name

docs: make a contribution guide (#415)

* docs: make a contribution guide

* update

* update readme
feat(middleware): implement Cache Middleware (#417)

* feat(middleware): implement Cache Middleware

* denoify

* do not export Cache middleware for Deno.
chore(pacakge.json): don't export cookie middleware

fix(trie-router): fix the rule for capturing named parameter (#419)

Close #418
chore: remove `@types/mustache`

It's not needed

feat(jsx): support `jsxImportSource` (#420)

* feat(jsx): support `jsxImportSource`

Support `jsxImportSource`.
You can use this option on Bun and Deno (Wrangler does not support it).
if you write tsconfig as below, JSX middleware will be enabled without `import { jsx } from 'hono/jsx'`.

```json
{
  "compilerOptions": {
    "jsx": "react-jsx",
    "jsxFragmentFactory": "Fragment",
    "jsxImportSource": "hono/jsx"
  }
}
```

* fix export path
v2.0.3

fix(package.json): fix path for exporting `jsx/jsx-runtime` types (#421)

v2.0.4

fix(jsx/bun): do not escape children (#422)

For JSX middleware on Bun.
Fix bug that JSX `children` will force escaped.
v2.0.5

chore(git): ignore `bun.lockb`

fix(jsx): Fix for JSX checked and selected props (#430)

* Fix for JSX checked and selected props

* Adds more Boolean Prop Keys
feat(context): Introduce ContextVariableMap. (#429)

* feat(context): Introduce ContextVariableMap.

* Add a type definition using ContextVariableMap to ctx.set as well.
fix(`parseBody`): return blank object when JSON body is nothing (#433)

Fix #428
perf(jsx): Performance Tuning for JSX (#435)

* perf(jsx): Add benchmark scripts for JSX.

* perf(jsx): If included in emptyTag, return early.

* perf(jsx): Process props according to type.

* perf(jsx): Compare with React, Nano and Preact.
chore: denoify

v2.0.6

feat(jwt): enable token in cookie (#441)

perf(jsx): JSX performance improvement (#444)

* perf(jsx): Update benchmark for JSX.

* perf(utils/html): Improve `escape` performance.

Improved `escape` performance with reference to the react-dom implementation.

* refactor(utils/html): Subdivide HtmlEscapedString

* perf(jsx): Rewrite JSX with new `escapeToBuffer` and `JSXNode`.

* refactor(jsx): A function `jsx` returns `JSXNode` now.

* perf(html): Rewrite html middleware with new `escapeToBuffer`.

* Update tests for JSX.

* Update tests for utils/html.
refactor(jsx): Support all the boolean attributes. (#446)

refactor: make `parsedBody` type as `Body` (#448)

refactor(`utils/html`): rename `Buffer` to `StringBuffer` (#449)

The test files that judge it:

bun_test/index.test.tsx
deno_dist/middleware/jsx/index.test.tsx
deno_test/hono.test.ts
deno_test/middleware.test.tsx
src/compose.test.ts
src/context.test.ts
src/hono.test.ts
src/middleware/cache/index.test.ts
src/middleware/compress/index.test.ts
src/middleware/jsx/index.test.tsx
src/middleware/jwt/index.test.ts
src/middleware/logger/index.test.ts
src/router/trie-router/node.test.ts
src/router/trie-router/router.test.ts
src/utils/body.test.ts
src/utils/cloudflare.test.ts
src/utils/cookie.test.ts
src/utils/filepath.test.ts
src/utils/html.test.ts
src/utils/jwt/jwt.test.ts
