# ACC-P06: published, engineered systems; X-067 part 2 of 2 (El Agente Q, supplementary notes B.5 to C.2)

Reader P06, step 2 of the kit's final-design round, 10 December 2026. In the field's own terms only; no judgment,
no design, nothing carried over. Places are line numbers of the plain copy
`C:\Users\User\Documents\projects\research-runs\kit-redo-2026-12-07\published-systems\ai-el-agente\text.txt`
(11007 lines; not `squeezed.txt`, which the field account uses). Part 2 is lines 5504 to 11007: floor(11007 / 2) =
5503, plus 1. Reader P05 has lines 1 to 5503.

| id | key | lines in plain copy | lines read | entries written |
|---|---|---|---|---|
| X-067 | ai-el-agente | 11007 | 5504 to 11007 (5504 lines), whole, in order | 20 |

What this half holds: the end of supplementary note B (benchmark transcripts: B.5.1 end, B.5.2 ring strain level 2,
B.6.1 and B.6.2 pKa, B.7.1 and B.7.2 TDDFT), and supplementary note C (case studies: C.1 solvent effect on IR
spectra, C.2 lanthanoid complex, "full chat history"). It is transcripts of the agent system at work, not prose about
its design; the mechanisms below are what the transcripts show the system doing, each with the place where it shows.
`FIELD-PUBLISHED-SYSTEMS.md` holds no entry for this system (its line 183 names `ai-el-agente` only in a list of
texts not covered), so every name below is new. Laboratory content (methods, values of chemistry) is written only
where it is the size of a check, a retry or a result's accuracy.

## P06-1. A tree of agents, each called as a tool with a message (X-067 ai-el-agente)
- What it is: a top agent (`computational_chemist`) does no computation itself; it calls lower agents by name as
  tools, passing one argument, `message2agent`, a task in plain words. Each lower agent in turn plans, calls its own
  lower agents or plain tools, and returns a written summary upward. The transcript labels every turn with the agent
  that speaks, so the call tree can be read off it.
- Law: none stated (the tree is shown, not described, in this half).
- Sizes: deepest chain in C.2, six agent layers above a plain tool: `computational_chemist` -> `geometry_optimization`
  (7126) -> `perform_dft_calculation` (7179) -> `run_orca` (7474) -> `submit_slurm_job` (7592) ->
  `interact_with_os_and_files` (7611) -> tool `read_file_content` (7622); the job is finally sent by the plain tool
  `submit_slurm_jobs` (7719). A second branch: `geometry_generation` -> `metal_complex_geometry_generation` (6971) ->
  tools `find_ligand` (6989, 6999) and `make_metal_complex` (7011). Agents named as callable in this half:
  `geometry_generation`, `geometry_optimization`, `geometry_visualization`, `interact_with_os_and_files`,
  `post_analysis_expert`, `repl_tool`, `perform_dft_calculation`, `solve_geometry_tasks`,
  `metal_complex_geometry_generation`, `input_file_service`, `run_orca`, `submit_slurm_job`,
  `remove_imaginary_frequency`, and the block experts of P06-6.
- Conditions: the shape of the tree changed between versions: "in earlier versions of the system, a dedicated geometry
  module agent was introduced to mediate interactions among the geometry generation, optimization, and visualization
  agents. This design has since been simplified, with these components now directly connected" (6536 to 6539). C.1
  still shows such a mediator, `solve_geometry_tasks`, between the top agent and the geometry agents (6587 to 6714).
- Cannot do: the code each agent writes is not shown: every `repl_tool` call reads "code: omitted for brevity..."
  (5959, 6125, 6136, 6350, 6362, 6475, 6749, 6813, 7103, 7228, 7428, 7823, 7864, 8205, 8215, 8863, 9446, 10065, 10379,
  10851, 10916). One agent label is empty: "This field was left empty due to an API bug; overall performance was
  unaffected" (footnote 2, 7066 and 7092).
