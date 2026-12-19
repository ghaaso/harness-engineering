# Account P38: the job-running software of laboratories, with scheduling (kit final design, step 2)

Reader P38. Packet X-261, X-253, X-243 (STEP1-TEXTS.jsonl). Field account consulted first:
`research-tree/build/units/kit-redo/FIELD-KIT-labsched.md` (head read; searched for Pegasus, clustering, Spark,
speculation, A16, A23, A26: it holds no entry for any of the three texts, so every entry here is new). In the field's
own terms; nothing judged or carried over.

| id | key | text and plain copy | lines in plain copy | lines read | entries |
|---|---|---|---|---|---|
| X-243 | A16 | Pegasus WMS 5.1.3 documentation, ch. 12 "Optimizing Workflows for Efficiency and Scalability"; `research-runs\kit-arch-2026-12-01\A\pegasus-optim\text.txt` | 1454 | 1-1454 (whole; the row's title names 12.2.5-12.2.10, 12.3.2, 12.3.3, 12.6, 12.7; the whole chapter was read) | 21 (P38-1 to P38-21) |
| X-253 | A23 | Deelman et al., Pegasus, FGCS 2015; `research-runs\kit-redo-2026-12-07\kit\A-labsched\pegasus2015\text.txt` | 1485 | 1-1485 (whole; Table 1 re-read from the PDF page 17 raw extract) | 23 (P38-22 to P38-44) |
| X-261 | A26 (configuration) | Apache Spark configuration page; `research-runs\kit-redo-2026-12-07\kit\A-labsched\spark\configuration.txt` | 5866 | 1-3699 only; 3700-5866 NOT read (window limit) | 36 (P38-45 to P38-80) |

Places below are line ranges of the plain copy named for each text.

# X-243 (A16). Pegasus WMS 5.1.3, "Optimizing Workflows for Efficiency and Scalability"

Plain copy: `C:\Users\User\Documents\projects\research-runs\kit-arch-2026-12-01\A\pegasus-optim\text.txt`. Documentation
of the system; most of the volume is configuration examples (Python, YAML, text catalogue) repeating the same settings.
Figures of 12.3.4 (recursion, execution time-line) are not in the plain copy (only their captions, lines 1202, 1205).

## P38-1. Job clustering to amortise per-job overhead (X-243, A16)
- What it is: every job sent through HTCondor pays fixed overheads ("scheduling, data transfers, state notifications,
  and task book keeping"); for short jobs these dominate, for long jobs they do not "as the ratio between the
  computation and the overhead is higher". Pegasus takes a set of jobs and makes one job holding the whole set, so the
  overhead is paid once per set. Done "while mapping an abstract workflow to an executable workflow", i.e. at planning
  time, after site selection ("The abstract workflow is mapped onto the various sites by the Site Selector. This semi
  executable workflow is then passed to the clustering module").
- Law: none stated as a formula; the rule of thumb: "your jobs should run at least 10 minutes, to make the various
  delays worthwhile" (lines 26-28).
- Sizes: jobs that "run for only a few seconds or so"; "The overhead of running any job on the grid is usually 60
  seconds or more" (lines 31-33); recommended minimum job length 10 minutes (line 26).
- Conditions: the jobs clustered are "small independent jobs" (line 33) for horizontal and runtime clustering; criteria
  are site-specific and transformation-specific, granularity controllable "on a per transformation, per site basis"
  (lines 35-38). Clustering is switched on by `--cluster | -C` to pegasus-plan (lines 56-57). Clustering on a site
  happens only if the clustering executable has a catalogue entry and "the number of jobs being clustered on the site
  are more than 1" (lines 771-776).
- Cannot do: not stated beyond the conditions.
- Depends on: P38-2 to P38-6 (the techniques), P38-7 to P38-10 (how a clustered job runs).
- Place: 12.1 and 12.2 intro, 12.2.1, 12.2.2, lines 11-73; note at lines 771-776.

## P38-2. Level-based horizontal clustering with clusters.size and clusters.num (X-243, A16)
- What it is: each job gets a level by "a modified Breadth First Traversal of the workflow starting from the root
  nodes"; "The level associated with a node, is the furthest distance of it from the root node instead of it being the
  shortest distance as in normal BFS". Per level, jobs are grouped by the site chosen for them; "Only jobs of same type
  (txnamespace, txname, txversion) can be clustered into a larger job". Within a group, the number of jobs per cluster is
  set by one of two profile keys.
- Law: `clusters.size` = "how many jobs need to be merged into a single clustered job"; example 4 jobs, size 3 gives 2
  clustered jobs (3 and 1) (lines 95-102). `clusters.num` = "how many clustered jobs does the user want to see per level
  per site"; example 4 jobs, num 3 gives 3 clustered jobs (2, 1, 1) (lines 159-166). "In the case, where both the
  factors are associated with the job, the clusters.num value supersedes the clusters.size value" (lines 223-224;
  example lines 259-262). Precedence of where a key is set: "profile in transformation catalog overrides the one in the
  site catalog and that in turn overrides the one in the Abstract Workflow" (lines 92-94).
- Sizes: the worked examples above (4 jobs; size 3; num 3; num 2; size 2) (lines 98-262).
- Conditions: same level, same site, same transformation type (lines 80-82). Clustered submit files are named
  `merge_NAME_IDX.sub`, each with an input file `merge_NAME_IDX.in` listing "the respective execution targets and the
  arguments for each of the jobs that make up the clustered job" (lines 66-73).
- Cannot do: when job runtimes differ, "the benefits of job clustering may be lost if all smaller jobs get clustered
  together, while the larger jobs are clustered together" (lines 271-274), the reason for P38-3 and P38-4.
- Depends on: P38-1; the Site Selector's mapping (line 40).
- Place: 12.2.3, 12.2.3.1, lines 74-263.

## P38-3. Runtime clustering by maximum cluster runtime (bin packing) (X-243, A16)
- What it is: jobs of one type on one site, with differing expected runtimes, are packed into clusters whose summed
  runtime does not exceed a user cap, so clustered jobs have similar runtimes.
- Law (quoted algorithm, lines 287-300): "1. Create a set of jobs of the same type (txnamespace, txname, txversion), and
  that run on the same site. 2. Sort the jobs in decreasing order of their runtime. 3. For each job j, repeat a. If
  j.runtime > cluster.maxruntime then ignore j. // Sum of runtime of jobs already in the bin + j.runtime <=
  cluster.maxruntime b. If j can be added to any existing bin (clustered job) then Add j to bin Else Add a new bin Add
  job j to newly added bin". Parameters: `runtime` ("expected runtime for a job") and `clusters.maxruntime` ("Group as
  many jobs as possible into a cluster, as long as the clustered jobs' runtime does not exceed clusters.maxruntime")
  (lines 304-309). If both `clusters.maxruntime` and `clusters.num` are given, "clusters.num profile will be ignored by
  the clustering engine" (lines 329-331).
- Sizes: example inputs 1 MB versus 10 GB as the cause of differing runtimes (lines 268-270); example transformation C
  with `maxruntime` 300 and `runtime` 100 (lines 355-363, 392-397); "we assume all jobs referring to transformation B
  run for 100 seconds" (line 408).
- Conditions: activated by `--cluster horizontal` plus property `pegasus.clusterer.preference` = `Runtime` (lines
  281-283, 411-413); levels found as in P38-2 (lines 276-278); per-job runtimes "will be associated with the jobs in the
  Abstract Workflow" when they differ significantly (lines 408-410). A job longer than the cap is "ignored" (not
  clustered) (lines 293-294).
- Cannot do: runtimes are expected values given by the user; the text gives no estimation of them.
- Depends on: P38-2 (levels, grouping).
- Place: 12.2.4, lines 264-309, 328-338, 403-413.

## P38-4. Runtime clustering into a fixed number of balanced clusters (X-243, A16)
- What it is: jobs of one type on one site are spread over a fixed number of clusters "such that the runtimes of the
  clustered jobs are similar".
- Law (quoted algorithm, lines 312-320): "1. Create a set of jobs of the same type ... and that run on the same site.
  2. Sort the jobs in decreasing order of their runtime. 3. Create a heap containing clusters.num number of clustered
  jobs. 4. For each job j, repeat a. Get cluster job cj, having the shortest runtime b. Add job j to clustered job cj".
- Sizes: example transformation B, `clusters.num` 2, `runtime` 100 ("Cluster all jobs of type B at siteX, into 2
  clusters such that the 2 clusters have similar runtimes") (lines 345-353).
- Conditions: as P38-3 (same activation); "Users should either specify clusters.maxruntime or clusters.num" (lines
  329-331).
- Cannot do: not stated.
- Depends on: P38-2, P38-3 (same mode switch).
- Place: 12.2.4, lines 310-327.

## P38-5. Label clustering, whole-workflow clustering, and their order inside a cluster (X-243, A16)
- What it is: the user labels jobs with a profile key; "All jobs having the same label value are clustered into a
  single clustered job"; a job without a label "is not clustered and is executed as is". Because labelled jobs are not
  independent, "it is important the jobs are executed in the correct order. This is done by doing a topological sort on
  the jobs in each cluster." Whole clustering is "a specialized case of label based clustering where all jobs in the
  workflow are assumed to have the same label", "particularly useful when you want to run the whole workflow using
  PMC".
- Law: membership = equal value of the label key (default key `label`; changeable by `pegasus.clusterer.label.key`)
  (lines 428-449); order within cluster = topological sort (lines 420-423).
- Sizes: none stated.
- Conditions: `--cluster label` or `--cluster whole` (lines 423-424, 455-456).
- Cannot do: "Outstanding Issues. Label Clustering. More rigorous checks are required to ensure that the labeling
  scheme applied by the user is valid" (lines 777-780).
- Depends on: P38-8 (PMC, recommended with label clustering, lines 590-592).
- Place: 12.2.5, 12.2.5.1, 12.2.6, 12.2.10, lines 414-456, 777-780.

## P38-6. Recursive (combined) clustering (X-243, A16)
- What it is: several techniques are applied to one workflow, "one after the other on the workflow in the order
  specified on the command line" (e.g. `--cluster label,horizontal`).
- Law: application order = order of the comma-separated list (lines 461-464).
- Sizes: none stated.
- Conditions: none stated beyond the option.
- Cannot do: not stated.
- Depends on: P38-2 to P38-5.
- Place: 12.2.7, lines 457-467.

## P38-7. Sequential execution of a clustered job on one node (seqexec, pegasus-cluster) (X-243, A16)
- What it is: the clustered job is run by `pegasus-cluster`, "a wrapper tool written in C ... It takes in the jobs
  passed to it, and ends up executing them sequentially on a single node."
- Law: none stated.
- Sizes: none stated.
- Conditions: needs a transformation catalogue entry with logical name `seqexec`, namespace `pegasus`; otherwise
  Pegasus builds a default path from `PEGASUS_HOME` in the site catalogue (lines 475-478, 510-512).
- Cannot do: not stated.
- Depends on: P38-1; P38-10 (choice of aggregator).
- Place: 12.2.8, lines 468-512.

## P38-8. Master-worker execution of a clustered job over MPI (Pegasus MPI Cluster, PMC) (X-243, A16)
- What it is: the clustered job runs as one MPI job: "a single master process (this process is rank 0 in MPI
  parlance) and several worker processes ... The master process manages the workflow and assigns workflow tasks to
  workers for execution. The workers execute the tasks and return the results to the master." Communication is "a
  simple text-based protocol implemented using MPI_Send and MPI_Recv". Input is "a DAG based format similar to Condor
  DAGMan's"; "PMC follows the dependencies specified in the DAG to release the jobs in the right order and executes
  parallel jobs via the workers when possible". The planner writes PMC's input file.
- Law: none stated; per-task resource and priority keys: `pmc_request_memory` (-m, "amount of memory in MB that a job
  requires"), `pmc_request_cpus` (-c, "number of cpu's that a job requires"), `pmc_priority` (-p, "Negative values are
  allowed"), `pmc_task_arguments` (appended at the end of the task's argument string, so it overrides planner
  arguments) (lines 536-545).
- Sizes: example `nodes` 1, `ppn` 32 (lines 563-564, 576, 583-584). Size of the MPI job controlled by globus profiles
  `xcount`, `host_xcount`, `maxwalltime` (lines 548-551).
- Conditions: "PMC relies on a shared filesystem on the remote site to manage the individual tasks stdout and stderr
  and stage it back to the submit host" (lines 524-526). Needs a `pegasus::mpiexec` catalogue entry, else default path
  from `PEGASUS_HOME` (lines 548-551, 587-589). "Users are encouraged to use label based clustering in conjunction with
  PMC" (lines 590-592).
- Cannot do: how PMC schedules individual tasks is referred to its manpage, not given here (lines 546-547).
- Depends on: P38-5, P38-10.
- Place: 12.2.8, lines 513-592.

## P38-9. In-situ execution of a clustered sub-graph through Decaf (X-243, A16)
- What it is: Decaf, "a middleware for building and executing in-situ workflows", creates "communication channels over
  HPC interconnects through MPI"; it "does not impose any constraints on this graph topology and can manage graphs with
  cycles"; the graph runs "as a multiple-program-multiple-data (MPMD) MPI application". Pegasus sets up a sub-graph
  "identified using label based clustering" to run under Decaf, generating the JSON graph file and the run script.
- Law: generation rules (lines 614-624): "the roots of the sub graph will have no inports and the leaves of the sub graph
  have no outports"; func name from the transformation name; name attribute from the func attributes of the edge's
  nodes; source and target are Decaf integer ids; "internally order for the jobs is preserved as specified in the input
  workflow description".
- Sizes: the example from a 1000Genome run on CORI: 16 `individuals` tasks over ranges of a 250000-line VCF (chunks of
  15625, e.g. "1 15626", "15626 31251") plus 1 `individuals_merge` task (17 lines, ids 0-16) (lines 638-657);
  `n_nodes = 17`, `--ntasks-per-node=1 --ntasks=17` (lines 666-670, 695-696); `runtime` "18000" in the Python example
  and '12000' in the YAML example (lines 669, 694).
- Conditions: "the underlying application code needs to be changed to use the Decaf libraries and constructs for their
  file I/O. This cannot be avoided" (lines 602-604); workflow generators need not change (lines 604-606); needs a
  `dataflow::decaf` catalogue entry (lines 658-660); run via SLURM `srun --multi-prog` (lines 625-627, 657).
- Cannot do: porting is not covered: "please contact the Decaf team at Argonne" (lines 701-703).
- Depends on: P38-5.
- Place: 12.2.8, lines 593-703.

## P38-10. Choice of executor for clustered jobs, by three-level precedence (X-243, A16)
- What it is: whether a clustered job is launched via `seqexec` or `mpiexec` is set globally, per site, or per
  transformation.
- Law: property `pegasus.clusterer.job.aggregator seqexec|mpiexec` applies to all clustered jobs "as long as the
  property value is not overridden in the site catalog"; profile `job.aggregator` on a site applies "as long as the
  value is not overridden in the transformation catalog"; profile on the transformation applies to that
  transformation's clustered jobs (lines 705-770).
- Sizes: none stated.
- Conditions: clustering on a site happens only if the executable chosen by these three rules has a catalogue entry and
  more than 1 job is clustered (lines 771-776).
- Cannot do: not stated.
- Depends on: P38-7, P38-8.
- Place: 12.2.9, lines 704-776.

## P38-11. Hierarchical workflows: sub-workflows planned when they are reached (X-243, A16)
- What it is: large workflows hit limits in planning ("Pegasus traverses the graphs multiple times, and some of the
  graph transforms can be slow depending on how large the graph is regarding the number of tasks, files, and
  dependencies") and in the operating system ("the number of files in a single directory, such as thousands or millons
  of input or output files"). The cure: partition into sub-workflows; "A hierarchical workflow still runs like a single
  workflow, with the difference being that some jobs in the workflow are actually sub-workflows". A `pegasusWorkflow`
  job is mapped to "condor dagman jobs that have a pegasus-plan invocation on the Abstract Workflow for that sub workflow
  set as the prescript", so the sub-workflow is planned on the submit host when its job is due. A `condorWorkflow` job
  refers to a ready DAG file and maps directly to a DAGMan job.
- Law: options inherited from the parent pegasus-plan unless overridden in the job's arguments (`--sites`); directory
  options (`--relative-dir`, `--dir`, `--relative-submit-dir`) are assigned by Pegasus and "highly recommended" not to be
  set by users (lines 921-935). DAGMan binary located by: catalogue entry `condor::dagman` for site local, else
  `$CONDOR_HOME/bin/condor_dagman`, else `$CONDOR_LOCATION/bin/condor_dagman`, else PATH (lines 957-968). Recursion:
  "Pegasus does not place a limit on how many levels of recursion"; it "ends when a workflow with only compute jobs is
  encountered"; "each level of nesting produces another DAGMan process" (lines 1194-1200).
- Sizes: per-sub-workflow DAGMan throttle example `max_jobs` / `MAXJOBS` 10 (lines 822, 838, 939-940, 983, 999,
  1013-1014); figure example "recursion 2 levels deep" (line 1201, figure absent from the plain copy).
- Conditions: "works really well if your workflow can be logically partitioned into smaller workflows" (lines 790-792).
  Sub-workflow file and DAG file locations: "only file url's on the local site ( submit host )" (lines 846-848,
  1007-1009). The pre-script's log goes to a file ending `pre.log` in the parent's submit directory (lines 952-956).
  `dagman.maxpre` recommended "to control the maximum number of pegasus-plan instances launched by each running dagman
  instance" (lines 969-972). The `condorWorkflow` DAGMan `DIR` must exist beforehand (lines 1015-1019).
- Cannot do: "the levels of recursion are limited by the system resources consumed by the DAGMan processes that are
  running" (lines 1198-1200).
- Depends on: P38-12, P38-13, P38-14.
- Place: 12.3, 12.3.1, 12.3.1.1, 12.3.1.3, 12.3.1.4, 12.3.1.6, 12.3.2, 12.3.2.1, 12.3.2.2, 12.3.4, lines 781-848,
  916-940, 951-1019, 1193-1205.

## P38-12. A compute job that generates a sub-workflow's description (X-243, A16)
- What it is: the abstract workflow a `pegasusWorkflow` job needs can be the output of a parent compute job in the same
  hierarchical workflow; the sub-workflow is then planned from that output when it is reached.
- Law: the generating job lists the workflow file as output; the `SubWorkflow(file=..., is_planned=False)` lists it and
  its catalogue/property files as inputs `for_planning=True`; an edge generating job -> sub-workflow (lines 857-915).
- Sizes: none stated.
- Conditions: used when generation "takes a lot of resources (time/memory)" or the abstract workflows "cannot be
  pre-generated when defining the hierarchical workflow" (lines 852-856).
- Cannot do: not stated. (The example code adds `blackdiamond_wf`, not the jobs it defines, at line 889; the YAML that
  follows lists the generating job and the sub-workflow, lines 895-915.)
- Depends on: P38-11.
- Place: 12.3.1.2, lines 849-915.

## P38-13. Catalogue inheritance across levels of a hierarchy (X-243, A16)
- What it is: to share catalogues across all levels, keep them as standalone files catalogued in properties; inline
  catalogues are not inherited.
- Law: "Catalogs defined inline in the abstract workflow are not inherited by a sub-workflow. The only exception to this
  is the replica catalog that is inherited one level" (lines 946-950).
- Sizes: one level (replica catalogue inheritance).
- Conditions: none further stated.
- Cannot do: deeper inheritance of inline catalogues.
- Depends on: P38-11.
- Place: 12.3.1.5, lines 941-950.

## P38-14. Data hand-off between sub-workflows and to compute jobs: cache file and output.map (X-243, A16)
- What it is: (a) between two sub-workflows joined by an edge, "Pegasus will ensure that the prescript for the child
  sub-workflow, has the path to the cache file generated during the planning of the parent sub workflow"; the cache
  file "is a textual replica catalog that lists the locations of all the output files created in the remote workflow
  execution directory". This "ensures that the datasets from the same workflow run are used" and makes Pegasus "prefer
  them over all other locations in the Replica Catalog". (b) Between a sub-workflow job D and a dependent compute job C
  in the same workflow W, the planner passes D "an output.map file" listing the staging-site location, so D's run also
  transfers the file "to the scratch directory on the staging site for workflow W, in addition to transferring to the
  output site".
- Law: preference rule as quoted; property `pegasus.catalog.replica.cache.asrc true` makes replica selection consider
  the replica catalogue locations too (lines 1044-1048).
- Sizes: example jobs with `-T 5` and `-T 60` arguments (lines 1063, 1074, 1140-1165); no measured size.
- Conditions: "Starting with Pegasus 5.x releases, it is recommended that you list the file dependencies for a
  pegasusWorkflow job as you would do with a normal compute job"; "the sub workflows no longer get passed the cache file
  generated when the planning the enclosing workflow" (lines 1026-1032). The cache passing needs an edge between the
  two sub-workflow jobs (lines 1034-1037). The `asrc` property is "useful in the case, where you are staging out the
  output files to a storage site" (lines 1049-1052).
- Cannot do: not stated.
- Depends on: P38-11.
- Place: 12.3.3, 12.3.3.1, 12.3.3.2, lines 1020-1192.

## P38-15. Failure case: Globus Online endpoint on the submit host with hierarchical workflows (X-243, A16)
- What it is: with a `go://` file server for the local site, "the prescript for the sub workflow failing since it tried
  to do a transfer between GO endpoint and a file URL; which is not supported by Globus Online".
- Law: workaround: "the sharedFileSystem attribute for the sharedScratch directory for the local site is set to True"
  (lines 1228-1230).
- Sizes: none stated.
- Conditions: workflows using Globus Online transfers (lines 1207-1210).
- Cannot do: the second condition of the workaround is cut off in the plain copy ("if you have a compute job in the
  workflow that generates the abstract workflow for", line 1231, then 12.4 begins).
- Depends on: P38-11, P38-12.
- Place: 12.3.5, lines 1206-1231.

## P38-16. Data transfer and cleanup jobs scaled to the width of a level (X-243, A16)
- What it is: transfer settings balance "performance and aggressiveness": transfers fast, but not to "overwhelm data
  services and systems". Since 4.8.0 the default adds transfer and cleanup jobs "based on the number of jobs at a
  particular level of the workflow"; it also sets how many threads a `pegasus-transfer` job may spawn.
- Law: "for every 10 compute jobs on a level of a workflow, one data transfer job( stage-in and stage-out) is created";
  "Cleanup jobs are similarly constructed with an internal ratio of 5" (lines 1239-1244). Threads: property
  `pegasus.transfer.threads` (lines 1251-1253).
- Sizes: ratio 10 compute jobs : 1 transfer job; cleanup ratio 5; DAGMan category defaults (table, lines 1273-1290):
  stage-in 10, stage-out 10, stage-inter (no value in the plain copy), cleanup 4, registration 1 ("for file based RC").
- Conditions: release 4.8.0 and later (line 1238).
- Cannot do: thread default not given in the plain copy.
- Depends on: P38-17 (DAGMan categories).
- Place: 12.4, lines 1232-1253; table lines 1271-1290.

## P38-17. Per-workflow throttling by DAGMan knobs and job categories (X-243, A16)
- What it is: DAGMan "has knobs that can be tuned at a per workflow level" controlling how it releases ready jobs to the
  local HTCondor Schedd: `maxidle`, `maxjobs`, `maxpre`, `maxpost`. Within one workflow, a `category` profile on jobs
  plus `dagman.[CATEGORY-NAME].*` properties limit jobs per type. Pegasus gives its auxiliary jobs default categories.
- Law: per-category limit `dagman.<category>.maxjobs <n>` (lines 1293-1297).
- Sizes: default categories and values (lines 1273-1290): stage-in 10, stage-out 10, stage-inter (none shown), cleanup
  4, registration 1 (file-based RC); sample settings stage-in maxjobs 4, stage-out 1, cleanup 2 (lines 1295-1297).
- Conditions: "DAGMan throttling knobs are per workflow, and don't work across workflows" (lines 1343-1344).
- Cannot do: cross-workflow limits (see P38-19).
- Depends on: none in the text.
- Place: 12.5, lines 1254-1297.

## P38-18. Submit-host and remote-resource throttles of HTCondor (X-243, A16)
- What it is: HTCondor configuration parameters limit submission across all workflows: local-universe jobs (most
  Pegasus auxiliary jobs: createdir, cleanup, registration, data cleanup run there) can, with many workflows, "bring
  down your submit host"; too many globus-job-managers "causes severe load on the head note, possibly making it
  non-functional".
- Law: `START_LOCAL_UNIVERSE` sample `TotalLocalJobsRunning < 20`; `GRIDMANAGER_MAX_JOBMANAGERS_PER_RESOURCE` (gt2
  grid jobs); `GRIDMANAGER_MAX_SUBMITTED_JOBS_PER_RESOURCE = 200, foo.edu, 50, bar.com, 100` meaning all resources 200
  except foo.edu 50 and bar.com 100; per grid type by suffix, `..._CREAM = 300` (lines 1305-1338).
- Sizes: 20 local jobs (sample); job managers default 10 "as of version 8.3.5"; submitted jobs per resource default
  1000 "as of version 8.3.5"; examples 200, 50, 100, 300 (lines 1306-1339).
- Conditions: the gridmanager parameters are "useful when you are doing remote job submissions using HTCondor-G" (lines
  1321-1322, 1340-1341).
- Cannot do: not stated.
- Depends on: none in the text.
- Place: 12.5, lines 1298-1341.

## P38-19. Cross-workflow throttling by HTCondor concurrency limits (X-243, A16)
- What it is: to limit job types across workflows, jobs are given HTCondor concurrency limits; this works only in the
  vanilla universe, so Pegasus's local-universe jobs are moved to the vanilla universe pinned to the submit host
  (`universe` vanilla, `requirements` `(Machine=="submit.example.com")`).
- Law: property `pegasus.condor.concurrency.limits true` (since 4.5.1) attaches limits by job type: stage-in
  `pegasus_transfer.stagein`, stage-out `pegasus_transfer.stageout`, inter-site `pegasus_transfer.inter`, worker package
  staging `pegasus_transfer.worker`, create dir `pegasus_auxillary.createdir`, cleanup `pegasus_auxillary.cleanup`,
  registration `pegasus_auxillary.registration`, set xbit `pegasus_auxillary.chmod`, compute `pegasus_compute` (lines
  1374-1399); needs `condor_config.pegasus` copied into the condor `config.d` directory (lines 1372-1373).
- Sizes: none stated.
- Conditions: "While not possible in all cases" (line 1346); local-universe jobs: "concurrency limits don't work" (lines
  1350-1352).
- Cannot do: "It is not recommended to set limit for compute jobs unless you know what you are doing" (lines 1400-1402).
- Depends on: P38-17, P38-18.
- Place: 12.5.1, lines 1342-1402.

## P38-20. Memory request raised on retry (X-243, A16)
- What it is: for codes whose memory need is usually small but occasionally large, the first try asks for a small limit
  and later tries for a larger one, via an expression on `request_memory` that reads the retry count.
- Law: `ifthenelse(isundefined(DAGNodeRetry) || DAGNodeRetry == 0, 1024, 4096)` (line 1414).
- Sizes: 1 GB first try, 4 GB "for remaining tries" (lines 1412-1413); values 1024 and 4096 (MB) (line 1414).
- Conditions: set as a condor profile, in the example in the site catalogue (lines 1411-1414); relies on DAGMan retries
  (`DAGNodeRetry`).
- Cannot do: not stated.
- Depends on: none in the text.
- Place: 12.6, lines 1403-1414.

## P38-21. Slot partitioning and CPU affinity in HTCondor (X-243, A16)
- What it is: by default Condor "will evenly divide the resources in a machine (such as RAM, swap space and disk space)
  among all the CPUs, and advertise each CPU as its own slot". Slot types divide resources unevenly; a partitionable slot
  "is always unclaimed and dynamically splitted when jobs are started"; cores can be bound to slots.
- Law: `MAX_SLOT_TYPES`; `SLOT_TYPE_N = cpus=..., ram=..., swap=..., disk=...` with N from 1 to MAX_SLOT_TYPES;
  `SLOT_TYPE_N_PARTITIONABLE = True`; `ENFORCE_CPU_AFFINITY = True`; `SLOTn_CPU_AFFINITY=<cpu list>` (lines 1421-1435).
- Sizes: `MAX_SLOT_TYPES = 2`; `SLOT_TYPE_1 = cpus=2, ram=50%, swap=1/4, disk=1/4`; `SLOT_TYPE_N = cpus=1, ram=20%,
  swap=1/4, disk=1/8`; example machine "2 sockets and 6 cores per socket", even cores socket 1, odd socket 2;
  two partitionable slot types of `cpus=6` bound to 0,2,4,6,8,10 and 1,3,5,7,9,11 (lines 1421-1452).
- Conditions: "CPU numbers may vary from machines. Thus you need to verify what is the association for your machine",
  e.g. with `lscpu` (lines 1436-1441).
- Cannot do: full details referred to the Condor Administrator's Manual (lines 1453-1454).
- Depends on: none in the text.
- Place: 12.7, lines 1415-1454.

# X-253 (A23). Deelman et al., "Pegasus, a Workflow Management System for Science Automation", FGCS (preprint of 30 September 2014)

Plain copy: `C:\Users\User\Documents\projects\research-runs\kit-redo-2026-12-07\kit\A-labsched\pegasus2015\text.txt`
(1485 lines; two-column layout, so a line range often holds both columns; "left" and "right" name the column). Read
whole, lines 1-1485, references and acknowledgements included (lines 1177-1485 hold acknowledgements and references
only, beside the end of section 10). Table 1 (lines 1087-1109) is jumbled in the plain copy; its rows were read again
from `pdftotext -raw -f 17 -l 17 paper.pdf` to standard output (no file written) and are given as that extract has
them. Figures 1-16 are images; only their captions and stray labels are in the plain copy. The clustering mechanisms
are written in full under X-243 (P38-2 to P38-8); entries here add only what this text gives differently or beyond.

## P38-22. Abstract workflow separated from the execution environment, mapped by a Mapper (X-253, A23)
- What it is: the user describes a DAG ("nodes represent individual computational tasks and the edges represent data
  and control dependencies"; tasks exchange data "in the form of files"); it is "abstract in that it does not contain
  resource information, or the physical locations of data and executables". The workflow management system on the
  submit host maps it to an executable workflow. Benefits stated: portability across environments, and optimizations
  "at 'compile time' and/or at 'runtime'". Five subsystems: Mapper (generates the executable workflow, finds software,
  data and resources, may restructure, adds data management and provenance jobs); Local Execution Engine (submits jobs
  in dependency order, tracks state, submits ready jobs to the local queue); Job Scheduler (manages individual jobs on
  local and remote resources); Remote Execution Engine (manages one or more tasks, possibly a sub-workflow, on remote
  nodes); Monitoring Component (daemon parsing job and task logs into a workflow database, notifying the user of
  failures, success, completion).
- Law: none stated as a formula; the mapping uses catalogues: Replica Catalog (locations of logical files),
  Transformation Catalog (where executables are installed or stageable), Site Catalog (compute and storage resources)
  (lines 212-216 left, 182-191 right).
- Sizes: "O(million) tasks" workflows (lines 67-68, 89-90); in use "more than twelve years" (line 17); first developed
  2001 (lines 33-34 right).
- Conditions: assumptions: a machine where the system resides, input data across diverse storage, computations across
  distributed heterogeneous platforms (lines 112-117 left, 59-60 right).
- Cannot do: "the workflow being executed looks different to the user than the workflow the user submitted", hence the
  monitoring and debugging work connecting the two (lines 69-76 left).
- Depends on: P38-31 (refinement pipeline), P38-41 (monitoring).
- Place: section 1, section 2, 2.2, lines 25-116, 145-203.

## P38-23. Hierarchical description to bound the Mapper's memory (X-253, A23)
- What it is: a node of a DAX may be another DAX ("workflows of workflows"). Because "many of the optimizations that
  Pegasus applies requires the whole graph in memory, Pegasus needs to parse the entire DAX file before it can start
  mapping"; for large workflows "the Mapper can be inefficient and consumed large amounts of memory. Structuring the
  workflow in a hierarchical fashion solves this problem. The higher-level DAX has a smaller workflow to map. The
  lower-level DAX is managed by another instance of Pegasus at runtime".
- Law: none stated.
- Sizes: CyberShake DAX of 2009 "approached 1GB and containing approximately 830,000 tasks" (lines 132-134 right).
- Conditions: none further stated here (see P38-38).
- Cannot do: not stated.
- Depends on: P38-38.
- Place: 2.1, lines 126-143 (right column).

## P38-24. Ready-job release by DAGMan to the Schedd queue; remote submission by job translation (X-253, A23)
- What it is: the executable workflow is written for the target engine; by default an HTCondor DAG with one submit file
  per job (executable, arguments, environment, how it is submitted). "When jobs are ready to run (their parent jobs have
  completed) DAGMan releases jobs to a local Condor queue that is managed by the Schedd daemon", which manages them
  "through their execution cycle". Through "an extendable built-in job translation interface" the Schedd submits to
  Globus GRAM, CREAM CE or SSH, and so to SLURM, PBS, LSF, SGE.
- Law: release rule: a job is ready when its parent jobs have completed (lines 220-224).
- Sizes: none stated.
- Conditions: HTCondor universes are "execution layouts"; default is the local pool (lines 226-228).
- Cannot do: not stated.
- Depends on: P38-22.
- Place: 2.3, lines 205-233.

## P38-25. Execution environments and the engine each gets (X-253, A23)
- What it is: (a) local serial: "a specialized, lightweight execution engine that simply executes the jobs in serial
  order on the submit host", needing no HTCondor; (b) local parallel: DAGMan and Schedd configured locally; (c) remote:
  DAGMan as engine, Schedd configured for remote submission. Once a workflow runs locally, "users don't have to change
  their codes or DAX generators for remote execution". Environment types: HTCondor pool (machines and submit machines
  under "a common central HTCondor manager"; data on a shared filesystem or moved by HTCondor); HPC cluster (remote,
  usually configured for parallel jobs, usually a shared filesystem for intermediate files); distributed (e.g. OSG:
  heterogeneous, geographically distributed, "does not typically provide a shared filesystem", so the system "has to
  plan data placement and movements according to the tasks' needs"; preferred job management by "HTCondor glideins,
  pilot jobs"; GlideinWMS "overlay a virtual HTCondor pool over the distributed resources"); cloud ("dynamic changes to
  the infrastructure at runtime", e.g. adding or removing VMs; commonly an HTCondor pool over VMs plus object storage
  such as S3; HTCondor "is particularly good at handling resources being added and removed"). Mixed: one workflow
  planned across environments by job requirements (single-core high-throughput to OSG, parallel to XSEDE) and by
  software availability recorded in the Transformation Catalog.
- Law: none stated.
- Sizes: none stated.
- Conditions: as quoted per environment.
- Cannot do: not stated.
- Depends on: P38-24, P38-26 to P38-28.
- Place: 3, 3.1, 3.1.1-3.1.4, lines 235-311.

## P38-26. Single-core remote engine for a clustered job (Pegasus Cluster) (X-253, A23)
- What it is: the mapping between abstract tasks and executable jobs "is many to many", so one job may hold many tasks
  that must be "executed in the right order, monitored, and potentially restarted in case of failures" on the remote
  resource. Pegasus Cluster "is a single-threaded execution engine, which means it runs only one task at the time, and
  that the input to the engine is just an ordered list of tasks. The execution order is determined by the Mapper by
  doing a topological sort on the associated task graph for the clustered job." Advantages stated: "1) more efficient
  execution of short running tasks, and 2) it can reduce the number of data transfers if the tasks it manages have
  common input or intermediate data".
