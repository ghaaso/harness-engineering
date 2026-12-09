# Manifest: published systems (fetch session 1, 7 December 2026)

Fetched 2026-12-07 by the reading session with curl (whole, or in parallel byte ranges where one connection stalled). Licence line: not read from each file; arXiv copies are under the licence each author chose on arXiv, the publisher copies are the publishers' open-access PDFs. Nothing installed or run. No repository downloaded.

| folder | link | bytes of paper.pdf | bytes of text.txt |
|---|---|---|---|
| ai-aviary | https://arxiv.org/pdf/2412.21154 | 2352573 | 99967 |
| ai-biodiscoveryagent | https://arxiv.org/pdf/2405.17631 | 3953768 | 164492 |
| ai-chemcrow | https://arxiv.org/pdf/2304.05376 | 16226282 | 110114 |
| ai-co-scientist | https://arxiv.org/pdf/2502.18864 | 5885207 | 373446 |
| ai-coscientist-2023 | https://www.nature.com/articles/s41586-023-06792-0.pdf | 8869905 | 104785 |
| ai-crispr-gpt | https://arxiv.org/pdf/2404.18021 | 23410637 | 102905 |
| ai-el-agente | https://arxiv.org/pdf/2505.02484 | 29671888 | 542533 |
| ai-kosmos | https://arxiv.org/pdf/2511.02824 | 8162544 | 204363 |
| ai-paperqa2 | https://arxiv.org/pdf/2409.13740 | 1784943 | 111155 |
| ai-robin | https://arxiv.org/pdf/2505.13400 | 33781795 | 125392 |
| lab-a-lab | https://www.nature.com/articles/s41586-023-06734-w.pdf | 10411037 | 79911 |
| lab-chemos | https://journals.plos.org/plosone/article/file?id=10.1371/journal.pone.0229862&type=printable | 2305130 | 72398 |
| plan-aizynthfinder | https://jcheminf.biomedcentral.com/counter/pdf/10.1186/s13321-020-00472-1.pdf | 1142743 | 46561 |
| plan-askcos | https://arxiv.org/pdf/2501.01835 | 4672857 | 150485 |
| plan-retro-star | https://arxiv.org/pdf/2006.15820 | 1607885 | 148907 |
| plan-segler-mcts | https://arxiv.org/pdf/1708.04202 | 469146 | 80103 |

The other folders (churchill-2015, halvade-2015, virtualflow-2020, gatk-2010, adam-*, nothaft-sigmod-2015, toil-2017, foldingathome-genomeathome, msm-*, fireworks-2015, aiida-*) were fetched by collecting helper D; their links, bytes and licence lines are in `_found-D.md` when that helper hands back. `text-from-xml.txt` in three of them was made by the reading session from the open-access XML. `gatk-2010` holds only a server error reply. The Nature page of one further system (a virtual laboratory of agents) returned an html page, not a PDF: not got.

## Added after helper D handed back (2026-12-07)

Helper D's list file `_found-D.md` now exists: 20 sources with link, bytes, the licence line of each and how it was
got, a second table of 7 items not got, and a table of 24 public repositories with size, licence and last push.
From its hand-back: three texts (churchill, halvade, virtualflow) and five others are from open-access XML or
archive pages with tags stripped, so they carry page furniture; one conference paper's copy is from a company's
site because the laboratory's own copy answered with a server error.

## Whole repositories (source archives, zipped, not extracted, nothing installed or run)

Logged in the round's state file before the download. In `repos\<name>\`: `<name>.zip` and `listing.txt` (the
archive's file list). Source: https://codeload.github.com/<owner>/<name>/zip/refs/heads/<branch>, fetched
2026-12-07; every archive passed the zip integrity test. 234 MB in all.

| repository | branch | bytes of the archive | files |
|---|---|---|---|
| DataBiosphere/toil | master | 8214401 | 714 |
| FoldingAtHome/fah-client-bastet | master | 1026685 | 219 |
| Future-House/aviary | main | 7681058 | 163 |
| Future-House/paper-qa | main | 28018839 | 218 |
| Future-House/robin | main | 74792130 | 966 |
| MolecularAI/aizynthfinder | master | 1017434 | 212 |
| VirtualFlow/VFVS | vfvs-1 | 13640522 | 157 |
| aiidateam/aiida-core | main | 15933067 | 2248 |
| bigdatagenomics/adam | master | 4637464 | 721 |
| biointec/halvade | master | 44780865 | 187 |
| gomesgroup/coscientist | main | 801349 | 22 |
| materialsproject/fireworks | main | 7596849 | 630 |
| snap-stanford/BioDiscoveryAgent | master | 3353037 | 50 |
| snap-stanford/Biomni | main | 1028828 | 258 |
| ur-whitelab/chemcrow-public | main | 6105275 | 65 |
| zou-group/virtual-lab | main | 14478313 | 2154 |
