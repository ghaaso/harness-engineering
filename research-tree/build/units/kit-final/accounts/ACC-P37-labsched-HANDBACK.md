# Hand-back, reader P37 (job-running software of laboratories), 10 December 2026

Account: `research-tree/build/units/kit-final/accounts/ACC-P37-labsched.md`. Stopped at the window line (helper hook
window-ceiling, 249 K past 236 K); LIMIT.

## Texts read
- X-244 (A17, Pegasus reliability page): `text.txt` 12 lines, read whole; `src.html` title checked. It is a 404 "Page not
  found" page. No mechanism; 0 entries.
- X-254 (A23, Pegasus evolution 2019): `text.txt` 665 lines, read whole. Printed page 5 (sections 4.1, 4.2 and the start
  of 4.3) is missing from the plain copy and from a fresh pdftotext (page tree damaged; output byte-identical). 15
  entries (P37-1 to P37-15).
- X-257 (A25, WDL spec 1.3.0): `SPEC.master.md` 14,159 lines; read 1-12399 in order; `SPEC.main.md` 17 lines whole.
  Written: 5 entries (P37-16 to P37-20). NOT read: lines 12400-14159 (end of standard library: `length`; Input and Output
  Formats incl. overriding requirements and hints at run time; Appendices A serialization, B namespaces, scopes and
  evaluation order, C example data).

## Read but not written (entries owed, from lines already read; a successor writes them from these places)
- P37-21 static analysis vs dynamic evaluation, errors as early as possible: lines 1431, 1904, 2196-2198, 2723, 3951-3977, 4238, 5264-5305.
- P37-22 immutable values, File as snapshot, canonicalisation and validation at creation: 566-570, 1116-1236, 2053, 2885-2983.
- P37-23 outputs must exist; de-localisation, same-parent kept, links resolved (10 MB example): 5376-5700.
- P37-24 input localisation (before expressions, once per equal resource, basename/parent rules, versioning FS, read-only, localization_optional streaming): 4591-4660, 6438-6446.
- P37-25 file functions: read only where the file exists, random temp names, all-or-fail: 8867-9105, 9726, 9901.
- P37-26 one file-system context per invocation; moving evaluation must not change a path: 6986-7036.
- P37-27 requirements: minimums enforced, immediate failure if not provisionable, defaults fixed by spec (container "*", cpu 1, memory 2 GiB, disks 1 GiB, gpu/fpga false), equivalent container list: 5709-6155.
- P37-28 max_retries (default 0, at least once up to N, engine may cap >= 1) and return_codes (default 0, "*"): 6157-6311.
- P37-29 task variable: attempt (0 then +1), previous requirements per attempt (e.g. memory 256 MB * 2**attempt), end_time preemption, actual allocations: 2033-2045, 6705-6865.
- P37-30 splitting/joining functions: range, chunk (n > 0, last part length % n), zip (equal lengths or error), cross (M*N), flatten, select_all, collect_by_key: 11055-11776, 12191-12252.
- P37-31 namespaces, fully qualified names, imports, struct/enum aliasing, formally defined subworkflow outputs: 3993-3997, 4275-4492, 7038-7282.
- P37-32 allow_nested_inputs (who may set which input; false propagates down; no runtime override of a set input): 7296-7415, 7692-7845.
- P37-33 hints never cause failure; short_task may batch or use preemptible/spot; compute-environment hints; guidelines: 6313-6568, 7284-7290.
- P37-34 env inputs against command injection (engine escapes; limits must be documented): 4950-5060.
- Fix owed in the account: P37-19's "Depends on" names P37-26 and P37-30, which are not yet written.

DONE P37 texts=3 entries=20
