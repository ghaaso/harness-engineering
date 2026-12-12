# probe-fix (step 1.3): done

register.mjs lines 64 and 70 now call `$.session.id()` and `$.session.version()` (reference.md lists both as methods; the validator wants every `$` use called). Line 70 had the same fault and would have been flagged next. Behaviour unchanged.

Checks: `plugin validate` shows no errors under "Validating hooks" and ends "Validation passed". `node --check` passes. kit.test.mjs passes 4 of 4.

Update: the app says the plugin "is read from its folder ... edits take effect at the next session start". The stale copy in the cache is not read. No other file changed; no session started.