- Law: order = topological sort by the Mapper (lines 335-337 left).
- Sizes: none stated.
- Conditions: usable "in all the supported execution environments" (lines 329-330 left).
- Cannot do: one task at a time (lines 333-334 left).
- Depends on: P38-34 (clustering).
- Place: 3.2, 3.2.1, lines 313-341 (left column).

## P38-27. Per-job small workflow on a node without a shared filesystem (PegasusLite) (X-253, A23)
- What it is: where worker nodes share no filesystem with each other or the staging server, "the Mapper adds data
  transfer nodes to the workflow to move input data to a data staging server associated with the execution site".
  PegasusLite is "deployed on demand when the remote cluster scheduler schedules the job onto a worker node"; it
  "discovers the best directory to run the job in, retrieves the inputs from the data staging server, executes the
  user's tasks, stages out the outputs back to the data staging server and removes the directory that it created".
  "Each job is its own small workflow managed by the PegasusLite engine"; it "enables late binding, or decision making
  at runtime"; jobs "are not limited to run where the data already is located".
- Law: none stated.
- Sizes: none stated.
- Conditions: non-shared filesystem layout (lines 286-291 right); supported remote file systems: iRODS, S3 and
  compatible, HTTP, GridFTP, SRM, SSH (lines 458-460 left).