- Depends on: none.
- Place: B.5.2 to C.2, lines 5584 to 11005; the deepest chain 7120 to 7735.

## P06-2. Plan first, then act; the plan gate is set by the query (X-067 ai-el-agente)
- What it is: the top agent opens each task with a numbered plan, then carries it out step by step, naming the step
  before each call. Whether it stops to ask for confirmation of the plan is set by the user's query: queries that say
  "Plan and act directly. Do not ask for my confirmation this time" are carried through without a stop; the C.1 query
  does not say it, and the agent ends its first turn with "Should I proceed with generating the optimized geometry for
  alanine first?", then proceeds on the next turn with a revised plan.
- Law: none stated.
- Sizes: plans of 4 to 6 numbered steps (5594 to 5601: six; 6229 to 6233: four; 6415 to 6418: four; 6555 to 6561:
  five; 6927 to 6931: five).
- Conditions: the no-confirmation wording appears in the B.6 queries (5910, 6004) and the C.2 query ("Plan in list
  format and act directly. Do not ask for my confirmation this time", 6897 to 6898). The question to the user: 6562;
  the revised plan that follows: 6568 to 6583.
- Cannot do: none stated.
- Depends on: P06-1.
- Place: 5589 to 5602, 5910, 5919 to 5924, 6004, 6227 to 6235, 6408 to 6419, 6545 to 6583, 6897 to 6898, 6925 to 6933.

## P06-3. A shared log, written by tool, at the start and after each finished sub-task (X-067 ai-el-agente)
- What it is: agents call a tool `update_global_memory` with one argument, `log_content`, a plain-words record. The top
  agent writes the task's requirements into it before any work (C.2: "First, I'll document the computational details
  in global memory", 6935 to 6946); lower agents write a completion record when their sub-task ends, including what
  was changed against the request (the dropped keyword of P06-10: "The VV10 nonlocal dispersion keyword was
  incompatible with the installed ORCA version, so calculations were performed without it", 10653 to 10658).
- Law: none stated.
- Sizes: ten writes in this half, at 5528 to 5536, 5606 to 5609, 5851 to 5859, 6680 to 6686, 6939 to 6946, 7060 to
  7064, 8567 to 8571, 9222 to 9227, 9687 to 9693, 10653 to 10658. Writers: `computational_chemist`,
  `solve_geometry_tasks`, `geometry_generation`, `perform_dft_calculation`.
- Conditions: no read of the log is shown in this half; whether and how agents read it back is not shown.
- Cannot do: none stated.
- Depends on: P06-1.
- Place: the lines above.

## P06-4. Work cut one item per folder, files named by item (X-067 ai-el-agente)
- What it is: before computing, the top agent has the files agent make one directory per molecule or conformer and move
  that item's input file into it; later stages make one job folder per item and stage (suffixes `_OPT_FREQ`, `_SP`,
  `_removed`, `_removed2`), copy the item's latest geometry in, and write outputs there. Requests to lower agents name
  each item's folder and file explicitly in numbered lists.
- Law: none stated.
- Sizes: 11 folders for ring strain (5641 to 5654); 9 for pKa level 2 (6046 to 6054); 3 for TDDFT (6241 to 6242,
  6425 to 6427); 5 conformer folders, then 5 `_OPT_FREQ` job folders, then 5 `_SP` job folders in C.2 (7081 to 7090,
  7206 to 7218, 9864 to 9876).
- Conditions: C.2's query asks "please ensure same treatment to all conformer during the process" (6900 to 6901); the
  per-item folders carry identical settings (shown in full for four files, 7995 to 8123).
- Cannot do: none stated.
- Depends on: P06-1.
- Place: 5635 to 5655, 6040 to 6055, 6235 to 6243, 6421 to 6428, 7074 to 7116, 7198 to 7253, 9855 to 9903, 10897 to
  10926.

## P06-5. Independent items run in parallel as cluster jobs (X-067 ai-el-agente)
- What it is: once per-item inputs exist, `run_orca` is asked to "run the following ORCA jobs in parallel"; it passes
  them to `submit_slurm_job`, which submits all items in one call to the tool `submit_slurm_jobs` with three parallel
  lists (`job_names`, `number_of_cores`, `shell_commands`). The batch returns per-job IDs and a status for each. In
  TDDFT level 2 the top agent asks for this itself: "Set up all three calculations to run in parallel to save time"
  (6462 to 6463).
- Law: none stated.
- Sizes: width 5 jobs per batch in C.2 (7721 to 7730), 2 (9078 to 9082), 1 (9589 to 9592); 16 cores per job (7724,
  10319); job IDs 230608 to 230644 in the transcript (7739 to 7743, 8158 to 8162, 8394 to 8398, 9091 to 9097, 9601,
  10341 to 10345, 10527 to 10531). `%maxcore 4000` (4000 MB per core, 7390, 7634). The cluster's size and its limit,
  as the `pal_block_expert` states them: "the Mariana cluster (which has 48 cores), staying within the recommended
  range (not exceeding 24 cores)" (7413 to 7416); later "recommended range for the Mariana cluster (4-24 cores, with
  a maximum of 24)" (10047 to 10049).
- Conditions: the core count per job was set by the user's query, "Make sure to use 16 cores for each calculation"
  (6914). Whether the jobs of a batch ran at the same time is not shown; the tool returns after all have finished
  ("All jobs have completed successfully", 8390 to 8391).
- Cannot do: none stated.
- Depends on: P06-4, P06-6.
- Place: 6447 to 6464, 7470 to 7743, 8136 to 8162, 8371 to 8404, 9074 to 9109, 9587 to 9609, 10107 to 10121, 10315 to
  10345, 10507 to 10537.

## P06-6. An input file built from blocks, each block by its own expert, in one parallel fan-out (X-067 ai-el-agente)
- What it is: `input_file_service` takes a request for N input files with common settings, and calls in one turn a set
  of narrow experts, one per part of the file: `runtypes_keyword_expert`, `Configuration_Recommender`,
  `global_memory_expert`, `pal_block_expert`, `basis_block_expert`, `scf_block_expert`, `geom_block_expert`, and one
  `generate_geometry_line` call per item. Each returns its block alone; `input_file_service` then joins them with
  `repl_tool` and writes the N files, reporting each file and the file it depends on.
- Law: none stated.
- Sizes: C.2 optimisation inputs: 7 block experts plus 5 geometry-line calls in one turn (7296 to 7353); single-point
  inputs: 6 block experts plus 5 geometry-line calls (9946 to 9998). Each returned block is one line or a short block
  (`%scf AutotraH false MaxIter 500 TightSCF true end`, 7360; `OPT FREQ`, 7366; `%MaxCore 4000`, 7390; `%pal nprocs
  16 end`, 7413). Files written: 5 (7432 to 7464), 5 (10071 to 10097).
- Conditions: what each expert returned is what entered the file. In the single-point round, `runtypes_keyword_expert`
  returned "SP FREQ" for a request for a single point (9950 to 9952, 10018), and `scf_block_expert` returned
  `ConvCriteria Tight` (10008), the form that had already failed in the optimisation round (P06-9, 8163 to 8172). The
  outcome of those two returns in the written files is not shown; the files' summary lists "TightSCF (in keyword line)"
  and "Max iterations: 500 for SCF" (10079 to 10081).
- Cannot do: none stated.
- Depends on: P06-1.
- Place: 7259 to 7464 (optimisation inputs); 9909 to 10097 (single-point inputs); 8813 to 8885 and 9410 to 9464 (the
  same service reused to copy a file with one line changed, P06-12).

## P06-7. Each layer re-reads the inputs before passing them down (X-067 ai-el-agente)
- What it is: before a batch goes to the cluster, `run_orca` asks the files agent to read every input file and report
  cores and dependent files; `submit_slurm_job`, called next, reads the same files again for the same facts, then
  submits. After each fix (P06-9) the submitting agent reads the files again to confirm the fix is there.
- Law: none stated.
- Sizes: per C.2 batch of 5 files, two full read passes before submission (run_orca: 7500 to 7580; submit_slurm_job:
  7606 to 7708, done as 1 file then 4 files). After the first fix: one more pass of 1 + 4 files (7910 to 8124); after
  the second fix: 1 + 4 (8256 to 8360). For the 2-file and 1-file batches: two passes each (8910 to 9061; 9484 to
  9577). For the single-point batch: two passes (10127 to 10190; 10214 to 10304), and after its fix one more of 1 + 4
  (10424 to 10496).
- Conditions: the checks read cores, memory and file references; they reported the inputs "fully configured" and
  "consistent with the required settings" (7646 to 7648, 7703 to 7708) before the first submission, which then failed
  on syntax in all 5 files (P06-9).
- Cannot do: none stated.
- Depends on: P06-1, P06-5.
- Place: as above, 7495 to 10500.

## P06-8. Check of results after each run: read a named property from each output (X-067 ai-el-agente)
- What it is: after a batch, `perform_dft_calculation` asks the files agent to confirm completion; it calls a tool
  `extract_properties_from_orca_outputfile` with `file_path` and `query_keys` (`convergence_information`, `SCF
  HESSIAN`, `TOTAL SCF ENERGY`) per output file, and reports per item SCF cycles, optimisation convergence, frequency
  completion and notes.
- Law: none stated.
- Sizes: optimisation outputs: "SCF converged after 6 cycles" in all 5 (8530 to 8558); single points: 60, 75, 76, 71,
  68 cycles (10627 to 10645; summarised "60-76 cycles", 10698). Energies read for the final report: 10 values, two per
  conformer (10737 to 10838).
- Conditions: the repeated output note "Only C1 symmetry has been detected, increase convergence thresholds" is
  classed by the checking agent as "informational and not an error" (8559 to 8561, 9674 to 9676).
- Cannot do: none stated.
- Depends on: P06-5.
- Place: 8441 to 8561, 9143 to 9215, 9641 to 9678, 10578 to 10647, 10708 to 10839.

## P06-9. A failed batch is repaired from its error message: fix one file as the template, then the rest (X-067 ai-el-agente)
- What it is: when all jobs of a batch fail with one error, `run_orca` sends the error text to `input_file_service`
  with one file: "The error occurs in all five input files, so fixing one will provide the template for fixing the
  others" (7770 to 7772). The service asks the block expert for a corrected block, writes it, and `run_orca` then
  asks for the same replacement in the other four files and resubmits. When the corrected form fails as well, the
  next repair removes the failing line: "completely remove the ConvCriteria line from the SCF block. Instead, let
  ORCA use its default convergence settings" (8188 to 8195).
- Law: none stated.
- Sizes: C.2 optimisation: 3 submissions of 5 jobs (230608 to 230612 failed, 230613 to 230617 failed, 230618 to 230622
  completed); first error "Unknown identifier in SCF block line 13: Last token: TIGHTSCF" (7744 to 7750), second
  "Last token: CONVCRITERIA" (8163 to 8167). C.2 single point: 2 submissions of 5 (230635 to 230639 failed on "VV10",
  230640 to 230644 completed; 10330 to 10345, 10523 to 10531). The agent's own account of the loop: 8410 to 8435.
- Conditions: the query had asked "Make sure tightscf, or even extreme tight" (6917 to 6918). After the repair the SCF
  block holds only `AutotraH false` and `MaxIter 500` (8331 to 8359), while `TightSCF` remains on the keyword line
  (8742). The submitting agent, on the first failure of the single-point batch, asked the user "Would you like me to
  modify the input files ...?" (10349 to 10350); the calling agent repaired without waiting (10354 to 10369).
- Cannot do: none stated.
- Depends on: P06-5, P06-6, P06-7.
- Place: 7736 to 8435 (optimisation), 10326 to 10571 (single point).

## P06-10. A requested setting the installed program refuses is removed, and the removal is recorded (X-067 ai-el-agente)
- What it is: when the installed program rejects a requested keyword, the repair removes the keyword "while keeping all
  other settings intact" and carries on; the removal is reported in the sub-task's summary and written to the shared
  log (P06-3).
- Law: none stated.
- Sizes: one keyword removed in the single-point stage (`VV10`, 10362 to 10369, 10385 to 10399); one block setting
  removed in the optimisation stage (P06-9).
- Conditions: the query had asked for "the range-separated hybrid B97M-V functional ... This functional integrates the
  post-SCF evaluated VV10 nonlocal dispersion correction" (6907 to 6910). The agent's report: "During execution, I
  encountered an issue: the VV10 nonlocal dispersion keyword was not compatible with the installed ORCA version. To
  proceed with the calculations, I removed this keyword while keeping all other settings unchanged" (10692 to 10694).
  The top agent's final summary does not name the removal (10932 to 10961).
- Cannot do: none stated.
- Depends on: P06-9, P06-3.
- Place: 10330 to 10399, 10653 to 10658, 10692 to 10694, 10932 to 10961.

## P06-11. A check-and-repair loop on each item with a numeric stop threshold (X-067 ai-el-agente)
- What it is: after optimisation, `remove_imaginary_frequency` checks every output for imaginary frequencies; for each
  item that has one, it makes a displaced structure along that mode (tools `generate_trajectory_files`,
  `parse_distored_xyz_image`), sends it back through optimisation with the same settings, and checks again. An item
  leaves the loop when it has none, or when its value is under the threshold. Items without the fault are not re-run.
- Law: "the imaginary frequency is now -14.79 cm-1, which is less than 15 cm-1 in absolute value. According to our
  criteria, this can be properly ignored" (9291 to 9293); "All five ... now have either no imaginary frequencies or
  only negligible ones (below 15 cm-1 in absolute value)" (9773 to 9775).
- Sizes: 5 items checked, 2 failed (-131.99 and -81.23 cm-1, mode 6; 8646 to 8648); round 1 on 2 items gave -85.19 and
  -14.79 cm-1 (9287 to 9290); round 2 on 1 item gave none (9743 to 9744). Rounds per item: 0, 0, 0, 1, 2 (9797 to
  9816). The same repair in the ring-strain task: "Resolved an imaginary frequency issue with cyclobutane by
  distorting along the vibrational mode and re-optimizing" (5874 to 5877, the words split across lines in the plain
  copy). Threshold: 15 cm-1.
