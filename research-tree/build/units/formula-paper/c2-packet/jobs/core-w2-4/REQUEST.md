Make the change described below in this repository.

The tests that judge it are already in the working tree (listed at the end); do not change them. The change is
finished when this command passes:

    yarn test

Work on your own until it passes: do not ask questions, and decide for yourself wherever the description is silent.
Work from this repository alone: do not fetch this project's own code or history from the network.

What the change is, in its authors' own words (the commit messages, oldest first):

workflow: setup commit hooks

fix: avoid double inserting root component

workflow: improve build & dev scripts

chore: setup all packages

workflow: rename umd build to global

test: test for scheduler

chore: remove outdated TODO comments

test: wip tests for observer

workflow: fix build script formats flags

test: add dedupe test case for scheduler

test: add unobservable test case for more built-ins

workflow: adjust esm-bundler build file name

workflow: allow build as commit type

build: add vue 2.x compat package

build: simplify compiler package setup

workflow: allow wip commit type

wip: root Vue compat

test: basic 2.x compat test case

fix: beforeUpdate should not be called via onTrigger

build: add sideEffects: false flags

chore: more meta

chore: remove language service for now

chore: remove unnecessary comment

chore: comments

refactor: avoid unnecessary style normalization

test: observer collection tests

test: better collection coverage + tests for immutable

test: tests for observer computed

refactor: expose runner on computed

refactor: ensure watcher callbacks are deferred

test: 100% coverage for observer

refactor: depend on scheduler directly in core instead of injecting via createRenderer

fix: Collection iterations should yield observable values

chore: remove outdated todos

refactor: move lis into utils

feat: $refs

chore: mark todo

feat: renderError

feat: basic error handling

feat: attribute fallthrough

feat: full watch api

feat: inheritAttrs

refactor: group all extracted non-props under $props.attrs, including class and style.

fix: fix scheduler dupe invokes

feat: renderTracked & renderTriggered

wip: refactor attrs inheritance

refactor: new attrs merge strategy

test: test for attrs fallthrough

feat: dot-delimited path for watch

refactor: use regex instead of startsWith

refactor: directly use regex

feat: vnode hooks

fix: fix not saving cached computed options

refactor: use more descriptive argument name

refactor: remove unnecessary normalization

feat: applyDirective

feat: provide/inject

refactor: layout optional features

refactor: export all from optional features

feat: oldValue for directives

feat: async component

refactor: remove unnecessary functional wrapper + delay for async components

types: fix types

fix: ensure consistent behavior in dev/prod

feat: keep-alive

feat: activated/deactivated hooks

chore: masks

refactor(keep-alive): use property initializer

fix: clone vnode before mutating flags

chore: fix comment typo

feat: implement basic test renderer

test: test ops logging for test renderer

feat: serialize for test renderer

feat(renderer-test): allow specifying indent for serialization

fix(test-renderer): indent on multiple children

fix: h.* shorthands should expect correct args type

test: fragment specs

test: fix observer warning case

refactor: mount doesn't have to return el

refactor: improve fragment implementation

refactor: remove replaceChild from nodeOps

refactor: mountComponent

workflow: add size script

feat: boolean casting

feat: runtime prop validation

chore: unwrap value when validating props

chore: merge imports

refactor: remove useless argument

types: fix types

chore: export all api from vue

fix: $emit should check for raw parent data for listeners

refactor: adjust render fn signature

wip: warning

refactor: pass target instance to errorCaptured hook

chore: no longer need to wrap legacy render fn

fix: fix internal components render signature

feat: interop with object syntax in all builds

fix: nativeOn should be able to be passed down multiple times

feat: clone observable data instead of warning

feat: expose __vue__ in dev mode

refactor: revert render fn signature

fix: nativeOn test case + test nested components

types: use stricter defaults for component data and props

types: fix types

types: trim exports

refactor: types refactor

types: rename

types: simplify options types

feat: applyDirectives

refactor: use spread args

refactor: adjust arguments

refactor: tweak applyDirectives

refactor: use flat options on class

types: expose all option types

refactor: remove inheritAttrs / nativeOn, enforce explicit fallthrough

wip: warning

wip: refactor parentChain management

fix: activateComponent should insert vnode now

feat: support defining data in constructor/initialzers

chore: comments

feat: alias $attrs to $props when component has no declared props

feat: warning traces & error handling for functional render

feat: use internal warning

wip(types): improve h typing

feat: process certain attrs as properties

types: improve createElement typing

types: further tweak createElement type inference

types: basic tsx support

types: improve public component type

types: fix wrong order

refactor: tweak arguments

refactor: use more explicit names for warning context

fix: provide/inject should be resolved in parent tree

feat: improve warning component trace

wip: mixins

chore: comments, signature

feat: allow mixins to accept generics

refactor: access all options from instance.$options

refactor: option merging + extract helper functions

refactor: use shared util, remove unused regex

build: adjust types build script

build: tweak bootstrap script

refactor: proper options inheritance

fix: fix props option merging

feat: support initializers in mixins

refactor: split EventEmitter and make it optional

refactor: events -> eventEmitter

refactor: use faster key check

chore: upgrade TS

refactor: createComponentInstance needs only 1 argument

feat: warn missing render() function

test: wip tests for inheritance and mixins

fix: KeepAlive state should be non-reactive

fix: should always generate slot for non-null children

fix: watcher oldValue

feat: export all option types

test: component class inheritance

test: test for mixins

build: rename vue-compat

build: add vue package

workflow: default dev script to vue package

refactor: reduce work in options -> class conversion

perf: skip initializer extraction for options objects

refactor: rename packages

refactor: adjust props initialization/updating

build: update runtime-dom global name

feat: implement basic hooks

fix: parent chain error when root is functional

fix(scheduler): handle queueJob inside postFlushCbs

refactor: improve error logging

fix(hooks): fix effect update & cleanup

The test files that judge it:

packages/observer/__tests__/autorun.spec.ts
packages/observer/__tests__/collections/Map.spec.ts
packages/observer/__tests__/collections/Set.spec.ts
packages/observer/__tests__/collections/WeakMap.spec.ts
packages/observer/__tests__/collections/WeakSet.spec.ts
packages/observer/__tests__/computed.spec.ts
packages/observer/__tests__/immutable.spec.ts
packages/observer/__tests__/observable.spec.ts
packages/runtime-core/__tests__/attrsFallthrough.spec.ts
packages/runtime-core/__tests__/fragment.spec.ts
packages/runtime-core/__tests__/inheritance.spec.ts
packages/runtime-core/__tests__/mixins.spec.ts
packages/runtime-core/__tests__/parentChain.spec.ts
packages/runtime-test/__tests__/testRenderer.spec.ts
packages/scheduler/__tests__/scheduler.spec.ts
packages/vue-compat/__tests__/compat.spec.ts
