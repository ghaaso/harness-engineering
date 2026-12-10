# Hand-back AR3 (step 2, published systems: Biomni, BioDiscoveryAgent, coscientist)

Account: `research-tree/build/units/kit-final/accounts/ACC-AR3-published.md`, 34 entries (AR3-1 to AR3-34).

## Texts read

- X-100 coscientist (22 members): all code read whole (README 17, coscientist.py 91, run.py 34, tools.py 55 lines).
  The 8 CSV data members (optimization logs of 28,890, 33,708, 34,589 lines; others 6 to 4,340) were counted by a
  script (runs, messages per run, feedback kinds per model, columns), and a few message bodies were read for the
  loop's format only. 8 entries (AR3-1 to AR3-8).
- X-097 BioDiscoveryAgent (50 members): all 15 code members read whole (2,982 lines). Data tables counted only.
  15 entries (AR3-9 to AR3-23).
- X-096 Biomni (258 members): agent/a1.py lines 1 to 2,710 of 3,001 (2,139 to 2,540 by function name only: transcript
  rendering); react.py, env_collection.py, function_generator.py, qa_llm.py, retriever.py, tool_registry.py,
  support_tools.py, llm.py, config.py, know_how/loader.py whole; utils.py lines 25 to 319, 807 to 936, 1,021 to 1,320
  (the rest by function name); eval/biomni_eval1.py lines 1 to 225 of 324. 11 entries (AR3-24 to AR3-34).

## What could not be done

- Biomni not read: a1.py lines 2,711 to 3,001 (Gradio demo); utils.py about 1,650 lines (display, PDF, name lookups,
  S3 download body); eval lines 226 to 324; DETAILS.md (364), README.md (420), docs/ (mcp_integration 347,
  configuration 147); task/*.py; biorxiv_scripts/; env_desc*.py; the domain tool modules (about 1.4 MB) and tool
  description modules (counted by pattern only: about 224 entries, not parsed). Stopped there because the window
  neared its line.
- No safety stop was met. Nothing of any laboratory procedure or of the science was written.
- Several entries record places where the code does not do what its text or names say (AR3-5, AR3-10, AR3-12,
  AR3-14, AR3-16, AR3-17, AR3-19, AR3-20, AR3-25, AR3-34). They are read from the code, not run.

DONE AR3 texts=3 entries=34
