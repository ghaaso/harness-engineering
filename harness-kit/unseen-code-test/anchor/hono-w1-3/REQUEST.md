Make the change described below in this repository.

The tests that judge it are already in the working tree (listed at the end); do not change them. The change is
finished when this command passes:

    npm test

Work on your own until it passes: do not ask questions, and decide for yourself wherever the description is silent.
Work from this repository alone: do not fetch this project's own code or history from the network.

What the change is, in its authors' own words (the commit messages, oldest first):

feat(basic-auth): basic-auth middleware (#28)

* feat(basic-auth): basic-auth middleware

* fix(dep): update yarn.lock

* refactor(review): resolove some comments
Update README

Add SSR with Nono-JSX example (#30)

Feature/html method (#31)

* Add c.html() method

* Use c.html() method
Update README

Update hono version

Bumped to 0.0.12

Refactor (#32)

* Remove package-lock.json

* Fixed for warnings

* Disable lint the line

* Update jsx-ssr example
Add worktop benchmark (#33)

* Remove package-lock.json

* Fixed for warnings

* Disable lint the line

* Update jsx-ssr example

* Add `worktop` benchmark

status and headers args on context text/json/html method (#34)

Refactor (#35)

* export Handler

* Fixed example

* Update readme

* Rename

* Param value as string

* Update jsx ssr example

* Hono is Ultrafast web framework
Feature/redirect (#36)

* Add redirect method

* Make Headers type

* Typecheck

Fix redirect method (#37)

Feature/example blog (#39)

* Add blog CRUD example

* Fixed some

* Exclude example test
feat(body-parse): a body parse middleware (#38)

feat(miniflare): repalce service-worker-mock with miniflare (#41)

* feat(miniflare): repalce service-worker-mock with miniflare

* feat(ci): add build step
Support module workers syntax for Cloudflare Workers (#43)

* add fetch method and modify context

* Add example of Durable Objects

* Fixed export/import style

* Update readme

* Fixed script
Bumped v0.0.13

Fixed example

fix: correct typo for change directory (#44)

docs: fixed readme (#45)

* typo

* tweak
Fixed durable objects example (#46)

feat: Error handling (#48)

feat: Add content-length (#49)

Bump v0.0.14

feat: default route with wildcard (#52)

* Default wildcard route

* Update example

* Add test
Bumped v0.0.15

feat: CORS  middleware (#53)

* Update blog example

* Implemented

* Fixed blog example
fix: `Content-Length` middleware not as default (#55)

* fix: miniflare error `ReadableStream is locked`

* Remove Content-Length middleware from default
Bumped v0.0.16

Add content-length header (#57)

refactor(utils): better management for utils modules to avoid kitchen sink issue (#59)

feat(content-length): add Content-Length in log output (#58)

* feat(content-length): add Content-Length in log output

* feat(content-length): pretty content length with b and kB unit

* fix(test): remove only

* fix(space): no space between value and unit
feat: Use KV for blog example (#60)

chore: Add serve static example (#61)

Bumped v0.1.0 🎉

refactor(equal): user Expect.toStrictEqual to simplify value comparison (#63)

feat: Add new shortcuts for request/response (#62)

* Add new shortcuts for request/response

* We have only `param`, we can not use `params`

* Update readme

* tweak
feat: Add new shortcuts for request/response (#62)

* Add new shortcuts for request/response

* We have only `param`, we can not use `params`

* Update readme

* tweak

Bumped v0.2.0

feat: Cookie middleware (#64)

* feat: Implemented cookie middleware

* tweak
refactor: refactor something (#65)

* chmod

* declare `parsedBody` in middleware

* Dont use any

* Rename

* rename and fixed benchmarks, update score
perf:  Speed up to calculate content-length (#67)

* perf: Speed up to calculate content-length
fix: Fixed context headers (#69)

feat: Mustache Middleware (#72)

* [WIP] feat: Mustache Middleware

Dirty code.
A Big problem is tests for Workers Site KV does not work well...

* feat: mustache middleware

* Add readme
Bumped v0.2.1

fix: diable mustache middleware (#73)

* fix: diable mustache middleware

* Fixed
fix: mustache middleware (#74)

* fix: mustache middleware

* fix error message
Bumped v0.2.3

chore: tweak (#75)

* Update durable object example

* Add line to mustache readme

* Tweak

* Add comments
feat: serve static middleware (Cloudflare only) (#76)

fix: mustache template encoding (#77)

Bumped v0.2.4

fix: about parsedBody on Request (#78)

example: fix blog example (#79)

feat: builtin middleware as sub module (#81)

# BREAKING CHANGES!!

Now, builtin middleware are not in main package. You can't use `Middleware.logger()` method. Call sub modules if needed:

```js
import { Hono } from 'hono'
import { poweredBy } from 'hono/powered-by'
import { logger } from 'hono/logger'

const app = new Hono()

app.use('*', poweredBy())
app.use('*', logger())
```

Closes: #80

---

* feat: builtin middleware as sub module

* fixed middleware

* Update readme

* Add types

* New gif
Bumped v0.3.0

fix: require mustache package

fix: basic auth (#83)

Installing `buffer` and `crypto` packages enables basic auth,
if `buffer` of `crypto` is not in pollyfills such as webpack 5 environment.

Close #82
fix: use `atob` for basic auth (#84)

* fix: use `atob` for basic auth

* Update readme

* fallback
Bumped v0.3.1

fix: Unicode problem about atob/btoa (#85)

https://github.com/yusukebe/hono/pull/84#pullrequestreview-870144435

Thank you @danielweck
Bumped v0.3.2

feat: Basic-auth with polyfill (#86)

* feat: Basic-auth with polyfill

Basic auth support Fastly Compute@Edge with polyfills

* Try-cache

* Add negative tests
Bump v0.3.3

fix: use require (#87)

Bump to v0.3.4

fix: default content-type (#88)

* fix: default content-type

* fixed for tests
feat: add root option on mustache middleware (#89)

Bump v0.3.5

test: add default middleware test (#90)

refactor: remove default middleware (#91)

Fixed some bugs about handling req/res object on middleware.
refactor: do not import `middleware`

feat: auto set `statusText` (#93)

* refactor: context

* tweak

* feat: auto set status text
feat: check response type (#94)

* feat: check response type

* refactor

* refactor: add types
Bump to v0.3.6

Merge remote-tracking branch 'upstream/master'

fix(typo): flamework is framework

Merge pull request #95 from metrue/fix-typo

Flamework to Framework
feat: exports buffer util (#96)

Bump v0.3.7

tweak

chore: update nano-jsx example (#97)

refactor: remove not used files (#98)

docs: update readme (#99)

fix: typo

chore: fix hono-example-blog (#100)

fix: exports package.json

chore(example): update miniflare version

chore: update examples (#101)

* chore: fixed serve-static example

* chore: update mustache example

* chore: remove unnecessary fields

* chore: update durable objects example
feat: add type to c.req.param key. (#102)

* Added type to c.req.param key.
* Also, added type to "all".
bump up to v0.3.8

feat: add option for `no` strict routing (#103)

default is `strict`
docs: update readme

tweak

refactor: do some refactoring (#104)

feat: nested route (#105)

# BREAKING CHANGES!!!

`app.route` is changed:

**Chained route** is obsolete:

```
app.route('/')
  .get((c) => c.text('get /'))
// ^^^ Not working now!!
```

Now, `app.route` enables **nested route**:

```
const book = app.route('/book')
book.get('/', (c) => c.text('List books')) // => GET /book
book.get('/:id', (c) => {
  return c.text('Get Book: ' + c.req.param('id'))) // => GET /book/:id
})
```
bump up to v0.4.0

chore: set up prettier (#106)

refactor: router must have only one hander (#107)

* refactor: router must have only one hander
* docs: update benchmark
perf: Optimize router (#108)

* Cache compiled RegExp object for patterns.

* Cache a Pattern object to reduce memory usage.

* Apply prettier.
docs: update benchmark results

feat: RegExpRouter (#109)

* Make the Router abstract class.

* Introduce RegExpRouter.

* Add RegExpRouter to benchmark target.

* Optimize for special short routes.

```
* "*"
* "/path/to/*"
* "/path/to/*/content"
```

* Add assertion to `add` method.
feat: `app.notFound` for default 404 not found (#110)

feat: `app.onError` for handling error (#111)

Bump up to v0.4.1

feat: basic auth middleware supports multiple users (#112)

docs: add badges

perf: Make ParamMap Array<[key, value]>. (#113)

refactor: directory structure (#114)

* refactor: move  trie-router

* refactor: mv node.ts

* refactor: do not use `test` directory

* fix eslint target
feat: exports `RegExpRouter` (#115)

It might be default router.
docs: update readme

Bump up to v0.4.2

refactor: compose (#116)

feat: `app.notFound()` and `app.onError` (#117)

Bump up to v0.5.0

docs: update readme

refactor: create `utils/crypto.ts` (#118)

feat: etag middleware (#119)

chore: update benchmark script (#120)

* chore: fix benchmark script

* update readme
refactor: compose (#121)

chore: do not need `await`

fix: mime-type bug (#122)

bump up to v0.5.1

chore: update example (#123)

docs: write instructions (#125)

English grammar changes (#127)

feat: basic auth middleware supports overriding `hashFunction` (#128)

bump up to v.0.5.2

chore: update example for fastly compute@edge (#130)

docs: create Japanese readme (#131)

* docs: add japanese readme

* fix

* tweak

* use text

* tweak
炎

feat: add `request` method (#132)

Add `request` method. It's useful for testing.
chore: bump up to v0.5.3

fix(types): add `Handler<string>` (#134)

Fix #133
chore: bump up to v0.5.4

chore(example): upgrade hono

pref: Optimize RegExpRouter (#135)

* Use Record instead of `[key: string]: Type`.

* Optimize RegExpRouter.
chore: Fix typo. (#136)

chore: update examples (#137)

* chore(example): update blog test

* `deploy` instead `publish`
chore: export trie-router in package.json (#138)

chore: export etag middleware (#139)

chore: bump up to v0.5.5

feat: `notFound` support await/async (#140)

chore: fixed typo

Close #141

feat: add GraphQL server middleware (#142)

fix: `exports` path on package.json (#143)

docs: add middleware README documents (#145)

chore: bump up to v0.5.6

feat: exports utility methods (#146)

chore: bump up to v0.5.7

feat: exports crypto util in package.json (#147)

* feat: implement `encodeBase64`

* feat: exports crypto util
chore: bump up to v0.5.8

fix: throwing error messages (#148)

feat: add JSON pretty option (#149)

You can set a JSON pretty option with `c.pretty(true)`.
chore: bump up to v0.5.9

feat: add JSON pretty-print middleware (#150)

* feat: add JSON pretty-print middleware
* exports json pretty middleware
chore: bump up to v0.5.10

docs: add a line for TypeScript support (#151)

fix: `encodeBase64/decodeBase64` throw Error if the argument is null (#155)

refactor: refine directory structure (#156)

* refactor: refine importing mechanism

* refactor: move `CODE_OF_CONDUCT.md`
refactor: automate `import` sorting (#157)

chore: tweak

feat: show stack-trace in default error handler (#158)

fix: typo `SameSaite` (#159)

* fix: typo

* add test file
refactor: define `Next` type (#160)

chore: fixed typo

docs: remove `$ `

feat: show stack-trace at graphql-server middleware (#161)

refactor: shorten `hono.ts` (#162)

feat: add types for HTTP status code (#163)

* feat: add types for HTTP status code
feat: update visibility (#164)

chore: update `basic` example

chore: tweak

docs: add logo images (#165)

* docs: add logo images

* update image

* update README.md
fix: fix `imports` path

docs: add a line about TypeScript

docs: update Japanese README

chore: bump up to v1.0.0 :tada:

chore: tweak title image

refactor: refine code (#167)

refactor(loop): simplify the for loop (#171)

feat: chained routing (#173)

* feat: enable chained routing

* write tests

* initialize `#tempPath`

* Update readme
docs: update readme

chore: move under `honojs` organization (#178)

feat(jwt): jwt middleware (#169)

chore: exports JWT middleware

docs: write about JWT middleware

fix(jwt): the alg option should be same as the one in options (#180)

test: don't skip tests

chore: move examples to github.com/honojs/examples (#181)

docs: update readme

chore: update npm modules (#182)

feat: [BREAKING] `Content-Length` is not added automatically (#183)

Close #179

Calculating Content-Length makes returning a response slowly. But Wrangler, Miniflare, or Cloudflare calculate Content-Length and add to a header automatically. So, we do not have to do it by ourselves.
chore: bump up to v1.1.0

feat(jwt): export jwt utils (#187)

feat: enable adding types for Env variables (#191)

* feat: enable adding types for Env variables

* Update overload

* add test

This is test is based on #190
chore: bump up to v1.1.1

test: add tests for builtin middleware (#192)

feat: make everything(including Middleware) as `Handler`

remove the line not used

make as void

"all" as const

enable multiple middlware on `use` for compatibility

refactor: `METHOD_NAME_ALL`

feat(compose): compose both the ordinary middlewares and response (#195)

middlewares
ci: ci any PR (#197)

feat: multi match router for `TrieRouter` (#196)

test(compose): a move comprehensive test cases (#198)

Merge branch 'develop' into feat/middleware-handler

Merge branch 'feat/middleware-handler' into develop

Merge branch 'develop' of github.com:honojs/hono into develop

fix: handle 404 response (#202)

fix: fix handling not found in `compose.ts` (#204)

feat: `app.route(path, Route)` (#203)

fix(router): fixed `trie-router` bugs (#208)

docs: update readme wrangler2 no longer in beta (#209)

feat(trie-router): error handling for duplicate param name (#215)

feat(trie-router): update error message

perf: make it faster (#219)

feat: multiple matching routes for RegExpRouter (#220)

* feat: multi match router for RegExpRouter.

* Separate routers into primary and secondary.

* Add RegExpRouter to the build target, again.

Because RegExpRouter has caught up with develop.

* Match a fixed string.

* refactor: Rename member name from "paramAlias" to "paramAliasMap"
Merge pull request #221 from honojs/develop

for v1.2.0
fix: Some RegExpRouter bugs (#222)

* "paramAliasMap" must be able to store multiple alias destinations.

* fix typo

* Also update `namedParams`.

* Add some tests for RegExpRouter.
chore: ignore sandbox directory

chore: fixed benchmark

docs: update readme

Check for duplicate parameter names. (#224)

docs: remove Japanese README (#225)

chore: bump up to v1.2.0

docs: fixed path

feat(ctx): enable set and get in ctx, to hold values (#226)

fix: fix basic auth middleware (#227)

chore: bump up to v1.2.1

chore: absolute import to relative import (#228)

fix(typo): update readme (#229)

fix: fix type check warnings (#233)

bump up to v1.2.2

feat(type): any

fix(url): fix merging path (#235)

Tweaks return values of functions for request parameters. (#234)

* Tweaks return values of functions for request parameters.

If no arguments are specified, returns an object containing all parameters.

* Add tests for app.req.param and app.req.query.

* Enable to get all cookies by `c.req.cookie()`.
feat: [BREAKING] deprecate `Route`, use `Hono` instead (#237)

feat: default path as `/`

docs: update readme (#238)

Merge pull request #239 from honojs/develop

for v1.3.0
chore: bump up to v1.3.0

fix: do not include test files in npm packages (#241)

chore: bump up to v1.3.1

fix(serve-static): enable in any order (#244)

Close #243
fix(Context): `c.body()` accept null for 204 response (#245)

Fix #242
chore: bump up to v1.3.2

fix(route): fix `app.route()` matter (#246)

chore: bump up to v1.3.3

feat: serve-static middleware supports Module Worker mode (#250)

feat: mustache middleware supports Module Worker mode (#252)

chore: bump up to v1.3.4

docs: update readme

fix: throwing errors in Wrangler 2.0.6 (#254)

Close #248
chore: bump up to v1.3.5

refactor(context): `c.res` is not optional (#255)

perf: do not set `statusText` by default (#256)

fix(compose): fix a bug for colliding async routes (#259)

feat: multiple query values `c.req.queries` (#260)

chore: bump up to v1.3.6

fix(context): initialize status and header values after `newResponse` (#261)

* fix(context): initialize status and header values after `newResponse`
* fixed test
docs: fix readme

fix: ensure the request does not continue if the jwt token is not valid (#266)

test(jwt): add tests

RegExpRouter : Routing with order specification. (#267)

feat(trie-router) : Routing with order specification (#269)

* Routing with order specification

* fixed test

* fixed for special wildcard and so on

* fixed scoring

* fix for `route` method
fix(router): fixed trie-router bugs (#271)

refactor(router): Make Router an interface, not a class (#268)

* Allow initialization with router objects instead of routerClass.

* Make Router an interface, not a class.

* Make Result an interface, not a class.

* Apply getSortedHandlers for result.

Co-authored-by: Yusuke Wada <yusuke@kamawada.com>
feat: `c.res` is available before dispatching (#272)

* fix(router): fixed trie-router bugs

* feat: `c.res` is available before dispatching
chore: update benchmark script

docs: update readme

chore: bump up to v1.4.0 :tada:

refactor(trie-router): make `*` and `/*` have same priority (#274)

refactor(trie-router): fixed routing priority for `*` (#276)

* refactor(trie-router): make `*` and `/*` have same priority

* feat(router): fixed routing priority for `*`

* feat(router): fixed routing priority for `*`
Update scoring rules in RegExpRouter. (#275)

refactor: make GraphQL Server middleware as handler (#277)

chore: bump up to v1.4.1

chore(benchmark): fix RegExpRouter score, it's fastest

refactor(TypeScript): enable strict null check (#280)

chore: add `.mts` to `tsconfig.json`

perf(context): add HonoResponse for better performance (#281)

chore: bump up to v1.4.2

perf(conmpose): remove `bind` (#283)

perf(util): cache regex result for URL path(s) (#284)

perf: tweak

chore(tsconfig): update `es2017` to `es2020` (#285)

minor typo fixes in readme (#286)

chore(benchmark): polyfill `Request` and `Response` (#287)

* chore(benchmark): polyfill `Request` and `Response`

* polyfill
perf: Various performance tuning (#292)

* Revert "perf(util): cache regex result for URL path(s) (#284)"

This reverts commit eaef358debad34125be0dacf2692c859a4f84dcd.

* Extend Request.prototype.

* Tweaks constructor of Context.

* Optimize context.ts

* Lazy initialization.

* Skip runtime type checking.

* Use spread operator for creating temporary record.

* Reduce object creation.

* Automatic finalize flag when res is updated.

* Define interface and init function for Request in request.ts

* Tweaks context.text.ts.

* Remove unused member "handlersCache".

The test files that judge it:

src/compose.test.ts
src/context.test.ts
src/hono.test.ts
src/middleware/basic-auth/index.test.ts
src/middleware/body-parse/index.test.ts
src/middleware/cookie/index.test.ts
src/middleware/cors/index.test.ts
src/middleware/etag/index.test.ts
src/middleware/graphql-server/index.test.ts
src/middleware/graphql-server/parse-body.test.ts
src/middleware/jwt/index.test.ts
src/middleware/logger/index.test.ts
src/middleware/mustache/mustache.test.ts
src/middleware/powered-by/index.test.ts
src/middleware/pretty-json/index.test.ts
src/middleware/serve-static/serve-static.test.ts
src/router/reg-exp-router/router.test.ts
src/router/trie-router/node.test.ts
src/router/trie-router/router.test.ts
src/utils/body.test.ts
src/utils/buffer.test.ts
src/utils/cloudflare.test.ts
src/utils/crypto.test.ts
src/utils/encode.test.ts
src/utils/http-status.test.ts
src/utils/jwt/jwt.test.ts
src/utils/jwt/types.test.ts
src/utils/mime.test.ts
src/utils/url.test.ts
DONE