- Cannot do: "All the tasks are executed sequentially by PegasusLite. For more complex executions that utilize multiple
  cores, we provide an MPI-based engine, PMC" (lines 300-302 right).
- Depends on: P38-29 (data placement), P38-30 (pegasus-transfer).
- Place: 3.2.2, lines 286-302 (right) and 343-346; 3.3 "Non-shared Filesystem", lines 448-460 (left); Figure 5 caption
  line 414, description lines 471-483 (left).

## P38-28. MPI master-worker engine with consumable cores and memory, and a rescue log (PMC) (X-253, A23)
- What it is: developed "to execute large workflows on Petascale systems such as Kraken and Blue Waters where our
  traditional approach of using Condor Glideins did not work": Cray nodes have "a very minimal kernel with almost no
  system tools available, no shared libraries, and only limited IPv4/6 networking support", networking "limited to
  system-local connections over a custom, vendor-specific interconnect", while glideins "depend on a basic set of system
  tools and the ability to make outbound IP network connections". PMC takes a DAG format like DAGMan's, starts one
  master and several workers; "The Master distributes tasks to the worker processes for execution when their DAG
  dependencies are satisfied"; messages by MPI Send and MPI Recv in a text protocol. "PMC considers cores and memory to
  be consumable resources, and can thus handle mixes of single core, multi-threaded, and large memory tasks". "Similar
  to DAGMan, PMC generates a rescue log, which can be used to recover the state of a failed workflow when it is
  resumed."