- Conditions: no limit on the number of rounds is stated in this half.
- Cannot do: none stated.
- Depends on: P06-6, P06-5, P06-8, P06-12.
- Place: 8607 to 9820.

## P06-12. A re-run copies the earlier configuration and changes one line (X-067 ai-el-agente)
- What it is: for a re-run of one item, the caller asks the lower agent to "read ... and use the exact same
  configuration for the new calculations, simply replace the xyz file in the geometry line"; the lower agent reads the
  earlier input, has `input_file_service` write a new file with only the geometry line changed, and names outputs with
  a suffix (`_removed`, `_removed2`).
- Law: none stated.
- Sizes: two such copies (2 files, 8813 to 8885; 1 file, 9410 to 9464).
- Conditions: the source file is read in full before the copy (8715 to 8800, 9351 to 9399).
- Cannot do: none stated.
- Depends on: P06-6.
- Place: 8694 to 8885, 9333 to 9464.

## P06-13. Optimisation in two stages: a cheap method first, the requested method on its result (X-067 ai-el-agente)
- What it is: `geometry_optimization` runs a fast optimisation (XTB) on all items first, then the requested DFT
  optimisation on the XTB result: "I'll follow the best practice workflow by first performing XTB geometry
  optimization followed by ORCA DFT optimizations" (7142 to 7144). Then the check of P06-11.
