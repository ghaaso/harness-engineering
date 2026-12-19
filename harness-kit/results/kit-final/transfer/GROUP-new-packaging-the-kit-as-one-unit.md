# Group new: packaging the kit as one unit

2 blocks, from: S4a

### S4a-41. The kit as one installable unit: its components, its names, how each merges, where its files and data live
- From: `ACC-P42`: P42-35 (`E\plugins_components.md`:9-56), P42-36 (:58-76, 211-282), P42-38 (:90-108, 320-366), P42-39
  (:180-191, 368-426), P42-42 (:166-171, 461-474), P42-45 (:561-604), P42-46 (:606-639), P42-47
  (`E\plugins_create.md`:9-35, 55-77, 131-158), P42-48 (:160-221), P42-49 (:223-249), P42-52 (:287-375), P42-62
  (`E\plugins_manifest-reference.md`:118-128, 164-185), P42-65 (:217-317, 410-420), P42-68 (:392-408), P42-69 (:422-549),
  P42-70 (:551-608), P42-72 (:610-662). `ACC-P43`: P43-16 (`E\plugins_mods_create.md`:358-369), P43-45
  (`E\plugins_mods_reference.md`:11-37), P43-58 (`E\plugins_overview.md`:9-63), P43-60 (:77-85).
- In the field: "A plugin is a directory of skills, agents, hooks, and MCP servers, plus a `plugin.json` ... Claude
  Code loads the directory as one unit" (P42-47, P43-58). Each component has a default folder; the manifest is
  optional and needs only a name (P42-35, P42-72). Every skill and agent carries the plugin's name as a prefix, "so
  two plugins can each provide a `hello` skill without colliding" (P42-47, P42-62). "Claude Code doesn't load a
  `CLAUDE.md` at the plugin root ... To include instructions in a plugin, write them as a skill" (P42-36). A
  manifest key replaces its default folder (`commands`, `agents`), adds to it (`skills`) or merges with it (`hooks`,
  the servers; "A server name declared later replaces an earlier one") (P42-65). Paths are relative, inside the
  root and existing, or the component "doesn't load" (P42-68). The install folder "changes when the plugin
  updates"; a data folder "survives updates"; neither variable is "present in the environment of commands Claude
  runs through the Bash tool" (P42-46, P42-70). Values the unit needs from its user are declared; secret ones are
  kept out of the settings file; a field that a shell would parse again rejects them (P42-45, P42-69). It loads for
  one session by a flag, or in every session from the personal skills folder (P42-48, P42-49), and is usable only
  when present in settings, on disk and in the session (P43-60). While a `.claude/` set-up and its plugin copy both
  exist, a hook in both "runs twice each time its event fires" (P42-52). It can hold servers and executables
  (P42-39, P42-42) and a mod's module (P43-45); it reaches a few people as a folder or an archive and a team
  through a marketplace of its own (P43-16); its hooks register at load (P42-38) [all account].
- In the kit: the kit is to be general and to run for a second person on a second machine [record: CLAUDE.md,
  `harness-kit/README.md`]. This is the platform's unit of installation.
- Law carried: the unit can hold gates (hooks, a mod), definitions of workers (agents), text opened on demand
  (skills), scripts that decide (workflows) and tools (servers, executables). It cannot hold always-loaded text for
  the project (no instruction file), and its agents cannot hold hooks, a permission mode or servers of their own
  (S4a-8). Its place on disk is not fixed: two variables name it, and state goes to the data folder (S4a-11).
- Condition carried: the per-worker gates of a packaged kit sit in the unit's one hooks file and tell the workers
  apart by type (S4a-40).
- Size carried: none.
- Group: new: packaging the kit as one unit.
- Competes with, depends on: the set-up kept in the repository's own `.claude/` folder, the present form [record];
  S4a-42.
- Opened: account only.

### S4a-42. Versions and provenance of the unit: pins, ranges, digests, and what an update or a removal leaves
- From: `ACC-P42`: P42-53 (`E\plugins_dependencies.md`:9, 23-54), P42-55 (:85-115), P42-56 (:117-135), P42-57 (:137-167),
  P42-58 (:169-185), P42-59 (:187-222), P42-63 (`E\plugins_manifest-reference.md`:124-160, 191-203), P42-64 (:187-211).
  `ACC-P43`: P43-14 (`E\plugins_mods_create.md`:264-278), P43-64 (`E\plugins_security.md`:46-79, 115-136), P43-65
  (:107-113).
- In the field: a set `version` "pins the plugin to that version until you change it" (P42-64). "Without a version
  constraint, your plugin accepts any new release of a dependency. If that release renames an MCP tool your plugin
  calls, your plugin breaks for everyone who updates" (P42-53). A range resolves to "the highest tag that satisfies
  all of their ranges"; ranges that do not meet fail the install and leave what was there (P42-59). Releases are
  tags named for the plugin; the tagging command wants a clean tree and refuses an existing tag (P42-57). For
  sources that are not git the range is checked at load and the dependent is disabled when it is not met (P42-58);
  a local copy meets a dependency with no check of its version (P42-56); a dependency from another marketplace is
  refused unless listed (P42-55). `engines` gives the range of host versions the unit accepts, and several declared
  fields are acted on by nothing (P42-63). Where a catalog pins a plugin to a commit, "Claude Code refuses to
  install a different commit"; an archive pinned by a digest is refused when the digest differs (P43-64). After a
  removal, open sessions "still run the plugin" and cached files stay "for 14 days" (P43-65). Type declarations are
  written for the version that runs (P43-14) [all account].
- In the kit: group 6, point 6 (keys made from content), applied to the kit's own parts; and the condition that a
  result on one machine can be had again on another.
- Law carried: a unit is the same on two machines only when it is pinned by content (a commit, a digest). A name or
  a range is not such a pin: "the highest that satisfies" changes with time. The host moves too: many rules in this
  file hold from a version floor (list (b)); `engines` is where a unit states the host versions it was made for.
- Condition carried: which host version runs here was not looked at.
- Size carried: 14 days; a commit suffix of 12 characters on a resolved version.
- Group: new: packaging the kit as one unit.
- Competes with, depends on: S4a-41.
- Opened: account only.