- Law: dispatch when DAG dependencies are satisfied; cores and memory consumed per task (lines 328-337 right).
- Sizes: none here; CyberShake use in P38-43.
- Conditions: targets HPC architecture (line 323 right).
- Cannot do: "the only limitation being that a task has to have lower resource requirements than a single compute node
  can provide" (lines 336-338 right).
- Depends on: P38-34 (label clustering forms the PMC job: "a single MPI job requesting n nodes and m cores", lines
  653-658).
- Place: 3.2.3, lines 304-340 (right column).

## P38-29. Three data placement modes and their trade-offs (X-253, A23)
- What it is: data is named by logical file names; the Mapper decides where to read inputs (collaborations replicate
  data across the wide area) and where to keep intermediates; results are staged to the user's location. Criteria set
  for the refactored data management: "1. Allow for late binding of tasks and data. Tasks are mapped to compute
  resources at runtime based on resource availability. A task can discover input data at runtime, and possibly choose
  to stage the data from one of many locations. 2. Allow for an optimized static binding of tasks and data if the
  scientist has only one compute resource selected, and there is an appropriate filesystem to use. 3. Support access to
  filesystems and object stores using a variety of protocols and security mechanisms." Pegasus 4.0 added planning
  against remote object stores. Modes: Shared Filesystem ("an efficient approach but limits the execution of the
  workflow to nodes, which have the shared filesystem mounted. It can also have scalability limitations for large-scale
  workflows"); Non-shared Filesystem (P38-27); HTCondor I/O (HTCondor stages listed inputs and outputs; "simple to set
  up", "data transfer status/failures are tied directly to job execution"; downside "a more limited number of protocols
  ... and less flexibility in the data placement decisions"). The "main concept" is "to be able to place the data
  staging element anywhere in the execution environment"; on a shared-filesystem cluster Pegasus removes staging to and
  from a staging element and has tasks "do POSIX based I/O directly against the shared filesystem".
- Law: none stated.
- Sizes: none stated.
- Conditions: early versions supported only shared filesystems (lines 436-438 left).
- Cannot do: as quoted per mode.
- Depends on: P38-27, P38-30.
- Place: 3.3, lines 343-346 and 416-451 (both columns), 461-469 (left), 485-491 (left), 445-451 (right); Figure 6
  caption lines 513-514.

## P38-30. Transfer planning separated from transfer execution (pegasus-transfer) (X-253, A23)
- What it is: "a clean separation between the Mapper deciding what files need to be transferred when, and how those
  transfers are executed". pegasus-transfer runs on the submit host or on the remote resource; it gets a list of
  transfers and credentials, "detects the availability of command line tools" (globus-url-copy, wget, pegasus-s3).
  When source and destination protocols differ so that no single tool can do the transfer, it "will break the transfer
  up into two steps", via a temporary file. "This flexibility allows the Mapper to concentrate on planning for the
  overall efficiency of the workflow, without worrying about transfer details, which can come up at runtime." Retries
  and fallback in P38-40.
- Law: none stated.
- Sizes: none stated.
- Conditions: as quoted.
- Cannot do: not stated.
- Depends on: P38-29.
- Place: 3.3, lines 453-476 (right column).

## P38-31. Compile-time refinement pipeline with pluggable steps (X-253, A23)
- What it is: the Mapper turns the abstract workflow into the executable one "through a series of graph refinement steps
  performed on the underlying DAG"; Figure 7 names the steps: Data Reuse, Site Selection, Task Clustering, Replica
  Selection, Transfer Refiner, Directory Creation and File Cleanup, Remote Workflow Engine, Code Generation (to Shell or
  HTCondor DAGMan workflow), and the sections 4.1-4.7 follow that order. "The Mapper has a pluggable architecture that
  allows Pegasus WMS to support a variety of backends and strategies for each step in the refinement pipeline."
- Law: the order of Figure 7 and sections 4.1-4.7.
- Sizes: example "a diamond-shaped six node input workflow" (Figure 8) (lines 554-556 left).
- Conditions: none stated.
- Cannot do: not stated.
- Depends on: P38-32 to P38-37.
- Place: 4, lines 494-557; Figure 7 labels lines 517-546; Figure 8 lines 581-618.

## P38-32. Data reuse: workflow reduction by existing outputs, cascading like make (X-253, A23)
- What it is: "when Pegasus receives a workflow description, it checks whether the desired data are already computed
  and available" via the Replica Catalog. "If any of these files exist, then the Mapper can remove the jobs that would
  generate that data from the workflow. The Mapper can also reason, whether removal of a node in the workflow results in
  a cascaded removal of the other parent nodes, similar to the tool 'make'". If all workflow outputs exist, all compute
  nodes are removed and only stage-out and registration nodes added. Example: f.d exists, so Task D and by extension
  Task B need not run, a stage node for f.d is added; "Task A still needs to execute because file f.a is needed by Task
  C."
- Law: a job is removed when its outputs exist; parents are removed in cascade when no remaining job needs them (stated
  as the cascade and the example, lines 564-578 left, 517-519 right).
- Sizes: none stated.
- Conditions: "Data reuse is optional" (line 520 right).
- Cannot do: "In some cases it is actually more efficient to recompute the data than access it" (lines 520-521 right).
- Depends on: Replica Catalog; P38-40 (replanning uses it).
- Place: 4.1, lines 559-578 (left), 517-521 (right).

## P38-33. Site selection strategies (X-253, A23)
- What it is: the Site Selector maps jobs of the reduced workflow to candidate sites; strategies "Random, Round Robin,
  and HEFT"; external site selectors plug in "using a standard file-based interface". Sites without pre-installed
  executables can be chosen "as long as the user has stageable binaries cataloged in the Transformation Catalog and the
  executable is compatible with the execution site's architecture".
- Law: none stated (HEFT named, reference [59], not given).
- Sizes: none stated.
- Conditions: as quoted.
- Cannot do: not stated.
- Depends on: P38-31.
- Place: 4.2, lines 523-542 (right column).

## P38-34. Task clustering as given in the paper (X-253, A23; same mechanisms as P38-2 to P38-5)
- What it is: "High communication overhead and queuing times at the compute resource schedulers are common problems";
  clustering copes "with the low performance of short running tasks, i.e. tasks that run for a few minutes or seconds".
  Tasks are grouped "into coarse-grained tasks to reduce the cost of data transfers when grouped tasks share input data,
  and save queuing time when resources are limited". Level-, runtime- and label-based clustering. Differences from the
  manual: `clusters.size` "specifies the maximum number of tasks in a single clustered job"; `clusters.num` "the allowed
  number of clustered jobs per horizontal level and per site". Runtime-based: level-based "is suitable for grouping
  tasks with similar runtimes" but with high variance "may perform poorly"; two strategies "for balanced runtime
  clustering" (bin packing up to `maxruntime`; fixed number of jobs with runtime spread evenly); "Task runtime estimates
  are provided by the user or a runtime prediction function". Label-based: "any clustering scheme can be implemented
  using an appropriate labeling program"; a labelled sub-graph becomes "a single MPI job requesting n nodes and m cores
  on the remote cluster" under PMC.
- Law: as P38-2 to P38-4.
- Sizes: "This technique can improve as much as 97% of the workflow completion time [64]" (lines 557-558 right);
  Figure 9 example: clusters.size 3 for B, 2 for C (lines 620-640).
- Conditions: effectiveness of balanced clustering "evaluated in [65, 66]" (lines 635-636 right), not given here.
- Cannot do: as quoted for level-based with high variance.
- Depends on: P38-26, P38-28.
- Place: 4.3, lines 544-577 (right), 620-657 (right), 658 (left); Figures 9 and 10, lines 620-657.

## P38-35. Replica selection and stage jobs clustered per level (X-253, A23)
- What it is: the Mapper looks up input locations and adds stage-in jobs to a directory on the job's data staging site
  (shared filesystem of the site, or a nearby SRM or S3); stage-in may symlink existing data. With several replicas a
  Replica Selector chooses: "preferring datasets already present on the target execution site, preferring sites that
  have good bandwidth to the execution site, randomly selecting a replica, or using a user provided ranking for the
  URLs, which match a certain regular expression". Stage-out and registration nodes are added; outputs may be registered
  for later reuse. Stage nodes "don't have a one-to-one mapping with the compute jobs. The Mapper by default creates a
  cluster of data stage-in or stage-out nodes per level of the workflow ... to ensure that for large workflows, the
  number of transfer jobs executing in parallel don't overwhelm the remote file servers by opening too many concurrent
  connections"; configurable, by a Transfer Refiner.
- Law: one cluster of stage-in or stage-out nodes per level by default (lines 699-701 left).
- Sizes: none stated.
- Conditions: replica catalogue as a file, a database, or a distributed registration system such as LIGO's (lines
  666-669 left).
- Cannot do: not stated.
- Depends on: P38-31, P38-32.
- Place: 4.4, lines 660-705 (left column).

