# MANIFEST: A-labsched (got 2026-12-07)

Method: `curl --ssl-no-revoke`; large files by parallel byte ranges, size compared with the server's Content-Length. PDFs end in %%EOF and have `text.txt` from `pdftotext -layout`. HTML pages kept as `.html` with a tag-stripped `.txt` beside them (crude strip; the .html is the original). Nothing installed or run. Licence line = what the source shows or what its repository declares; "none seen" means none was looked for on the page.

## A1 taskvine/ (https://cctools.readthedocs.io/en/latest/)
Licence: none seen on the pages.
- index.html (164,631 B) <- /taskvine/ ; the one-page TaskVine manual (concepts, workers, temp files, serverless/library tasks, scheduling are sections of it). index.txt
- example-functional.html (10,189 B) <- /taskvine/example-functional/ ; .txt
- man_vine_factory.html (17,482 B) <- /man_pages/vine_factory/ ; .txt
- about.html (10,364 B) <- /about/ ; .txt

## A2 workqueue/ (same site)
- manual.html (129,501 B) <- /work_queue/ ; the Work Queue manual. manual.txt
- man_work_queue_factory.html (17,454 B) <- /man_pages/work_queue_factory/ ; .txt

## A3 hyperqueue/ (raw files of the project docs folder, main branch, from raw.githubusercontent.com/It4innovations/hyperqueue/main/docs/<path>)
Licence: MIT (repository licence, per GitHub API). Markdown originals, no .txt needed.
README of the docs, quickstart and jobs/explain were not taken (small). Files: deployment_allocation.md (27,722), deployment_index.md (1,117), deployment_server.md (7,578), deployment_worker.md (11,195), faq.md (5,146), jobs_arrays.md (5,346), jobs_cresources.md (8,373), jobs_failure.md (3,016), jobs_jobfile.md (4,532), jobs_jobs.md (20,317), jobs_multinode.md (2,590), jobs_openjobs.md (3,434), jobs_resources.md (18,455), other-tools.md (15,247), python_dependencies.md (1,882; the page on task dependencies, Python API). The underscore in a file name stands for a folder.

## A4 parsl/ (raw .rst of docs/userguide, master branch, from raw.githubusercontent.com/Parsl/parsl/master/docs/userguide/<path>)
Licence: Apache-2.0 (repository licence, per GitHub API). 13 files, sizes in bytes: advanced_data.rst 15,792 (data management); configuration_config.rst 4,680; configuration_executors_advanced.rst 1,935; configuration_executors_htex.rst 8,036; configuration_executors_index.rst 2,551; configuration_executors_wqex.rst 5,333; configuration_index.rst 2,487; configuration_providers_elasticity.rst 2,820; configuration_providers_index.rst 643; configuration_providers_providers.rst 2,569 (blocks); overview.rst 16,042; workflows_checkpoints.rst 10,300 (memoization and checkpointing); workflows_futures.rst 7,396. Note: top-level `execution.rst` and `configuring.rst` are redirect stubs (about 160 B), not kept. No separate "blocks and pilots" page exists; blocks are in the providers and elasticity files.

## A23 pegasus2015/
- paper.pdf (2,741,291 B) <- https://pegasus.isi.edu/wordpress/wp-content/papercite-data/pdf/deelman-fgcs-2015.pdf (the project's own site); text.txt (166,103 B). Deelman et al., "Pegasus, a Workflow Management System for Science Automation", FGCS 2015. Licence line: none seen in the extract. Ends %%EOF.
- Not the target but obtained on the way: pegasus-evolution-2019/paper.pdf (19,748,409 B) <- https://par.nsf.gov/servlets/purl/10142731, "The Evolution of the Pegasus Workflow Management Software" (2019), text.txt (pdftotext warns of damaged xref, text came out, 666 lines). Ends %%EOF.

## A24 fireworks2015/
- paper.pdf (4,112,091 B) <- https://www.osti.gov/servlets/purl/1474899 (OSTI accepted-manuscript copy); text.txt (92,900 B). Jain et al., "FireWorks: a Dynamic Workflow System Designed for High-Throughput Applications". Ends %%EOF. Authors' own copy at perso.uclouvain.be did not answer (timeout).

## A25
- cwl/paper.pdf (1,499,553 B) <- https://arxiv.org/pdf/2105.07028 ; text.txt. "Methods Included: Standardizing Computational Reuse and Portability with the Common Workflow Language". Ends %%EOF. Licence: arXiv default, not checked.
- wdl-spec/SPEC.master.md (401,065 B) <- https://raw.githubusercontent.com/openwdl/wdl/master/SPEC.md ; its header says version 1.3.0; scatter section included. SPEC.main.md (1,168 B) is the `main` branch stub that points to versions/1.1 and versions/development.
- toil/index.html (143,778 B) <- https://pmc.ncbi.nlm.nih.gov/articles/PMC5546205/ ; index.txt. Open author manuscript of Vivian et al. 2017 (Nature Biotechnology), HTML only: the PMC PDF links return a 1.8 KB proof-of-work challenge page, not fetched. Page has a "License information" link; text not read.
- galaxy-2018/index.html (195,991 B) <- https://pmc.ncbi.nlm.nih.gov/articles/PMC6030816/ ; index.txt. Galaxy platform 2018 update (NAR), HTML; the PDF was behind the same challenge.
- galaxy-2022/index.html (165,073 B) <- https://pmc.ncbi.nlm.nih.gov/articles/PMC9252830/ ; index.txt. Galaxy 2022 update. I did not check that either is the exact edition the inventory means; neither is a dedicated architecture paper (search found none).

## A26 spark/
- configuration.html (326,199 B) <- https://spark.apache.org/docs/latest/configuration.html ; .txt (14 mentions of spark.speculation).
- job-scheduling.html (38,598 B) <- https://spark.apache.org/docs/latest/job-scheduling.html ; .txt. The word "speculat" does not occur in this page.
Licence: none seen on the pages (Apache project).

## Needs the owner
- Pegasus 2015, ScienceDirect/academia.edu copies: academia.edu link https://www.academia.edu/download/42876952/Pegasus_a_workflow_management_system_for20160220-24616-28dbl9.pdf returned 403; not needed since the project's copy was got.
- Toil PDF (PMC PDF, europepmc render, amplab.cs.berkeley.edu/wp-content/uploads/2016/07/Toil.pdf = 503): the HTML manuscript stands in. If the owner wants the PDF: https://pmc.ncbi.nlm.nih.gov/articles/PMC5546205/pdf/nihms887759.pdf (challenge page) or bioRxiv 10.1101/062497 (not tried).
- Galaxy PDFs: https://pmc.ncbi.nlm.nih.gov/articles/PMC6030816/pdf/gky379.pdf (challenge page); Europe PMC render gave "Just a moment" bot check.
