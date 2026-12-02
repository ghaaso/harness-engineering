# mb-GRAM notes (2026-12-02)

## Fetched (one plain fetch each, curl, generic client name, no project data; kept in C:/research-runs/model2/grammars, outside git)
Release v1.28.0 of tree-sitter-language-pack, github.com/xberg-io:
- parsers.json: 29,981 bytes, sha256 4a3dd08e2c47b92036de4d4aee2a5bf990faa9ccbcbfadded6f869b074c524b1
- parsers-linux-x86_64.tar.zst: 23,733,146 bytes, sha256 d3a8d86f8fdda5febf434ee2f0496d64c3052fea58b055f64b8cd2d901ff5757
  = the manifest's linux-x86_64 entry (size and sha256 both equal, checked before unpacking; checked again in the build).
No stall, no byte ranges needed. Nothing else fetched.

## Built
- research-tree/build/model2/grammars/grammars.lock (the two files, sha256 + size) and grammars/Dockerfile.
- d2-embed-gpu:5 = d2-embed-gpu:4 + the archive, `docker build --network none` (exit 0; log BUILD-LOG.txt). The build step re-checks size and sha256 against the lock, unpacks with python backports.zstd (no zstd binary in the image) into /opt/ts-pack/tree-sitter-language-pack/v1.28.0/libs, copies parsers.json beside it as manifest.json, sets ENV TREE_SITTER_LANGUAGE_PACK_CACHE_DIR=/opt/ts-pack. (Default cache would be $HOME/.cache, HOME=/tmp: not stable.) d2-embed-gpu:4 untouched (id b26151212552).
- Archive after unpacking: 372 members (one is '.'), 371 parser .so files, 532,090,912 bytes; 371 = the manifest's languages. Pack finds the manifest offline with no URL setting.
- tests/gram/test_grammar_lock.py, test_parsers_offline.py. Nothing under filefind/ or any other unit's path touched.

## Tests (network off, as printed)
- test_grammar_lock: `6 passed in 0.62s`
- test_parsers_offline: `17 passed in 0.55s` (14 languages: python javascript typescript tsx go rust java c cpp c_sharp ruby php kotlin swift, each a short valid file with no ERROR root; all 371 manifest languages checked; broken-file check).
- Shown failing once with the cache absent (-e TREE_SITTER_LANGUAGE_PACK_CACHE_DIR=/nonexistent): `17 failed in 0.97s` (download attempted, no network: DownloadError).

## Not read (as the row says)
Upstream grammars' own licences; the archive's member list beyond count, total bytes and the names checked.

## Handed back
- The language `norg` (one of 371) does not load: its .so needs GLIBCXX_3.4.32, the image's libstdc++ is older (`dlopen failed`). The other 370 load. Fixing needs a newer system library (an install: not allowed here). The test pins this exact gap (`KNOWN_UNLOADABLE = {"norg"}`), so the row's "every language its manifest lists" is met for 370 of 371. Whether norg matters (it is a note-taking grammar, not a code language) is not mine to decide.
- Which further languages the span parser covers: not decided (addendum to the specification).
- Manifest key for C# is `csharp`; the pack also accepts `c_sharp` (tested).

DONE