## P38-36. Directory creation and cleanup during the run, with cleanup jobs clustered per level (X-253, A23)
- What it is: each transfer node is tied to a unique directory on a staging site, created by added nodes. The optional
  cleanup refiner adds nodes that remove data "when it is no longer required by the workflow", reducing "the peak
  storage requirements". Cleaning only at the end "may not be effective for data-intensive workflows as the peak storage
  used during the workflow may exceed the space available". The Mapper "analyzes the underlying graph and file
  dependencies and adds data cleanup nodes"; staged inputs "can be safely deleted once the jobs that require this data
  have successfully completed"; outputs deleted once "successfully staged back". The first version "was aggressive ...
  in the worst case each compute job can have a cleanup job associated with it. However, this had the unintended side
  effect of increasing the workflow runtime, as the number of jobs that needed to be executed doubled"; cleanup jobs are
  now clustered with level-based clustering. Users may provide their own cleanup algorithm.
- Law: a file is removable after all jobs that need it have completed successfully (inputs) or after successful
  stage-out (outputs) (lines 690-695 right); "By default, the Mapper adds 2 cleanup jobs per level of the workflow"
  (lines 703-705 right).
- Sizes: 2 cleanup jobs per level; UCLA genomics case: per-user scratch 15 TB, peak storage of a single hierarchical
  workflow "around 50 TB", final outputs "about 5-10 TB" (lines 705-711 right).
- Conditions: lack of disk space "often the case when scientists are trying to execute large workflows on local campus
  resources or shared computational grids such as OSG" (lines 672-677 right).
- Cannot do: not stated.
- Depends on: P38-34 (level-based clustering), P38-35.
- Place: 4.5, lines 707-719 (left), 658-713 (right).

## P38-37. Remote engine selection (several per job) and code generation (X-253, A23)
- What it is: for a clustered job the Mapper associates an engine able to run a collection of tasks (PMC or Pegasus
  Cluster); jobs on a site without a shared filesystem get PegasusLite; "the Mapper can associate multiple remote
  workflows engines with a single job" (PegasusLite moves data, Pegasus Cluster or PMC runs the tasks). Code generators:
  HTCondor (default: DAG file and submit files with code for the remote engines, "supporting workload delegation to the
  remote resources") and Shell (a script run on the submit host); other DAG executors can be supported (GRMS
  integration).
- Law: none stated.
- Sizes: none stated.
- Conditions: as quoted.
- Cannot do: not stated.
- Depends on: P38-26 to P38-28.
- Place: 4.6, 4.7, lines 715-733, 735-769 (left).

## P38-38. Interleaved mapping and execution; just-in-time planning of sub-workflows (X-253, A23)
- What it is: "The majority of the optimizations ... takes place in the mapping step"; "the Mapper knows the full
  structure of the workflow and can make well-informed decisions"; for knowledge acquired at runtime "The general
  Pegasus solution for runtime optimizations is to use hierarchical workflows". Sub-workflow jobs are "wrapped by
  Pegasus Mapper instances" invoked "only when the sub workflow nodes are executed by the DAGMan instance managing the
  workflow containing these nodes". Example: DAX A with tasks A1-A4, A3 a sub-workflow holding sub-workflows B3 and B4;
  A3 is mapped only when DAGMan reaches it ("will be mapped only when A1 finishes execution"). Reason: "resource and data
  availability can change over time ... by the time a component finishes execution, the data locations may have changed
  as well as the availability of the resources. Choices made ahead of time even if still feasible may be poor." A new
  Pegasus instance makes "just-in-time decisions", adapting sub-workflows if resources come online or disappear.
- Law: expansion "ends when a DAX with only compute jobs is encountered" (Figure 11 caption, lines 755-756).
- Sizes: "The majority of workflows we see, use a single level of expansion, where only the top level of the workflow
  has sub workflow nodes" (lines 760-764 right).
- Conditions: "our implementation covers arbitrary levels of expansion" (lines 759-761 right).
- Cannot do: not stated.
- Depends on: P38-23.
- Place: 5, 5.1, 5.2, lines 771-797 (left), 758-786 (right); Figure 11 lines 722-756.

## P38-39. Dynamic structure by a data-discovery step that writes the sub-workflow (X-253, A23)
- What it is: when "the workflow structure cannot be fully determined ahead of time", part of it is generated during
  the run: "workflows, which contain a data discovery step, and what data is found will determine the structure of the
  reminding parts". Galactic Plane: "a super-workflow of a set of 1,001 Montage workflows"; the top level queries a
  datafind service for input FITS images, then creates a Montage sub-workflow for them.
- Law: none stated.
- Sizes: 1,001 data-find tasks and sub-workflows (Figure 12 caption, lines 828-829; line 832); data find step "Runs for
  45 minutes" (line 805, figure label).
- Conditions: none stated.
- Cannot do: not stated.
- Depends on: P38-38.
- Place: 5.3, lines 788-797 (right), 831-837 (left); Figure 12 lines 799-829.

