# tr-U16 hand-back: the start cache in the built program

**Cause (measured before any change).** Every build kept its read cache in one file per home, `read-cache.bin`
(`reader/src/cache.rs:58` `cache_file_of`, used at `server/src/app.rs:417`). A file written by another build is
thrown away (`cache.rs:170`, `:241`; key `build_key`, `cache.rs:271`). The owner's program on port 7461 is the tr-U12
build (format 3). It writes that file after its whole reads (`live.rs:280`), so tr-U15's start found the owner's file
and read the whole store again. Measured on the built release server, port 7464, linked homes, nothing written to a store:
- fixture, own cache file: 2.91 GB, then 0.18 GB, 0 bytes parsed;
- real store, own file: 6.17 GB, then 0.25 GB;
- real store, the owner's file put in place: "another build", 6.23 GB, as tr-U15 found.

**Repair.** Commit f3a831e7, landed 10:10 UTC: each build now keeps its own `read-cache-<build>.bin`. A save deletes other builds' files beyond the four newest (lanes 1 to 4).
Built after the repair, real store, the owner's file written between the two starts: second start read 0.25 GB, against 6.23 GB before.

**Tests.** New test `restart.rs`: two starts of the built server with another build started between them. Before the repair the second start parsed 4,150 bytes again; after, 0. Also a new unit test of which cache files are kept.
fmt and clippy pass; reader and server tests: 294 pass, 0 fail.

**Open.** The second start still takes 13 to 19 s with about 0.1 MB parsed. The time goes in the four batched read steps (the last one alone takes 6 to 9 s). This is not the cache: a separate cause, not repaired.

**Tokens:** 4.59 M.