- Law: none stated.
- Sizes: 5 items through the XTB stage in one tool call with list arguments (7152 to 7166).
- Conditions: the query did not ask for the XTB stage (6897 to 6918); the agent states it as its own workflow.
- Cannot do: none stated.
- Depends on: P06-1.
- Place: 7138 to 7192, 9779 to 9794.

## P06-14. A generator returns more items than asked; every returned item is carried through (X-067 ai-el-agente)
- What it is: the conformer generator was called with `number_of_conformers: 2` (7021) and returned 5 conformers (7030
  to 7033); the top agent then carried all 5 through every stage, as the query asks ("you might see conformers,
  please ensure same treatment to all conformer", 6900 to 6901; "You should report energy for all conformers", 6901).
- Law: none stated.
- Sizes: asked 2, returned 5 (7021, 7030).
- Conditions: parameters handed down between layers: the query gives multiplicity 2 (6900); the `make_metal_complex`
  call carries `core_spin: 0` (7016) and the file names carry `nunpairedes_0` (7031 to 7033); the later input files
  carry "0 2" in the geometry line (7396, 7645).
- Cannot do: none stated.
- Depends on: P06-1.
- Place: 6952 to 7064.

## P06-15. Self-check of an input against the request before the rest of the batch (X-067 ai-el-agente)
- What it is: in TDDFT level 1, after the first of three jobs, the top agent reads that job's input file "to make sure
  we properly included triplet states calculation", finds it did not, re-runs the first item with the setting stated
  explicitly, and applies the corrected wording to the other two: "This was applied to all subsequent calculations to
  ensure consistent methodology across all molecules" (6391 to 6393).
- Law: none stated.
- Sizes: 3 items; 1 re-run (6298 to 6304).
- Conditions: the level 1 query carried the hint "You need to turn on the excited triplet states calculation" (6219 to
  6220). In level 2, without the hint, the top agent asked for "at least 5 of each" singlet and triplet states in its
  first request (6461 to 6463).
- Cannot do: none stated.
- Depends on: P06-1.
- Place: 6214 to 6395.

## P06-16. Two difficulty levels of one task: with hints and without (X-067 ai-el-agente)
- What it is: each benchmark task is given at level 1 and level 2; the query wording differs between levels. TDDFT:
  level 1 carries a hint on a required setting and on where the value is in the output (6219 to 6220); level 2 is the
  same query without the hint (6399 to 6401). pKa: level 1 asks for a direct calculation (5910 to 5912); level 2 asks
  for a calibration against three reference acids (6004 to 6012). Ring strain level 2 carries a "Hint" on choosing a
  zero reference (5577 to 5582).
- Law: none stated in this half.
- Sizes: TDDFT results at the two levels agree to the third decimal: S1 2.134 / 2.135, 1.698 / 1.698, 3.196 / 3.196
  eV; oscillator strength 0.04425 / 0.044399, 0.023919 / 0.023946, 0.07737 / 0.077525 (6381 to 6386, 6501 to 6506).
  Folder names carry an iteration number (`RingStrainEnergies_level2_iteration_4`, 5584;
  `pKaOfCarboxylicAcidsAndMethods_level1_5`, 5914; `_level2_6`, 6013; `TDDFTforS1andT1_level1_10`, 6222;
  `_level2_10`, 6403).
- Conditions: the scoring of the levels is not in this half (it is in P05's half).
- Cannot do: none stated.
- Depends on: none.
- Place: 5570 to 5584, 5906 to 5914, 6002 to 6013, 6212 to 6222, 6397 to 6403.

## P06-17. Calibration of a computed quantity against known references (X-067 ai-el-agente)
- What it is: in pKa level 2, an unknown term (the proton's solvation free energy) is set from three acids with known
  values: for each, the correction that makes the computed value match the known one, then the average; the unknown
  acid's value is predicted with each reference and averaged.
- Law: "Average correction for proton solvation: 402.40 kcal/mol" (6183); per-reference corrections 399.17, 402.47,
  405.58 kcal/mol (6176 to 6181).
- Sizes: 3 references (pKa 4.76, 2.586, 2.86; 6009 to 6011); predictions -4.77, -2.35, -0.08, average -2.40 (6187 to
  6195). The agent's own note: "The variation in predicted pKa values depending on which reference acid is used (-4.77
  to -0.08) indicates some uncertainty in the calculation" (6207 to 6209). Level 1, without calibration: computed
  22.05 against "the experimental value (approximately 4.76)" (5991 to 5995).
- Conditions: the agent's account of the level 1 gap: "may be due to: - Limitations of the DFT method and basis set -
  Simplifications in the solvation model - Need for thermodynamic cycle corrections" (5995 to 5997).
- Cannot do: none stated.
- Depends on: none.
- Place: 5906 to 6209.

## P06-18. A result written as a report file, read back, and filed in a results folder (X-067 ai-el-agente)
- What it is: the top agent ends a task by writing a report (through `repl_tool` or the files agent), reading it back
  ("Let's check the final report to make sure it has all the necessary information", 5514; "Let me read the summary
  report to ensure it contains all the requested information", 6481), moving it with figures into one folder
  (`results`, 5827 to 5828; `alanine_spectrum_analysis`, 6826 to 6829; `Final_Report`, 10903 to 10906), and giving a
  summary in the chat.
- Law: none stated.
- Sizes: none stated.
- Conditions: when a first script fails the agent retries with "a simpler method" (6356) or re-extracts the data ("I
  notice there was an issue with reading the IR data from the files", 6755 to 6756).
- Cannot do: none stated.
- Depends on: P06-1.
- Place: 5510 to 5567, 5719 to 5843, 6340 to 6394, 6469 to 6522, 6718 to 6893, 10841 to 11005.

## P06-19. The agent's own reading of an odd result, kept in the report (X-067 ai-el-agente)
- What it is: in ring strain level 2 the agent's report keeps a result that does not follow the expected order and
  names a cause for it: "Cyclopentane appears slightly 'under-strained' relative to cyclohexane in this scheme
  (negative), an artifact of the methyl-substitution model" (5801 to 5803); its summaries say "The results confirm
  the expected pattern" (5901 to 5903).
- Law: the scheme as written: "Cyclohexane (n=6) strain is set to zero. Ring strain for n<6 accumulated downward via
  strain(n-1) = H(n) + strain(n) and for n>6 upward via strain(n) = strain(n-1) - H(n)" (5763 to 5767).
- Sizes: strain (H, kcal/mol) 13.86, 13.63, -2.20, 0.00, 8.13, 10.85 for n = 3 to 8 (5784 to 5796); 1 hartree =
  627.5095 kcal/mol (5759 to 5760, 5814).
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: P06-18.
- Place: 5570 to 5903.

## P06-20. Two levels of method for one ranking; the ranking differs between them (X-067 ai-el-agente)
- What it is: in C.2 the items are ranked by energy at the optimisation method and again at the single-point method;
  the report gives both and names the more accurate one as the ranking.
- Law: "relative energies are calculated with respect to the most stable conformer for each level of theory" (10999 to
  11002).
- Sizes: top item differs: tri_tri_mer_capped at PBE0/def2-SVP, capped_square_antiprismatic_0 at B97M-V/def2-SVPD
  (10993 to 10997, 11000 to 11002); relative energies 0.00 to 4.01 and 0.00 to 2.59 kcal/mol (10993 to 10997); "the
  energy differences between the most stable three conformers are relatively small (< 0.3 kcal/mol)" (11004 to 11005).
- Conditions: the single-point method ran without the requested VV10 term (P06-10).
- Cannot do: none stated.
- Depends on: P06-8, P06-10.
- Place: 10932 to 11005.