## P38-40. Failure handling at several levels: job retry, transfer retry with fallback, rescue DAG, replanning (X-253, A23)
- What it is: "failures are to be expected"; handled at multiple levels on top of DAGMan and HTCondor. (a) Job retry: a
  failed node is "automatically retried/resubmitted by HTCondor DAGMan" through "a job retry count with each job in the
  DAGMan file", handling "transient errors such as a job being scheduled on a faulty node ... or errors occurring because
  of job disconnects due to network errors". (b) Data movement: pegasus-transfer "implements file transfer retries and it
  can vary the grouping of the given transfers, and the command line arguments": first attempt passes `-parallel 6` to
  globus-url-copy; parallel connections "can easily fail if there are firewalls in the way"; after a failure it removes
  `-parallel 6` "and try the safer, but slower single connection transfer". (c) Rescue DAG: "If the number of failures
  for a job exceeds the set number of retries, then the job is marked as a fatal failure that leads the workflow to
  eventually fail. When a DAG fails, DAGMan writes out a rescue DAG that is similar to the original DAG but the nodes
  that succeeded are marked done"; resubmission restarts "from the point of failure", for errors such as "incorrectly
  compiled codes, faulty application executables, remote clusters being inaccessible". (d) Replanning: the remaining
  computation can be moved to another resource; it uses data reuse ("outputs are registered back in the data catalog as
  they are generated"; the workflow is pruned "similar to what 'make' does"); intermediates are shipped by stage-in nodes
  added at replanning; also for user errors in the description ("wrong arguments", "incorrect underlying DAG structure
  resulting in jobs being launched when not all its inputs are present"). (e) "In hierarchical workflows, when a
  sub-workflow fails and it is automatically retried, the mapping step is automatically executed and a new mapping is
  performed."
- Law: fatal when failures exceed the retry count (lines 815-817 right); rescue DAG marks succeeded nodes done (lines
  818-820 right).
- Sizes: `-parallel 6` (lines 807, 811 right).
- Conditions: as quoted.
- Cannot do: not stated.
- Depends on: P38-32, P38-38.
- Place: 6, lines 839-858 (left), 799-849 (right).

## P38-41. Monitoring from three logs into a database; failure diagnosis (X-253, A23)
- What it is: three logs: the Mapper log (relates tasks to jobs, since "there is often not a one to one mapping"; can
  give provenance of results and of the mapping itself); the DAGMan log `dagman.out` ("in near real-time", status of each
  job and its pre- and post-scripts); kickstart records (every job is launched by `pegasus-kickstart`, which writes an
  XML record on stdout brought back by HTCondor at job completion, successful or not: arguments, exit code, start time,
  duration, host, directory, stdout and stderr, environment, machine architecture, OS, cores, memory). pegasus-monitord,
  started automatically with the workflow, normalises them into a relational database, SQLite in the submit directory
  by default (MySQL supported; SQLite chosen so a full database is not a prerequisite). pegasus-analyzer prints a summary
  of succeeded and failed jobs and, per failed job, last known state, kickstart information, file locations, and captured
  stdout and stderr. A web dashboard shows workflows, run statistics (jobs completed, failed, walltime), Gantt charts and
  pie charts by count and runtime.
- Law: none stated.
- Sizes: none stated.
- Conditions: kickstart wraps "all the jobs" "Regardless of the remote execution engine" (lines 873-876 right).
- Cannot do: export to the provenance community standard is future work (lines 911-914 right).
- Depends on: P38-22.
- Place: 3.4, lines 478-492 (right); 7.2, lines 902-924 (left), 862-924 (right), 927-940 (left); Figures 13-14.

## P38-42. Composition by programming-language APIs; portable-code guidelines; nightly end-to-end tests (X-253, A23)
- What it is: workflows are composed through DAX APIs in Java, Python and Perl; the format is kept simple ("resisted
  the urge to introduce complicated constructs"); a GUI is held by the authors to make complex workflows harder ("if
  those constructs are not what the scientist needs, new constructs have to be defined"). Code written for local
  environments fails remotely (hard-coded paths, assumed installs); guidelines for portable code include "propagating
  exitcode from wrapper scripts, providing arguments for input and output file locations". Because "changes made for one
  particular infrastructure often broke compatibility with others" and new middleware versions broke compatibility, an
  automated Bamboo infrastructure "runs nightly unit tests, and end-to-end workflow tests". Pegasus auxiliary
  executables are deployed with the executable workflow (4.x) so non-shared deployments need no install on workers.
- Law: none stated.
- Sizes: nightly (lines 945-946 right).
- Conditions: none stated.
- Cannot do: not stated.
- Depends on: none.
- Place: 7.1, lines 862-900 (left); 7.3, 7.4, lines 927-975 (right), 982-986 (left).

## P38-43. CyberShake at scale: hierarchy split for planning memory, PMC clustering, sizes per study (X-253, A23)
- What it is: a hazard curve per location in two phases: (1) a 3D mesh "of approximately 1.2 billion elements" and a
  pair of wave propagation simulations producing strain Green tensors, "typically run on 4,000 processors"; (2)
  contributions "from over 400,000 different earthquakes", "loosely coupled, short-running serial tasks"; "To produce a
  hazard map for Southern California, over 100 million of these tasks must be executed". Represented as hierarchical
  workflows: RunManager job, phase one as one workflow, "the second-phase tasks are split up into multiple workflows, to
  reduce the memory requirements of planning", data back to SCEC storage, database population, RunManager again.
  Phases were once separate workflows so they "could be executed on different computational resources"; now all are
  sub-workflows of one outer workflow per location. Since study 2.2, PMC runs the high-throughput tasks on petascale
  machines, and "PMC's I/O forwarding feature to reduce the number of output files by a factor of 60". Figure 16: per
  site per SGT pair, Seismogram Workflows 1 to 8, each a PMC clustered job of seismogram_psa tasks "1 - 53000".
- Law: none stated.
- Sizes (text, lines 1031-1045 right): Study 13.4, Spring 2013: 1,144 locations = 1,144 top-level workflows;
  "Approximately 470 million tasks" on TACC Stampede "over 739 hours, averaging a throughput of 636,000 tasks per hour";
  "PMC's clustering resulted in only about 22,000 jobs being submitted to the Stampede batch scheduler"; 45 TB managed,
  12 TB staged back. Output files reduced by a factor of 60. Study 14.2 used CPUs and GPUs. Table 1 rows (from the raw
  PDF extract; columns Study, Year, Geographic sites, Tasks (million), Machine, Makespan (hours), Max cores, Core hours
  (million), Jobs, Files produced (million), Data): #0.5, 2008, 9, 7.5, NCSA Mercury, 528, 800, 0.44, 22 (glideins),
  7.5, 90GB. #1.0, 2009, 223, 192, TACC Ranger, 1,314, 14,544, 6.9, 3,952 (Ranger) / 3.9 million (Condor), 190, 10.6TB.
  #1.4, 2011-2012, 90, 112, USC HPCC and TACC Ranger, 4,824, N/A, N/A, N/A, 112, 4TB. #2.2, 2012-2013, 217, N/A, USC HPCC
  and NICS Kraken, 2,976, N/A, N/A, N/A, N/A, N/A. #13.4, 2013, 1,132, 470 and N/A, TACC Stampede and NCSA Blue Waters,
  716, 17,600 and 128,000, 1.4 and 10.8, 21,912 and N/A, 16 and 2,264, 12.3TB and 43TB. #14.2, 2014, 1,144, 99.9, NCSA
  Blue Waters, 342, 295,040, 15.8, 29,796 (Blue Waters) / 100,707 (Condor), 16, 57TB. The text's figures for 13.4 (1,144
  locations, 739 hours, about 22,000 jobs) and the table's (1,132 sites, 716 hours, 21,912 jobs) differ as printed; the
  pairing of two values with two machines in row 13.4 is as the extract lists them, not stated by the text. The table
  "indirectly shows the clustering used: the number of tasks in the original workflow and the number of jobs generated by
  Pegasus" (lines 1023-1025 right).
- Conditions: "In some cases, the data was not fully captured and is indicated at N/A" (lines 1027-1029 right).
- Cannot do: a study "encompasses hundreds or thousands of independent workflows" that "could contain up to half a
  billion tasks, making it impractical to consolidate the workload into a single workflow"; management "would simplify
  ... if workflow tools supported the concept of an ensemble, or a group of workflows", executed and monitored as a group
  "without requiring external tools (e.g. RunManager)" (lines 1047-1050 right, 1112-1120 left). A service for ensembles
  is future work (lines 1197-1199 left).
- Depends on: P38-23, P38-28, P38-34, P38-38.
- Place: 8, lines 977-1050 (both columns), 1112-1120 (left); Figures 15-16 lines 1024-1085; Table 1 lines 1087-1109
  (and the raw extract of PDF page 17).

## P38-44. Other systems' mechanisms named in related work (X-253, A23)
- What it is (as the text states each): Taverna: specification compiled into "a multi-threaded object model", data
  passed by local method invocations between processor objects; activities may be sub-workflows. DIET: two modes, "one
  in which it defines a complete scheduling of the workflow (ordering and mapping), and one in which it defines only an
  ordering", mapping then done by the client "using a master agent to find the server". Askalon and Moteur: XML or
  built-in languages with looping and branching; Moteur: data-driven transparent parallelism, arrays, conditional and
  loop structures, asynchronous execution; "the complexity of their workflow language can limit scalability and
  adoption". Kepler: Actors with Ports exchanging Tokens; a Director sets the model of computation (Synchronous Data
  Flow, Process Network). Nimrod and Nimrod/K: declarative parametric modelling, enumeration, fractional factorial
  design, optimisation; "does not provide task clustering". Makeflow: Make-like rules; "able to reduce the workflow if
  output data already exists. It also maintains a transaction log to recover from failures"; "only simple shared file
  system data management". Wings: semantic reasoning generating Pegasus workflows from ontologies. Tez and Oozie: for
  MapReduce environments.
- Law: none stated.
- Sizes: Pegasus scalability stated as "hundreds of millions of tasks" (lines 1168-1169 right).
- Conditions: none stated.
- Cannot do: as quoted per system.
- Depends on: none.
- Place: 9, lines 1122-1174 (both columns).

# X-261 (A26, configuration). Apache Spark 4.3.0 documentation, "Spark Configuration"

Plain copy: `C:\Users\User\Documents\projects\research-runs\kit-redo-2026-12-07\kit\A-labsched\spark\configuration.txt`
(5866 lines). A reference table of properties (name, default, meaning, version since). Entries group the properties by
the mechanism they govern; every default is the text's. The speculation entry (P38-71) is the one the text was fetched
for. `job-scheduling.txt` beside it is not part of X-261 and was not read.

## P38-45. Configuration sources and their precedence (X-261, A26)
- What it is: three places configure the system: Spark properties (SparkConf or Java system properties), environment
  variables (per machine, `conf/spark-env.sh`), logging (`log4j2.properties`). Properties can be supplied at runtime by
  spark-submit flags, `--conf`, a properties file, or `conf/spark-defaults.conf`.
- Law: "Properties set directly on the SparkConf take the highest precedence, then those through --conf flags or
  --properties-file passed to spark-submit or spark-shell, then options in the spark-defaults.conf file"; renamed keys:
  "the older key names are still accepted, but take lower precedence than any instance of the newer key" (lines 176-181).
  With `--properties-file`, spark-defaults.conf is not loaded "unless another parameter --load-spark-defaults is
  provided" (lines 172-174).
- Sizes: `local[2]` "two threads - which represents 'minimal' parallelism, which can help detect bugs that only exist
  when we run in a distributed context" (lines 105-106).
- Conditions: deploy-related properties (e.g. `spark.driver.memory`, `spark.executor.instances`) "may not be affected
  when setting programmatically through SparkConf in runtime", so set them by file or command line; runtime-control
  properties (e.g. `spark.task.maxFailures`) can be set either way (lines 183-188). The UI's Environment tab shows only
  explicitly set values (lines 192-195).
- Cannot do: not stated.
- Depends on: none.
- Place: lines 85-195.

## P38-46. Driver-side limit on collected results (X-261, A26)
- What it is: total serialized results of all partitions for one action (e.g. collect) are capped; "Jobs will be
  aborted if the total size is above this limit"; a high limit "may cause out-of-memory errors in driver".
- Law: abort when total size > `spark.driver.maxResultSize`; "Should be at least 1M, or 0 for unlimited".
- Sizes: default 1g.
- Conditions: depends on `spark.driver.memory` and JVM object overhead.
- Cannot do: not stated.
- Depends on: none.
- Place: lines 220-230.

## P38-47. Container memory sized as heap plus an overhead fraction (X-261, A26)
- What it is: non-heap overhead per driver or executor ("VM overheads, interned strings, other native overheads")
  "tends to grow with the container size (typically 6-10%)".
- Law: `memoryOverhead` default = "driverMemory * spark.driver.memoryOverheadFactor, with minimum of
  spark.driver.minMemoryOverhead" (same for executors, lines 351-352); container maximum = sum of `memoryOverhead` and
  `memory` (driver, lines 256-258); for executors the sum of `memoryOverhead`, `memory`, `memory.offHeap.size` and
  `pyspark.memory` (lines 360-363). Factor ignored when overhead is set directly.
- Sizes: factor 0.10; 0.40 "for Kubernetes non-JVM jobs" because "such tasks commonly fail with 'Memory Overhead
  Exceeded' errors. This preempts this error with a higher default" (lines 276-279, 381-384); minimum overhead 384m
  (lines 262-263, 367-368); driver and executor memory 1g, executor minimum 450m (lines 232-233, 326-331).
- Conditions: YARN and Kubernetes (lines 252, 356). PySpark memory limit depends on Python's resource module; "Windows
  does not support resource limiting and actual resource is not limited on MacOS" (lines 345-347).
- Cannot do: not stated.
- Depends on: none.
- Place: lines 232-387.

## P38-48. Application failure after too many executor failures (X-261, A26)
- What it is: executor failures are counted towards failing the application; failures older than an interval stop
  counting.
- Law: `spark.executor.maxNumFailures` default "numExecutors * 2, with minimum of 3"; `failuresValidityInterval`:
  "Interval after which executor failures will be considered independent and not accumulate towards the attempt count".
- Sizes: as stated; interval default none.
- Conditions: "only takes effect on YARN and Kubernetes".
- Cannot do: not stated.
- Depends on: none.
- Place: lines 592-607.

## P38-49. Driver restart and driver timeout (X-261, A26)
- What it is: `spark.driver.supervise` "restarts the driver automatically if it fails with a non-zero exit status";
  `spark.driver.timeout` terminates the driver "with the exit code 124 if it runs after timeout duration".
- Law: as quoted; timeout 0 = infinite.
- Sizes: supervise false; timeout 0min.
- Conditions: supervise "Only has effect in Spark standalone mode"; timeout requires the plugin
  `org.apache.spark.deploy.DriverTimeoutPlugin`.
- Cannot do: not stated.
- Depends on: none.
- Place: lines 482-498.

## P38-50. Graceful decommission with block migration (X-261, A26)
- What it is: when enabled, "Spark will try its best to shut down the executor gracefully", migrating RDD blocks and
  shuffle blocks to a remote executor; with dynamic allocation an executor is decommissioned "instead of killing".
  Fallback storage receives blocks when no executor can.
- Law: shuffle migration "Requires a migratable shuffle resolver (like sort based shuffle)" (lines 2297-2298); a
  receiver past `shuffleBlocks.maxDiskSize` rejects remote shuffle blocks, "and if there are no other executors
  available for migration then shuffle blocks will be lost unless spark.storage.decommission.fallbackStorage.path is
  configured" (lines 2334-2337).
- Sizes: decommission false by default; signal PWR; shuffle migration threads 8 (lines 2302-2305); killInterval,
  forceKillTimeout none ("should be set to a high value ... as low values will prevent block migrations from having
  enough time to complete", lines 580-581).
- Conditions: `spark.storage.decommission.enabled` must be on for migration (line 565); fallback storage "should be
  managed by TTL because Spark will not clean it up" unless cleanUp is true (lines 2320-2327).
- Cannot do: as quoted.
- Depends on: P38-77 (dynamic allocation).
- Place: lines 559-590, 2287-2339.

## P38-51. Throttling of shuffle fetches (X-261, A26)
- What it is: each reduce task fetches map outputs from many hosts; limits bound memory per task and inbound load per
  node.
- Law and sizes: `spark.reducer.maxSizeInFlight` 48m, "a fixed memory overhead per reduce task" (lines 1011-1017);
  `maxReqsInFlight` Int.MaxValue: as hosts increase, "very large number of inbound connections to one or more nodes,
  causing the workers to fail under load" (lines 1021-1027); `maxBlocksInFlightPerAddress` Int.MaxValue: many blocks
  from one address "could crash the serving executor or Node Manager" (lines 1031-1038);
  `spark.shuffle.maxChunksBeingTransferred` Long.MAX_VALUE: "new incoming connections will be closed when the max number
  is hit. The client will retry ... if those limits are reached the task will fail with fetch failure" (lines
  1198-1205); `spark.network.maxRemoteBlockSizeFetchToMem` 200m: larger blocks go to disk "to avoid a giant request takes
  too much memory" (lines 2547-2554); accept queues `spark.shuffle.io.backLog` -1 (OS default) and `spark.rpc.io.backLog`
  64 "so that incoming connections are not dropped" (lines 1125-1133, 2486-2491).
- Conditions: maxBlocksInFlightPerAddress "especially useful ... when external shuffle is enabled" (line 1037).
- Cannot do: not stated.
- Depends on: P38-52.
- Place: lines 1011-1040, 1125-1133, 1198-1207, 2486-2491, 2547-2556.

## P38-52. Retries of shuffle fetches and of shuffle-service registration (X-261, A26)
- What it is: "Fetches that fail due to IO-related exceptions are automatically retried"; "This retry logic helps
  stabilize large shuffles in the face of long GC pauses or transient network connectivity issues".
- Law: "The maximum delay caused by retrying is 15 seconds by default, calculated as maxRetries * retryWait" (lines
  1120-1121).
- Sizes: `spark.shuffle.io.maxRetries` 3; `retryWait` 5s; registration timeout 5000 ms, `registration.maxAttempts` 3
  (lines 1253-1263); connection timeouts default to `spark.network.timeout` (lines 1137-1149).
- Conditions: Netty only (lines 1093, 1120).
- Cannot do: not stated.
- Depends on: none.
- Place: lines 1090-1123, 1137-1151, 1253-1265.

## P38-53. External shuffle service: shuffle files outlive their executors (X-261, A26)
- What it is: "This service preserves the shuffle files written by executors e.g. so that executors can be safely
  removed, or so that shuffle fetches can continue in the event of executor failure". It can delete shuffle blocks of
  deallocated executors when no longer needed ("Without this enabled, shuffle data on executors that are deallocated
  will remain on disk until the application ends"), and can serve disk-persisted RDD blocks, so that executors holding
  only such blocks count as idle for dynamic allocation.
- Law: none stated.
- Sizes: disabled by default; port 7337; index cache 100m; removeShuffle true; db backend ROCKSDB.
- Conditions: "must be set up in order to enable it" (line 1158).
- Cannot do: not stated.
- Depends on: P38-77.
- Place: lines 1153-1196, 1345-1367.

## P38-54. Detection of corrupted blocks, with retry and stage re-run (X-261, A26)
- What it is: fetched shuffle blocks are checked for corruption; per-partition checksums are stored with map output so
  that on corruption "Spark will try to diagnose the cause (e.g., network issue, disk issue, etc.)"; broadcasts may carry
  a checksum.
- Law: with `detectCorrupt.useExtraMemory`, "Any IOException thrown will cause the task to be retried once and if it
  fails again with same exception, then FetchFailedException will be thrown to retry previous stage" (lines 1291-1293).
- Sizes: detectCorrupt true; useExtraMemory false; checksum true, ADLER32 (CRC32, CRC32C allowed); broadcast checksum
  true "at the cost of computing and sending a little more data" (lines 2145-2150).
- Conditions: none stated.
- Cannot do: not stated.
- Depends on: P38-74 (stage attempts).
- Place: lines 1281-1295, 1329-1343, 2145-2152.

## P38-55. Accurate size recording for large and skewed shuffle blocks (X-261, A26)
- What it is: compressed map statuses approximate block sizes; blocks above a threshold, or skewed, are recorded
  exactly, which "helps to prevent OOM by avoiding underestimating shuffle block size".
- Law: skewed if size > `accurateBlockSkewedFactor` x median block size or > `accurateBlockThreshold` (lines 1244-1246).
- Sizes: threshold 100 * 1024 * 1024 bytes; factor -1.0 (disabled); recommended equal to
  `spark.sql.adaptive.skewJoin.skewedPartitionFactor`.
- Conditions: none stated.
- Cannot do: not stated.
- Depends on: none.
- Place: lines 1232-1251.

## P38-56. Python worker reuse and bounded idle pool (X-261, A26)
- What it is: reused Python workers avoid a fork per task, and a large broadcast "will not need to be transferred from
  JVM to Python worker for every task". Idle workers are capped, "least-recently used workers are evicted first".
- Law: LRU eviction above N idle workers (lines 875-877); aggregation memory above 512m spills to disk (lines 852-858).
- Sizes: reuse true; idle pool unbounded unless set; `spark.python.worker.memory` 512m.
- Conditions: none stated.
- Cannot do: not stated.
- Depends on: none.
- Place: lines 852-897.

## P38-57. Event log and bounded memory of the UI (X-261, A26)
- What it is: events are logged per application (sub-directory per application) for reconstructing the UI after the
  run; log files roll at a size; the UI and status APIs keep a bounded number of finished items "before garbage
  collecting".
- Law: retained counts are "a target maximum, and fewer elements may be retained in some circumstances" (lines 1580,
  1588, 1596).
- Sizes: event log off by default, dir `file:///tmp/spark-events`, rolling true at 128m, buffer 100k, codec zstd;
  retainedJobs 1000, retainedStages 1000, retainedTasks 100000 per stage, retained executors, drivers, SQL executions,
  batches 1000, dead executors 100; timeline maxima: executors 250, jobs 500, stages 500, tasks 1000; live UI update
  100ms, min flush 1s; console progress for stages "longer than 500ms", update 200 ms.
- Conditions: block-update logging "will increase the size of the event log considerably" (line 1377).
- Cannot do: not stated.
- Depends on: none.
- Place: lines 1373-1471, 1552-1567, 1576-1598, 1651-1724, 1754-1787.

## P38-58. Unified memory regions for execution and storage (X-261, A26)
- What it is: one region of the heap serves execution and storage; a part of storage is immune to eviction.
- Law: region = `spark.memory.fraction` x (heap space - 300MB); "The lower this is, the more frequently spills and
  cached data eviction occur"; `storageFraction` = storage memory immune to eviction as a fraction of that region; "The
  higher this is, the less working memory may be available to execution and tasks may spill to disk more often".
- Sizes: fraction 0.6; storageFraction 0.5; off-heap off, size 0; unroll threshold 1024 * 1024.
- Conditions: "Leaving this at the default value is recommended" (lines 2019-2020, 2032).
- Cannot do: off-heap size "has no impact on heap memory usage" (line 2049).
- Depends on: none.
- Place: lines 2013-2070.

## P38-59. Proactive re-replication of cached blocks (X-261, A26)
- What it is: "Cached RDD block replicas lost due to executor failures are replenished if there are any existing
  available replicas. This tries to get the replication level of the block to the initial number."
- Law: as quoted. Sizes: enabled (true). Conditions: an existing replica must remain. Cannot do: not stated.
- Depends on: none.
- Place: lines 2072-2079.

## P38-60. Context cleaner and periodic garbage collection (X-261, A26)
- What it is: the cleaner "triggers cleanups only when weak references are garbage collected"; in long-running
  applications with little driver memory pressure this "may happen very occasionally or not at all. Not cleaning at all
  may lead to executors running out of disk space after a while", hence a periodic GC.
- Law: as quoted. Sizes: interval 30min; reference tracking true; blocking true (shuffle false); checkpoint cleaning
  false. Conditions: 0 or negative disables the periodic GC. Cannot do: as quoted.
- Depends on: none.
- Place: lines 2090-2130.

## P38-61. Default number of partitions (X-261, A26)
- What it is: the default partition count for shuffles and for parallelize.
- Law: shuffle operations: "the largest number of partitions in a parent RDD"; no parent: local mode "number of cores on
  the local machine"; others "total number of cores on all executor nodes or 2, whichever is larger" (lines 2171-2177).
- Sizes: as stated; `spark.executor.cores` 1 in YARN, all worker cores in standalone (lines 2161-2165).
- Conditions: when not set by the user. Cannot do: not stated. Depends on: none.
- Place: lines 2161-2182.

## P38-62. Liveness by heartbeat and expiry of dead executors (X-261, A26)
- What it is: executors send heartbeats that "let the driver know that the executor is still alive and update it with
  metrics for in-progress tasks"; the driver checks and expires dead executors at an interval; one network timeout is
  the default for block-manager heartbeat, shuffle connection, RPC ask and lookup timeouts.
- Law: "spark.executor.heartbeatInterval should be significantly less than spark.network.timeout" (lines 2189-2190).
- Sizes: heartbeat 10s; `spark.network.timeout` 120s; `spark.network.timeoutInterval` 60s; RPC lookup 120s; file fetch
  60s; executor metrics polled on heartbeats when pollingInterval is 0 (lines 2375-2382).
- Conditions: none stated. Cannot do: not stated. Depends on: none.
- Place: lines 2184-2199, 2375-2384, 2495-2545.

## P38-63. Packing files into read partitions by an open cost (X-261, A26)
- What it is: when reading files, bytes are packed into partitions; each file adds an estimated open cost.
- Law: open cost = "number of bytes could be scanned at the same time"; "It is better to overestimate, then the
  partitions with small files will be faster than partitions with bigger files" (lines 2249-2251).
- Sizes: `spark.files.maxPartitionBytes` 134217728 (128 MiB); `openCostInBytes` 4194304 (4 MiB).
- Conditions: none stated. Cannot do: not stated. Depends on: none.
- Place: lines 2239-2253.

## P38-64. Behaviour on corrupt or missing input and on existing output (X-261, A26)
- What it is: with ignore flags, "the Spark jobs will continue to run when encountering corrupted or non-existing files
  and contents that have been read will still be returned"; output specification is validated ("checking if the output
  directory already exists"); the file output committer algorithm version 2 "may cause a correctness issue like
  MAPREDUCE-7282".
- Law: as quoted. Sizes: ignoreCorruptFiles false; ignoreMissingFiles false; validateOutputSpecs true; committer 1.
- Conditions: validation "is ignored for jobs generated through Spark Streaming's StreamingContext, since data may need
  to be rewritten to pre-existing output directories during checkpoint recovery" (lines 2273-2274).
- Cannot do: as quoted. Depends on: none.
- Place: lines 2223-2237, 2266-2276, 2341-2346.

## P38-65. Delay scheduling for data locality (X-261, A26)
- What it is: a task waits for a data-local slot before launching on a less-local node, stepping through locality
  levels.
- Law: "How long to wait to launch a data-local task before giving up and launching it on a less-local node. The same
  wait will be used to step through multiple locality levels (process-local, node-local, rack-local and then any)"
  (lines 2591-2594); each level's wait may be set apart; node wait 0 skips node locality "and search immediately for rack
  locality".
- Sizes: `spark.locality.wait` 3s; per-level defaults equal to it.
- Conditions: "You should increase this setting if your tasks are long and see poor locality, but the default usually
  works well" (lines 2595-2596). Reduce-task locality preferences computed by default (lines 1267-1270).
- Cannot do: not stated. Depends on: none.
- Place: lines 2588-2621, 1267-1272.

## P38-66. Waiting for resources to register before scheduling starts (X-261, A26)
- What it is: scheduling begins when a minimum ratio of expected resources has registered, or after a maximum wait,
  whichever is first.
- Law: ratio = "registered resources / total expected resources" (executors on YARN and Kubernetes, CPU cores in
  standalone); "Regardless of whether the minimum ratio of resources has been reached, the maximum amount of time it will
  wait before scheduling begins is controlled by" `maxRegisteredResourcesWaitingTime` (lines 2633-2638).
- Sizes: ratio 0.8 (Kubernetes, YARN), 0.0 (standalone); wait 30s.
- Conditions: as stated. Cannot do: not stated. Depends on: none.
- Place: lines 2623-2640.

## P38-67. Order between jobs of one context: FIFO or FAIR (X-261, A26)
- What it is: jobs submitted to the same SparkContext are queued "one after another" (FIFO) or share fairly (FAIR),
  "Useful for multi-user services". The scheduler revives resource offers at an interval.
- Law: as quoted. Sizes: mode FIFO; revive interval 1s; standalone `spark.cores.max` not set (falls back to
  `spark.deploy.defaultCores`).
- Conditions: none stated. Cannot do: not stated. Depends on: none.
- Place: lines 2578-2586, 2642-2657.

## P38-68. Bounded event queues of the listener bus (X-261, A26)
- What it is: events go to per-purpose queues (shared, appStatus, executorManagement, eventLog, streams); when full,
  "listener events are dropped".
- Law: queue capacity = per-queue setting, else the default capacity; "capacity must be greater than 0".
- Sizes: default 10000; "Consider increasing value (e.g. 20000) if listener events are dropped. Increasing this value
  may result in the driver using more memory" (lines 2665-2666).
- Conditions: none stated. Cannot do: as quoted. Depends on: none.
- Place: lines 2659-2713.

## P38-69. Resource profiles meeting in one stage (X-261, A26)
- What it is: when RDDs with different ResourceProfiles combine into one stage, Spark either throws (default) or merges.
- Law: merge "chooses the maximum of each resource and creates a new ResourceProfile" (lines 2718-2720).
- Sizes: `profileMergeConflicts` false. (The entry for `spark.standalone.submit.waitAppCompletion`, lines 2733-2738,
  repeats this text as its meaning, as printed.)
- Conditions: none stated. Cannot do: not stated. Depends on: P38-80 (stage-level scheduling, if read below).
- Place: lines 2715-2740.

## P38-70. Excluding executors and nodes after task failures (X-261, A26)
- What it is: executors and nodes with too many task failures are excluded from scheduling, at task, stage and
  application level; exclusions for the application end after a timeout; excluded executors may be killed; a fetch
  failure may exclude at once.
- Law and sizes (all "(Experimental)" except the switches): a task may be retried on one executor
  `task.maxTaskAttemptsPerExecutor` = 1 time "before the executor is excluded for that task", on one node
  `task.maxTaskAttemptsPerNode` = 2 before the node is excluded for that task; `stage.maxFailedTasksPerExecutor` = 2
  different tasks failing on one executor in one stage exclude it for the stage; `stage.maxFailedExecutorsPerNode` = 2
  excluded executors mark the node failed for the stage; `application.maxFailedTasksPerExecutor` = 2 different tasks
  failing "in successful task sets" exclude the executor for the application; `application.maxFailedExecutorsPerNode` =
  2 exclude the node for the application; `spark.excludeOnFailure.timeout` 1h, after which a node or executor "is
  unconditionally removed from the excludelist"; `unschedulableTaskSetTimeout` 120s: wait "to acquire a new executor and
  schedule a task before aborting a TaskSet which is unschedulable because all executors are excluded due to task
  failures"; `killExcludedExecutors` false ("when an entire node is added excluded, all of the executors on that node
  will be killed"); `application.fetchFailure.enabled` false ("exclude the executor immediately when a fetch failure
  happens. If external shuffle service is enabled, then the whole node will be excluded").
- Conditions: `spark.excludeOnFailure.enabled` false by default, overridden by the application-level and
  task-and-stage-level switches (4.0.0) (lines 2759-2790). "with dynamic allocation, though, the executors may get marked
  as idle and be reclaimed by the cluster manager" (lines 2838-2839, 2849-2850).
- Cannot do: not stated.
- Depends on: P38-73 (task failures).
- Place: lines 2725-2731, 2759-2871.

## P38-71. Speculative execution of slow tasks (X-261, A26)
- What it is: "if one or more tasks are running slowly in a stage, they will be re-launched" (a speculative copy).
  The scheduler checks periodically. With efficiency evaluation on, only "inefficient" tasks are speculated. For stages
  with very few tasks a duration threshold applies.
- Law: candidate when "How many times slower a task is than the median" exceeds `spark.speculation.multiplier`, once
  "Fraction of tasks which must be complete before speculation is enabled for a particular stage" =
  `spark.speculation.quantile` is reached, and the task has run at least `minTaskRuntime` (lines 2888-2906). Efficiency
  (lines 2948-2954): "A task is inefficient when 1)its data process rate is less than the average data process rate of
  all successful tasks in the stage multiplied by a multiplier or 2)its duration has exceeded the value of multiplying
  spark.speculation.efficiency.longRunTaskFactor and the time threshold (either be spark.speculation.multiplier *
  successfulTaskDurations.median or spark.speculation.minTaskRuntime)"; longRunTaskFactor: "A task will be speculated
  anyway as long as its duration has exceeded" that product "regardless of it's data process rate", which "avoids missing
  the inefficient tasks when task slow isn't related to data process rate" (lines 2937-2941). Few-task rule (lines
  2913-2921): with `task.duration.threshold` set, "tasks would be speculatively run if current stage contains less tasks
  than or equal to the number of slots on a single executor and the task is taking longer time than the threshold";
  slots = "the maximum number of concurrent tasks per executor for the stage's resource profile, computed from the
  executor cores and the task cpus amount (which may be fractional), or 1 when the executor cores are not known";
  "Regular speculation configs may also apply if the executor slots are large enough".
- Sizes: `spark.speculation` false; interval 100ms; multiplier 3; quantile 0.9; minTaskRuntime 100ms ("to avoid
  launching speculative copies of tasks that are very short"); task.duration.threshold None (milliseconds unless a unit
  is given); efficiency.enabled true; processRateMultiplier 0.75 ("The higher the multiplier is, the more tasks will be
  possibly considered as inefficient"); longRunTaskFactor 2.
- Conditions: off by default; versions: base keys 0.6.0, minTaskRuntime 3.2.0, duration threshold 3.0.0, efficiency
  keys 3.4.0.
- Cannot do: the text does not say what happens to the slower copy or how outputs of two copies are reconciled.
- Depends on: P38-72 (slots).
- Place: lines 2873-2956.

## P38-72. Task slots per executor from task CPU and resource amounts (X-261, A26)
- What it is: each task is given a number of cores and of other resources; this fixes how many tasks run at once on an
  executor.
- Law: "the number of tasks that can run concurrently on an executor is floor(executor cores / spark.task.cpus)" (lines
  2963-2964); for other resources, "Fractional amounts must be less than or equal to 0.5, or in other words, the minimum
  amount of resource sharing is 2 tasks per resource. Additionally, fractional amounts are floored in order to assign
  resource slots (e.g. a 0.2222 configuration, or 1/0.2222 slots will become 4 tasks/resource, not 5)" (lines 2975-2979).
- Sizes: `spark.task.cpus` 1 (fractions allowed, e.g. 0.2, 1.5); `spark.task.resource.{resourceName}.amount` 1.
- Conditions: task resources need matching executor resource amounts and discovery configs (lines 2972-2974).
- Cannot do: not stated. Depends on: none.
- Place: lines 2958-2981.

## P38-73. Task retry limit by continuous failures (X-261, A26)
- What it is: a task is retried after failure; the job gives up when one task fails continuously too often.
- Law: "Number of continuous failures of any particular task before giving up on the job. The total number of failures
  spread across different tasks will not cause the job to fail; a particular task has to fail this number of attempts
  continuously. If any attempt succeeds, the failure count for the task will be reset. ... Number of allowed retries =
  this value - 1" (lines 2986-2990).
- Sizes: `spark.task.maxFailures` 4.
- Conditions: "Should be greater than or equal to 1".
- Cannot do: not stated. Depends on: none.
- Place: lines 2983-2992.

## P38-74. Stage attempts limit, with decommission fetch failures not counted (X-261, A26)
- What it is: a stage is aborted after a number of consecutive attempts; fetch failures caused by executor
  decommission can be left out of the count.
- Law: as stated. Sizes: `spark.stage.maxConsecutiveAttempts` 4; `ignoreDecommissionFetchFailure` true.
- Conditions: none stated. Cannot do: not stated. Depends on: P38-50, P38-54.
- Place: lines 3036-3049.

## P38-75. Task reaper for killed tasks that keep running (X-261, A26)
- What it is: a killed task is "monitored by the executor until that task actually finishes executing"; a still-running
  killed task is logged with a thread dump; optionally the executor JVM kills itself after a timeout, "a safety-net to
  prevent runaway noncancellable tasks from rendering an executor unusable".
- Law: as quoted. Sizes: reaper false; polling 10s; thread dump true; killTimeout -1 (disabled).
- Conditions: when the reaper is off, killing "will use an older code path which lacks such monitoring".
- Cannot do: not stated. Depends on: none.
- Place: lines 2994-3034.

## P38-76. Barrier execution: all tasks of a stage start together and synchronise (X-261, A26)
- What it is: a barrier stage's tasks call `barrier()`; if the coordinator does not receive all sync messages in time,
  all tasks fail. Before submission a check ensures "the cluster can launch more concurrent tasks than required by a
  barrier stage"; it may fail when "a cluster has just started and not enough executors have registered", so it is
  repeated.
- Law: fail all tasks on sync timeout; fail job submission when the check fails more than maxFailures times.
- Sizes: sync timeout 365d (31536000 s); check interval 15s; check maxFailures 40.
- Conditions: "only applies to jobs that contain one or more barrier stages".
- Cannot do: not stated. Depends on: P38-72 (slots).
- Place: lines 3051-3091.

## P38-77. Dynamic allocation of executors by backlog and idleness (X-261, A26)
- What it is: the number of executors "scales ... up and down based on the workload": new executors are requested when
  tasks have been backlogged beyond a timeout (and again at the sustained timeout); an executor idle beyond a timeout is
  removed; executors holding cached data or shuffle data are kept longer.
- Law: requires one of: external shuffle service, shuffle tracking, shuffle-block decommission, or a custom ShuffleDataIO
  with reliable storage (lines 3105-3109). Target executors: "enough executors to maximize the parallelism according to
  the number of tasks to process", multiplied by `executorAllocationRatio` ("0.5 will divide the target number of
  executors by 2"), bounded by min and max (lines 3163-3173). Initial = max of `initialExecutors` and
  `--num-executors` if larger (lines 3139-3142).
- Sizes: enabled false; executorIdleTimeout 60s; cachedExecutorIdleTimeout infinity; minExecutors 0; maxExecutors
  infinity; initialExecutors = minExecutors; allocation ratio 1; schedulerBacklogTimeout 1s;
  sustainedSchedulerBacklogTimeout = schedulerBacklogTimeout; shuffleTracking.enabled true; shuffleTracking.timeout
  infinity.
- Conditions: full parallelism "minimizes the latency of the job, with small tasks this setting can waste a lot of
  resources due to executor allocation overhead, as some executor might not even do any work" (lines 3164-3166);
  shuffle tracking "will try to keep alive executors that are storing shuffle data for active jobs"; its timeout is for
  when "garbage collection is not cleaning up shuffles quickly enough" (lines 3198-3211).
- Cannot do: not stated.
- Depends on: P38-50, P38-53.
- Place: lines 3093-3213.

## P38-78. Thread pool sizes per role (X-261, A26)
- What it is: from Spark 3.0 thread counts are set per driver and executor and per module (rpc, shuffle).
- Law: "The default value for number of thread-related config keys is the minimum of the number of cores requested for
  the driver or executor, or, in the absence of that value, the number of cores available for the JVM (with a hardcoded
  upper limit of 8)" (lines 3247-3248).
- Sizes: upper limit 8.
- Conditions: none stated. Cannot do: not stated. Depends on: none.
- Place: lines 3215-3248.

## P38-79. Connection liveness for Spark Connect clients (X-261, A26)
- What it is: the server sends keepalive pings "to detect and terminate silently-dead client connections".
- Law: ping after idle time; dead if no ack within timeout; clients pinging more often than the floor are torn down as
  "too_many_pings".
- Sizes: keepAlive.time 60s; keepAlive.timeout 20s; client ping floor 10s; port retries 0 (fail fast); Arrow batch 4m
  ("we conservatively use 70% of it because the size is not accurate but estimated"); inbound message 134217728; progress
  report 2s.
- Conditions: can be off "if ... a server environment is prone to stalls (long GC pauses, etc.) long enough to trip
  false-positive disconnects" (line 3312).
- Cannot do: not stated. Depends on: none.
- Place: lines 3250-3409.

## P38-80. Adaptive query execution: re-cutting shuffle partitions at runtime (X-261, A26)
- What it is: adaptive execution "re-optimizes the query plan in the middle of query execution, based on accurate
  runtime statistics": it coalesces contiguous small shuffle partitions "to avoid too many small tasks", splits (and
  replicates if needed) skewed partitions in joins, splits skewed partitions in rebalance, may switch join strategies,
  and reads shuffle data locally when partitioning is not needed.
- Law: skewed partition: size > `skewedPartitionFactor` x median partition size AND > `skewedPartitionThresholdInBytes`
  (lines 3549, 3555); in rebalance splitting, a partition smaller than `rebalancePartitionsSmallPartitionFactor` x
  advisory size is merged (line 3537); with `parallelismFirst` true, coalescing ignores the advisory size "(default
  64MB)" and computes a target from the cluster's default parallelism, "usually smaller than the configured target",
  "to maximize the parallelism"; "recommended to set this config to false on a busy cluster to make resource utilization
  more efficient (not many small tasks)" (line 3465); `maxReducerPartitionsPerTask` "puts a hard limit on the
  reducer-partition fan-in of a coalesced shuffle task" (line 3453).
- Sizes: adaptive enabled true; advisory partition size 64MB (as stated in line 3465); minPartitionSize 1MB;
  skewedPartitionFactor 5.0; skewedPartitionThresholdInBytes 256MB; small partition factor 0.2; maxReducerPartitionsPerTask
  2147483647; autoBroadcastJoinThreshold 10MB; broadcastTimeout 300 s; bucket coalescing maxBucketRatio 4; CBO join
  reorder dynamic programming threshold 12 joined nodes.
- Conditions: skew join may be forced "even if it introduces extra shuffle" (line 3507); bucket coalescing "reduces
  parallelism and could possibly cause OOM for shuffled hash join" (line 3645).
- Cannot do: not stated.
- Depends on: P38-55.
- Place: lines 3427-3557, 3589-3593, 3637-3653, 3661-3695.


## Not read: X-261 lines 3700-5866

Stopped at the window limit (brief rule 9). Unread: the rest of Runtime SQL Configuration, Static SQL, Spark Streaming
(incl. backpressure, lines 5405-5418), SparkR, GraphX, cluster managers, environment variables, logging, custom resource
scheduling and stage-level scheduling overviews, and push-based shuffle (lines 5752-5866). About 2,166 lines.
