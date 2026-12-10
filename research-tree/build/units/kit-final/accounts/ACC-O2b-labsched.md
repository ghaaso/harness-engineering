# Account O2b: the job-running software of laboratories, with scheduling (step 2, the unread parts of two texts)

Reader O2b, 10 December 2026. Field account beside it: `research-tree/build/units/kit-redo/FIELD-KIT-labsched.md`
(A14 is there; A20 has no entry there). In the field's own terms; nothing judged or carried over.

| id | key | lines in plain copy | lines read | entries written |
|---|---|---|---|---|
| X-247 | A20 Snakemake method article (Moelder et al., F1000Research 2021, 10:33, version 2) | 1,401 (`kit-arch-2026-12-01\A\snakemake\text.txt`) | 72-435, 593-619, 620-1157, 1170-1218 (the unread part, all of it inside "the article beyond 2.5.1 to 2.5.3, 3.4"); also 1158-1169 (3.4, read before) for the place of one cross-reference | 25 (O2b-1 to O2b-25) |
| X-241 | A14 Dask documentation, "Futures" | 2,651 (`kit-arch-2026-12-01\A\dask-futures\text.txt`) | 800-2652 (the class reference of `Client`, `Future`, `Queue`, `Variable`, `Lock`, `Event`, `Semaphore`; inside "a central-scheduler system's futures and its workers that hold state") | 21 (O2b-26 to O2b-46) |

Left, X-247: lines 1-71 (title, author roles, grant information, abstract, review dates: front matter) and 1219-1401
(reference list from 1219; reviewers' reports and author responses after it): class R, not read.
Left, X-241: nothing of the unread part; lines 2650-2652 are page residue ("Contents", a script comment).

---

# X-247 (A20). Snakemake: "Sustainable data analysis with Snakemake", F1000Research 2021, 10:33 (version 2)

Plain copy: `C:\Users\User\Documents\projects\research-runs\kit-arch-2026-12-01\A\snakemake\text.txt`, 1,401 lines,
long lines (one paragraph per line). Sections 2.5.1 to 2.5.3 (lines 436-592) and 3.4 (1158-1169) were read by an
earlier round and are not written here. The introduction's partition of workflow systems into five niches (graphical;
class libraries in a general language; domain-specific language; purely declarative configuration; system-independent
languages such as CWL and WDL, executed by Cromwell, Toil, Tibanna) is a survey, not a mechanism (lines 72-80).

## O2b-1. Hierarchy of properties that makes an analysis sustainable (X-247 A20)
- What it is: the authors' frame. Reproducibility requires automation, scalability (to "various computational
  platforms and levels of parallelism") and portability (automatic deployment "with all required software in exactly
  the needed versions"); transparency requires readability, documentation and traceability ("it must be possible to
  trace parameters, code, and components of the software stack through all involved steps"); adaptability (extend,
  replace or modify steps, adjust parameters) again requires scalability, portability and readability. "By supporting
  the top layer, a workflow management system can promote the center layer, and thereby help to obtain true
  sustainability."
- Law: none stated beyond the layered dependency of Figure 1 (top layer: automation, scalability, portability,
  readability, traceability, documentation; centre: reproducibility, transparency, adaptability; bottom:
  sustainability).
- Sizes: adoption, not of the mechanism: "on average, more than five new citations per week", "over 700 citations in
  total", "hundreds of releases" since 2012; commits cumulative to about 4,000 by 2020 (Figure 2c axis).
- Conditions: adaptability "can only be achieved if the data analysis can easily be executed in a different
  computational environment" (line 89).
- Cannot do: none stated here; the conclusion's limit is O2b-25.
- Depends on: O2b-2 to O2b-24 are presented as the means.
- Place: section 1 and Figure 1, lines 81-108; Figure 2, 110-159; section structure 160-163.

## O2b-2. Rules with wildcards turned into jobs (X-247 A20)
- What it is: "workflows are specified through decomposition into steps represented as rules. Each rule describes how
  to obtain a set of output files from a set of input files", by a shell command, Python code, an external script
  (Python, R, Julia), a Jupyter notebook or a wrapper. Wildcards make a rule generic: `results/by-country/{country}.csv`
  with `{country}` "replaced with any non-empty string". "By replacing wildcards with concrete values, Snakemake turns
  any rule into a job which will be executed in order to generate the defined output files." Files are on disk or in
  remote storage (FTP, S3, Google Storage, Azure Blob Storage). With a script directive the job's properties are
  inserted as an object (`snakemake.output[0]`), so there is no argument-parsing code.
- Law: none stated (the substitution rule above).
- Sizes: the example workflow of Figure 3a has 53 lines; patterns it shows: configuration (line 1), aggregation (5-8),
  target rules (3-8), specific (33-43) and generic (45-53) transformations (line 383).
- Conditions: ambiguity between rules that can make the same file "can be resolved by prioritization or constraining
  wildcards" (line 381).
- Cannot do: none stated.
- Depends on: O2b-3 for the order of jobs.
- Place: 2.1 Automation, lines 164, 379-380, 383; Figure 3, lines 166-374.

## O2b-3. Dependencies inferred from file names, giving the DAG of jobs (X-247 A20)
- What it is: "Dependencies between jobs are implicit, and inferred automatically": for each input file of a job,
  Snakemake finds a rule that can generate it, "yielding another job", and recurses "until all input files of all jobs
  are either generated by another job or already present in the used storage". Arbitrary Python code may infer input
  files from wildcard values "or even the contents of output files generated by upstream jobs" (see O2b-21). The
  result is a directed acyclic graph of jobs. By default "Snakemake determines the entire DAG of jobs upfront, before
  the first job is executed" (line 1131).
- Law: "The time needed for this is linear in the number of jobs involved in the workflow, and negligible compared to
  the usual runtimes of the workflow steps" (line 382); measured in O2b-24.
- Sizes: see O2b-24.
- Conditions: readability of the dependencies holds "for simple cases"; "Conditional dependencies, input functions,
  etc. ... can easily yield dependencies that are more complex to understand" (line 400).
- Cannot do: "such a textual definition does not immediately show the entire dependency structure of a workflow. It
  is rather suited to zoom in on certain steps"; a global view needs the command-line visualisation or the report
  (line 400).
- Depends on: O2b-2.
- Place: 2.1, lines 381-382; 2.2, line 400; 3.2, line 1131.

## O2b-4. Unit tests generated from a checked run (X-247 A20)
- What it is: "From a given source workflow with already computed results that have been checked for correctness,
  Snakemake can automatically generate a suite of unit tests", run by Pytest. "Each unit test consists of the
  execution of one rule, using input data taken from the source workflow. The generated results are by default
  compared byte-by-byte against the results given by in the source workflow"; the user may override the comparison.
- Law: byte-by-byte equality with the source workflow's results, by default.
- Sizes: none stated.
- Conditions: the source results must already be checked for correctness; "It is advisable to keep the input datasets
  of the source workflow small in order to ensure that unit tests finish quickly."
- Cannot do: none stated.
- Depends on: O2b-2 (one rule per test).
- Place: 2.1.1 Automated unit test generation, lines 384-386.

## O2b-5. Reading a workflow by the knowledge each statement needs (X-247 A20)
- What it is: an analysis of readability. Natural-language readability rests on known words (Dale-Chall: a score from
  "the fraction of potentially unknown words ... among all words"); for workflow languages "one has to additionally
  consider whether punctuation and operator usage is intuitively understandable". Each statement is classed as needing
  domain knowledge, technical knowledge, Snakemake knowledge, or trivial. Statements fall into seven categories (a
  natural-language word with a colon; "rule" with a name; a quoted filename pattern; a quoted shell command; a quoted
  wrapper identifier; a quoted container URL; a Python statement), each with its rationale (e.g. wrapper identifiers
  need Snakemake knowledge "since one needs to know about the central tool wrapper repository"; Python statements need
  technical or, with the API such as `expand`, Snakemake knowledge).
- Law: the four classes and seven categories as listed; no formula beyond the Dale-Chall reference.
- Sizes: in the 53-line example "only six lines need Snakemake-specific knowledge" (line 392; Figure 3d).
- Conditions: the authors call the classes "hypothesize[d]"; "with production workflows, there will always be parts
  of the codebase that go beyond the simple example"; the example "should be seen as an optimum".
- Cannot do: the text gives no measurement on readers; the classes are the authors' hypotheses (lines 392, 1153).
- Depends on: O2b-6 (modularisation keeps the ratio).
- Place: 2.2 Readability, lines 387-401; 3.3 Readability, lines 1140-1157.

## O2b-6. Hiding the technical parts: a named function moved to an included file (X-247 A20)
- What it is: where a line needs specific knowledge (the example's lambda for the number of bins per country, Figure
  3a line 39), it "can be simplified for a reader that just wants to get an overview of the workflow by replacing the
  statement with a function name, for example get_bins and moving the actual function into a separate file which is
  included into the main workflow definition". So "workflows can try to keep a ratio between the different types of
  knowledge requirements that is similar to this example, while still allowing to easily enter the more complicated
  parts". "Where the optimum cannot be reached, modularization should be used to help the reader to focus on parts
  that are understandable for her or his knowledge and experience."
- Law: none stated.
- Sizes: none stated.
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: O2b-7 (inclusion).
- Place: 2.2, lines 393-401.

## O2b-7. Snakefile inclusion: the workflow cut into named rule sets (X-247 A20)
- What it is: a Snakefile "can include other Snakefiles via a simple include statement that defines their path or
  URL. Such inclusion is best used to separate a workflow into sets of rules that handle a particular part of the
  analysis by working together. By giving the included Snakefiles speaking names, they enable the reader to easily
  navigate to the part of the workflow she or he is interested in."
- Law: none stated. Sizes: none stated. Conditions: none stated. Cannot do: none stated.
- Depends on: none.
- Place: 2.2.1 Modularization, lines 402-403.

## O2b-8. Workflow modules: external workflows composed, overridden and extended in place (X-247 A20)
- What it is: an external workflow is declared as a module by referring to "a local or remote Snakefile", its
  configuration passed as a Python dictionary; "The usage of all or specific rules from the workflow module can be
  declared", "properties of individual rules can be overwritten (e.g., params, input, output)", rules can be renamed
  with `as` "to avoid name clashes ... analogously to the Python import mechanism", and further rules extend the
  composition. "As many external workflows as needed can be composed." The repository of the applied analysis "does
  not need to host a copy of the source code of the original pipeline, just the customized configuration and any
  modifications."
- Law: none stated.
- Sizes: Figure 7: two modules pinned to a version in the URL (`.../raw/v1.0.0/Snakefile`), `use rule * from
  some_workflow`, `use rule simulate_data ... with: params: some_threshold=1.e-7`, `use rule * from other_workflow as
  other_*` (lines 626-712).
- Conditions: the authors' reason: "When aiming for re-use of an analysis, it is often beneficial to keep it rather
  specific to some data type or not extend it beyond a common scope"; composition then joins such separately
  maintained workflows.
- Cannot do: none stated.
- Depends on: O2b-2.
- Place: 2.2.1, line 404; 3.1 Workflow composition, lines 620-623; Figure 7, lines 626-712.

## O2b-9. Script and notebook integration; a notebook generalised to every job of its rule (X-247 A20)
- What it is: a `script` directive runs a script that "does not need any boilerplate code" and uses the job's
  properties through an inserted global `snakemake` object. A `notebook` directive names a Jupyter notebook; Snakemake
  can open a notebook server "in the context of a specific job derived from the rule"; "Upon saving the notebook,
  Snakemake generalizes it such that other jobs from the same rule can subsequently re-use it automatically without the
  need for another interactive notebook session."
- Law: none stated. Sizes: none stated. Conditions: none stated. Cannot do: none stated.
- Depends on: O2b-2.
- Place: 2.2.1, lines 406-408.

## O2b-10. Tool wrappers and meta-wrappers from a central, tested repository (X-247 A20)
- What it is: recurring tools are shared as wrappers in a public repository; each wrapper is a Python or R script plus
  "a Conda environment defining the required software stack, including tool and library versions"; wrappers often hold
  code that "works around various idiosyncrasies of the wrapped tool". Use is by "copying and adapting a provided
  example rule"; on execution "the wrapper code and the Conda environment are downloaded from the repository and
  automatically deployed". Meta-wrappers are "pre-defined, tested combinations of wrappers that constitute entire
  sub-workflows for common tasks". "All wrappers are automatically tested to run without errors prior to inclusion in
  the repository, and upon each committed change."
- Law: none stated.
- Sizes: the example pins a wrapper version, `"0.47.0/utils/cairosvg"` (line 369).
- Conditions: a test before inclusion and on each committed change.
- Cannot do: the test is "to run without errors"; nothing else is stated as tested.
- Depends on: O2b-12 (Conda).
- Place: 2.2.1 Tool wrappers, line 409.

## O2b-11. Formatting and linting (X-247 A20)
- What it is: `snakefmt` formats workflows: plain Python by Black, its own formatting for Snakemake syntax, "one line
  per input/output file or parameter, separating global statements ... with two empty lines ... and breaking too long
  lines". A built-in linter "detects code violating best practices and provides suggestions": missing directives (no
  software stack definition, missing log file), indentation issues, missing environment variables, "unnecessarily
  complicated Python code (e.g. string concatenations)". Both "should ideally be checked for in continuous integration
  setups"; prepared GitHub actions exist for both.
- Law: none stated. Sizes: two empty lines between global statements.
- Conditions: none stated. Cannot do: none stated.
- Depends on: none.
- Place: 2.2.2 Standardized code linting and formatting, lines 415-417.

## O2b-12. A software stack per rule: Conda environment or container (X-247 A20)
- What it is: deployment on an unprepared system needs the workflow system and "the required software stack for each
  analysis step". Per rule, a `conda` directive names a YAML file; the environment is deployed automatically; it shares
  base libraries with the operating system, takes precedence over the system's copy of the same software, and "is
  isolated and independent from the same software in other Conda environments". Alternatively a `container` directive:
  Snakemake pulls the image and runs the job inside it with Singularity; "the execution environment can be controlled
  down to the system libraries, and becomes portable across operating systems".
- Law: none stated.
- Sizes: none stated.
- Conditions: containers cost effort to build and modify, storage, and an upload to a registry, and "limit the
  adaptability of a pipeline" (line 424).
- Cannot do: see conditions.
- Depends on: none.
- Place: 2.3 Portability, lines 418-423.

## O2b-13. Automatic containerisation once production ready (X-247 A20)
- What it is: the authors advise Conda during development, "while required software environments may rapidly evolve".
  "Once a workflow becomes production ready or is published", Snakemake "generates a Dockerfile that deploys all defined
  Conda environments into the container"; once built and uploaded, the `containerized` directive makes Snakemake "use
  the Conda environments that are found in the container, instead of having to recreate them".
- Law: none stated. Sizes: none stated.
- Conditions: production ready or published; image built and uploaded to a registry.
- Cannot do: none stated.
- Depends on: O2b-12.
- Place: 2.3 Automatic containerization, line 424.

## O2b-14. Provenance tracked per job and shown in a self-contained report (X-247 A20)
- What it is: "While processing a workflow, Snakemake tracks input files, output files, parameters, software, and code
  of each executed job." After completion this becomes a self-contained interactive HTML report; output files can be
  annotated for inclusion. The report shows the dependency graph of rules (a node click shows inputs, outputs, software
  stack, code), "runtime statistics for all executed jobs", the configuration files, and the included outputs with
  job-specific information (rule, wildcard values, parameters) and a description templated with Jinja2 that can react
  to wildcard values, parameters and configuration. "Since results are included into the report, their presentation
  does not depend on availability of server backends." Lets the reader "look up the code used for generating a
  particular plot ... without the need to understand the entire workflow" (line 401).
- Law: none stated. Sizes: none stated.
- Conditions: after completion; only annotated outputs are included.
- Cannot do: not yet machine-readable: "In the future, Snakemake reports will be extended to additionally follow the
  RO-crate standard, which will make them machine-readable" (line 427).
- Depends on: O2b-3 (the graph shown).
- Place: 2.4 Traceability and documentation, lines 425-427; 2.2, line 401.

## O2b-15. Scaling by command-line parameters and profiles, the workflow untouched (X-247 A20)
- What it is: execution scales from workstations to compute servers, cluster middleware (Slurm, PBS), grid and cloud
  (Kubernetes, Google Cloud Life Sciences API, AWS, TES, Azure). "Scaling a workflow to a specific platform should only
  entail the modification of command line parameters. The workflow itself can remain untouched." "Via configuration
  profiles, it is possible to persist and share the command line setup of Snakemake for any computing platform."
- Law: none stated. Sizes: none stated.
- Conditions: TES and Azure "in an upcoming release" at the time of writing.
- Cannot do: "(but not to combine multiple of them in a single run)": one platform per run (line 432).
- Depends on: none.
- Place: 2.5 Scalability, lines 432-434.

## O2b-16. Group jobs: the number of connected subgraphs per submission (X-247 A20)
- What it is: the figure of 2.5.3 (graph partitioning, read before), in the unread lines: two rules of the example
  are assigned group `a` (`--groups select_by_country=a plot_histogram=a`); `--group-components a=N` sets how many
  connected subgraphs one submitted group job spans.
- Law: none here (the resource rule of group jobs is in 2.5.3, line 592, read before).
- Sizes: Figure 6: (a) one connected component per group job, (b) `a=2`, (c) `a=5`.
- Conditions: none stated. Cannot do: none stated.
- Depends on: 2.5.3 (read before).
- Place: Figure 6, lines 602-618.

## O2b-17. Streaming between jobs through a named pipe, and temporary files (X-247 A20)
- What it is: huge intermediate results "not important enough to store persistently" can be marked temporary, "so that
  Snakemake will automatically delete them once no longer needed", or never written: their content is streamed "from
  the producing job to to the consuming job". "This requires the producing and consuming jobs to run at the same time on
  the same computing node (then, the output of the producer can be written to a small in-memory buffer; on Unix, this is
  called a named pipe). Snakemake ensures this by submitting producer and consumer as a group job." Declared with
  `pipe(...)` on the output (Figure 8b: step1 and step2 stream into step3).
- Law: producer and consumer co-scheduled as one group job. (The scheduler's treatment of zero-core stream jobs,
  weight `max{u_c,j, 1}`, is in 3.4, lines 1162-1169, read before.)
- Sizes: none stated ("a small in-memory buffer").
- Conditions: same time, same node.
- Cannot do: none stated.
- Depends on: O2b-16 / 2.5.3 (group jobs); 3.4 scheduler.
- Place: 2.5.4 Streaming, line 593; 3.2 Streaming, line 1125; Figure 8b, lines 816-884.

## O2b-18. Scatter/gather with the number of items set by the workflow or the command line (X-247 A20)
- What it is: arbitrary Python input/output functions already allow any scatter, gather or aggregation; explicit
  support is "more readable and scalable". Each named process (here `someprocess`): rule `scatter` splits data into n
  items, rule `step2` applies to each item, rule `gather` aggregates the outputs. n is set by the `scattergather`
  directive and can be overridden by `--set-scatter`. "This enables the user to better scale the data analysis workflow
  to its computing platform, beyond the defaults provided by the workflow designer."
- Law: none stated.
- Sizes: `scattergather: someprocess=8` in the workflow; `--set-scatter someprocess=16` on the command line.
- Conditions: n applies to "each scatter/gather process in the workflow" by name.
- Cannot do: none stated.
- Depends on: O2b-2, O2b-3.
- Place: 3.2 Scatter/gather, line 1124; Figure 8a, lines 718-806.

## O2b-19. Non-file parameters from functions evaluated per job (X-247 A20)
- What it is: input files and non-file parameters "can optionally be defined via a Python function, which is evaluated
  for each job, when wildcard values are known"; wildcard values are the first positional argument (example:
  `threshold=lambda w: config["threshold"][w.sample]`).
- Law: none stated. Sizes: none stated. Conditions: wildcard values known. Cannot do: none stated.
- Depends on: O2b-2.
- Place: 3.2 Non-file parameters, line 1126; Figure 8c, lines 958-1009.

## O2b-20. Iteration as a wildcard count (X-247 A20)
- What it is: the iteration count is a wildcard `{i}`; an input function requests the output of the previous iteration
  if i > 0, the initial data if i == 0; the target rule sets `{i}` to the count wanted.
- Law: input(i) = `data.{i-1}.transformed.txt` for i > 0, `data.txt` for i == 0 (Figure 8d).
- Sizes: the example asks for iteration 10 (`data.10.transformed.txt`).
- Conditions: none stated. Cannot do: none stated.
- Depends on: O2b-3, O2b-19.
- Place: 3.2 Iteration, line 1127; Figure 8d, lines 1011-1063.

## O2b-21. Checkpoints: the DAG downstream of an intermediate result decided after it exists (X-247 A20)
- What it is: by default the whole DAG is fixed before the first job; when "the analysis path that shall be taken
  depends on some intermediate results" (e.g. samples filtered on quality control), a rule is declared a checkpoint.
  Dependent rules obtain its output through a global `checkpoints` object inside an input function; "This function is
  re-evaluated after the checkpoint has been executed (and its output files are present), thereby allowing to inspect
  the content of the checkoint's output files, and decide about the input files based on that." Alternatives named:
  two workflows, or a separate target rule for QC completed manually first.
- Law: re-evaluation of the input function after the checkpoint's outputs exist.
- Sizes: the example keeps samples whose column "some-value" is greater than 90 (line 1131; Figure 8f line 6).
- Conditions: the input function must read the checkpoint output through `checkpoints.<name>.get()`.
- Cannot do: none stated.
- Depends on: O2b-3, O2b-19.
- Place: 3.2 Conditional execution, line 1131; Figure 8f, lines 782-814, 892-956.

## O2b-22. Benchmark directive: runtime, CPU and memory measured per job (X-247 A20)
- What it is: a `benchmark` directive names a TSV file; "Upon execution of a job spawned from such a rule, Snakemake
  will constantly measure CPU and memory consumption, and store averaged results together with runtime information".
  Benchmark files can be inputs to other rules (plots, summary statistics).
- Law: averaged CPU and memory with runtime, per job. Sizes: none stated.
- Conditions: none stated. Cannot do: none stated.
- Depends on: O2b-2.
- Place: 3.2 Benchmarking, line 1132; Figure 8g, lines 963-1009.

## O2b-23. Sample sheets and parameter spaces turned into wildcards (X-247 A20)
- What it is: (1) a `pepfile` with a validation schema (`pepschema`) configures the workflow from the sample sheet of a
  Portable Encapsulated Project; the target aggregates over `pep.sample_table["sample_name"]`. (2) `Paramspace` wraps a
  Pandas data frame: `wildcard_pattern` encodes each column as `name~{name}`; `instance` returns the data-frame row (a
  dict) for given wildcard values, evaluated per job; `instance_patterns` gives one concrete pattern per row, so
  `expand` aggregates over the whole space; Pandas filtering of rows or columns gives sub-spaces. Reason: "with large
  parameter spaces that have a lot of columns, the wildcard expressions could become cumbersome to write down
  explicitly."
- Law: one job per data-frame row; column-to-wildcard encoding `name~{name}`.
- Sizes: none stated.
- Conditions: none stated. Cannot do: none stated.
- Depends on: O2b-2, O2b-19.
- Place: 3.2 Sample sheet based configuration, lines 1128-1130; Parameter space exploration, lines 1133-1139;
  Figure 8e, 8h, lines 726-770, 1065-1115.

## O2b-24. Cost of building the DAG of jobs, measured (X-247 A20)
- What it is: "running time and resource usage is dominated by the executed jobs"; Snakemake's processing of
  dependencies "can incur some startup time until the actual workflow is executed". Measured by inflating the example
  workflow (replicating countries) and timing the computation of the entire graph of jobs.
- Law: "both runtime and memory increase linearly".
- Sizes: workflows "of 10 to 90,000 jobs"; "starting from 0.2 seconds with 2.88 MB for 11 jobs and reaching 60
  seconds with 1.1 GB for 90,000 jobs"; one core of an Intel Core i5 at 1.6 GHz, 8 GB RAM, a PCIe SSD (Figure 9 axes:
  up to 60 s and about 1,200 MB at 100,000 jobs).
- Conditions: single core, this one machine, this one inflated workflow.
- Cannot do: dependency resolution is not cached between invocations; planned: PyPy and "caching dependency resolution
  results between subsequent invocations of Snakemake" (line 1171).
- Depends on: O2b-3.
- Place: 3.5 Performance, lines 1170-1171; Figure 9, lines 1176-1204.

## O2b-25. What reproduction checks and what it cannot (X-247 A20)
- What it is: the conclusion's claim. "While reproducibility is a necessary property for checking the validity of
  scientific results, it is not sufficient. Being able to reproduce exactly the same figure on a different machine
  tells us that the analysis is robust and valid from a technical perspective. However, it does not tell anything
  about the methodological validity (correctness of statistical assumptions, avoidance of overfitting, etc.). The latter
  can only be secured by having a transparent yet accessible view on the analysis code."
- Law: none stated. Sizes: none stated.
- Conditions: none stated.
- Cannot do: reproduction does not check methodological validity (as quoted).
- Depends on: O2b-5, O2b-14.
- Place: 4 Conclusion, lines 1173-1174, 1210. (Lines 1211-1217: availability, author contributions, acknowledgements;
  they name who built the scheduler, notebooks, formatting, backends, benchmarking, meta-wrappers, remote storage, and
  that the blockchain-hashing idea came from S. Nahnsen; no mechanism.)

---

# X-241 (A14). Dask documentation, "Futures": the class reference (lines 800-2652)

Plain copy: `C:\Users\User\Documents\projects\research-runs\kit-arch-2026-12-01\A\dask-futures\text.txt`, 2,651 lines.
The field account's A14 holds the prose (lines 1-800): futures by reference, tasks that start tasks with
`secede`/`rejoin`, actors, coordination primitives. The entries below are the class reference; where a mechanism is
already in A14, the entry carries A14's name and adds only what A14 lacks.

## O2b-26. The client: one connection to a central scheduler, or straight to the workers (X-241 A14)
- What it is: `Client` "connects users to a Dask cluster. It provides an asynchronous user interface around functions
  and futures", resembles `concurrent.futures` executors "but also allows Future objects within submit/map calls", and
  takes over `dask.compute` and `dask.persist`. Without an address it starts a `LocalCluster` and connects to it.
  `direct_to_workers`: "Whether or not to connect directly to the workers, or to ask the scheduler to serve as
  intermediary" (also a per-call `direct` in `gather` and `scatter`). A scheduler file lets a second client attach to
  the same scheduler (`write_scheduler_file`). `shutdown` stops the scheduler and workers and "may disrupt other clients
  that may be using the same scheduler and workers"; `close` closes only the client (and a local cluster it started).
  `get_executor` returns an executor "fully compatible with the concurrent.futures API".
- Law: none stated.
- Sizes: `connection_limit=512` ("The number of open comms to maintain at once in the connection pool");
  `heartbeat_interval` in milliseconds (no default given); the connection timeout from configuration
  `distributed.comm.timeouts.connect`; example addresses on port 8786.
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: none.
- Place: `class distributed.Client`, lines 800-872; `close` 917-927; `get_executor` 1277-1287; `shutdown` 2033-2039;
  `write_scheduler_file` 2254-2266.

## O2b-27. Where a task may run: worker sets, a fallback switch and abstract resources (X-241 A14)
- What it is: `submit`, `map`, `compute`, `persist` and `get` take `workers` ("A set of worker addresses or hostnames
  on which computations may be performed. Leave empty to default to all workers (common case)"),
  `allow_other_workers` (whether the computation "may be performed on workers that are not in the workers set(s)") and
  `resources` ("the resources each instance of this mapped task requires on the worker; e.g. {'GPU': 2}").
- Law: none stated beyond the parameters.
- Sizes: defaults `allow_other_workers=False`, `resources={}`.
- Conditions: `submit` raises `ValueError` "If 'allow_other_workers' is True and 'workers' is None".
- Cannot do: none stated.
- Depends on: none.
- Place: `compute` 928-984; `get` 1205-1253; `map` 1421-1486; `persist` 1564-1602; `submit` 2044-2107 (ValueError
  2093-2095).

## O2b-28. Priority with a window inside which calls count as one priority (X-241 A14)
- What it is: `priority`: "Optional prioritization of task. Zero is default. Higher priorities take precedence."
  `fifo_timeout`: "Allowed amount of time between calls to consider the same priority."
- Law: higher number first; calls within `fifo_timeout` of each other considered the same priority.
- Sizes: `priority=0` default; `fifo_timeout` default "100 ms" for `submit` and `map`, "60s" for `compute`, `persist`
  and `get`.
- Conditions: none stated. Cannot do: none stated.
- Depends on: none.
- Place: `compute` 945-949; `get` 1231-1235; `map` 1444-1451; `persist` 1582-1586; `submit` 2066-2070.

## O2b-29. Retries: automatic per task, or on request for failed futures (X-241 A14)
- What it is: `retries`: "Number of allowed automatic retries if computing a result fails" (`compute`, `get`,
  `persist`), "if a task fails" (`map`, `submit`). `Client.retry(futures)` and `Future.retry()`: "Retry failed
  futures"; "Retry this future if it has failed".
- Law: none stated.
- Sizes: default 0 retries.
- Conditions: none stated. Cannot do: none stated.
- Depends on: none.
- Place: `compute` 943-944; `get` 1229-1230; `map` 1437-1438; `persist` 1580-1581; `submit` 2064-2065; `retry`
  1823-1829; `Future.retry` 2355-2358.

## O2b-30. Task keys from function name and hash; pure by default; the key-substitution hazard (X-241 A14)
- What it is: `key`: "Unique identifier for the task. Defaults to function-name and hash" (`submit`); in `map` a string
  is a prefix for task names, a list gives explicit names. `pure` (default True): "Set pure=False for impure functions
  like np.random.random"; if both `actor` and `pure` are True, "the value of pure will be reverted to False, since an
  actor is stateful". `scatter(hash=True)` hashes data to make the key, else "this uses a random key". Note in `map`,
  `scatter` and `submit`: "The current implementation of a task graph resolution searches for occurrences of key and
  replaces it with a corresponding Future result. That can lead to unwanted substitution of strings passed as arguments
  to a task if these strings match some key that already exists on a cluster. To avoid these situations it is required
  to use unique values if a key is set manually."
- Law: default key = function name + hash of the call; equal keys denote the same task.
- Sizes: none stated.
- Conditions: the substitution hazard arises when a manually set key equals a string argument elsewhere.
- Cannot do: as quoted, the resolution cannot tell a key from an equal string ("dask/dask#9969 to track progress").
- Depends on: none.
- Place: `map` 1432-1433, 1457-1462, 1478-1484; `scatter` 1938-1940, 1951-1958; `submit` 2054-2055, 2079-2084,
  2099-2105.

## O2b-31. Submitting a sequence in batches (X-241 A14)
- What it is: `map(..., batch_size=None)`: "Submit tasks to the scheduler in batches of (at most) batch_size. The
  tradeoff in batch size is that large batches avoid more per-batch overhead, but batches that are too big can take a
  long time to submit and unreasonably delay the cluster from starting its processing." Large `**kwargs` values "will
  be included explicitly in the task graph".
- Law: the trade-off as quoted; no formula.
- Sizes: default "just one batch whose size is the entire iterable".
- Conditions: none stated. Cannot do: none stated.
- Depends on: none.
- Place: `map` 1463-1471.

## O2b-32. Cancellation that reaches dependents, and its force switch (X-241 A14)
- What it is: `Client.cancel`: "This stops future tasks from being scheduled if they have not yet run and deletes them
  if they have already run. After calling, this result and all dependent results will no longer be accessible."
  `force` (default False): "Cancel this future even if other clients desire it". A reason and a message can be attached
  to the cancelled future. `Future.cancel` cancels "the request to run this future"; `Future.cancelled()` reports it.
- Law: cancellation removes the result and all dependent results.
- Sizes: none stated.
- Conditions: without `force`, a future other clients want is not cancelled (as implied by the parameter's wording).
- Cannot do: none stated.
- Depends on: A14 mechanism 1 (futures held by reference).
- Place: `Client.cancel` 901-916; `Future.cancel`, `cancelled` 2304-2312.

## O2b-33. Persist and normalise: computation started in the background, overlap with existing futures reused (X-241 A14)
- What it is: `persist` "Starts computation of the collection on the cluster in the background. Provides a new dask
  collection that is semantically identical to the previous one, but now based off of futures currently in
  execution." `compute` returns futures (or values with `sync=True`); `optimize_graph` optimises the graph first;
  `traverse` (default True) searches built-in collections for dask objects, which "For large collections ... can be
  expensive". `normalize_collection` "Replace[s] collection's tasks by already existing futures if they exist ... It
  returns a copy of the collection with a task graph that includes the overlapping futures." `futures_of` lists the
  futures in a collection.
- Law: tasks whose keys match futures already known to the scheduler are replaced by those futures.
- Sizes: example: a collection of 100 tasks, 10 of them already futures on the cluster; after normalising, a graph of
  20 (lines 1540-1546).
- Conditions: none stated. Cannot do: none stated.
- Depends on: O2b-30 (keys).
- Place: `compute` 928-984; `futures_of` 1169-1173; `normalize_collection` 1525-1546; `persist` 1564-1602.

## O2b-34. The scheduler's registry of where data and work are (X-241 A14)
- What it is: queries answered by the scheduler: `who_has` ("The workers storing each future's data"), `has_what`
  ("the keys of the data that are held in each worker's memory"), `processing` ("The tasks currently running on each
  worker"), `nthreads` / `ncores` (threads per worker), `nbytes` ("The bytes taken up by each key on the cluster", per
  key or summarised by key type), `scheduler_info` (per-worker: active, last-seen, stored, time-delay), `call_stack`
  (the running call stack of chosen keys).
- Law: none stated.
- Sizes: `nbytes` "is measured by sys.getsizeof which may not accurately reflect the true cost" (example 28 bytes per
  small result, 84 summarised); example workers of 8 threads; `scheduler_info(n_workers=-1)` fetches all workers.
- Conditions: for asynchronous clients `scheduler_info` "returns the most recently cached value without a fresh
  fetch. That cache carries only cluster-wide totals and no per-worker information".
- Cannot do: `nbytes` may not reflect the true cost (as quoted).
- Depends on: none.
- Place: `call_stack` 886-900; `has_what` 1384-1403; `nbytes` 1487-1507; `ncores` 1508-1524; `nthreads` 1547-1563;
  `processing` 1603-1617; `scheduler_info` 1979-2004; `who_has` 2234-2253.

## O2b-35. Gathering results, with failed ones raised or skipped (X-241 A14)
- What it is: `gather` "Gather[s] futures from distributed memory"; it accepts a future, a nested container of futures
  (lists, sets, dicts), an iterator or a queue, and returns the same type with results. `errors`: "Either 'raise' or
  'skip' if we should raise if a future has erred or skip its inclusion in the output collection." `direct` chooses
  worker connection or scheduler intermediary.
- Law: output type matches input type.
- Sizes: default `errors='raise'`.
- Conditions: none stated. Cannot do: none stated.
- Depends on: O2b-26 (direct).
- Place: `gather` 1174-1204.

## O2b-36. Scatter: data pushed from the client to workers (X-241 A14)
- What it is: `scatter` "moves data from the local client process into the workers"; returns futures of the input's
  shape; `workers` constrains locations; "By default we round-robin based on number of cores"; `broadcast=True` sends
  "each data element to all workers". "Note that it is often better to submit jobs to your workers to have them load
  the data rather than loading data locally and then scattering it out to them." Example: scatter with broadcast once,
  then 100 submits that take the future.
- Law: placement round-robin weighted by cores, unless broadcast or constrained.
- Sizes: default `broadcast=False`; timeout in seconds (no default stated).
- Conditions: `broadcast=True` "is incompatible with the Active Memory Manager's ReduceReplicas policy".
- Cannot do: see conditions.
- Depends on: O2b-30 (hash keys).
- Place: `scatter` 1914-1978.

## O2b-37. Replicate: a tree copy of data onto many workers (X-241 A14)
- What it is: "Copy data onto many workers. This helps to broadcast frequently accessed data and can improve
  resilience. This performs a tree copy of the data throughout the network individually on each piece of data. This
  operation blocks until complete." `n` sets the number of processes holding the data (defaults to all); `n=1` reduces
  replicas.
- Law: tree copy, `branching_factor` = "The number of workers that can copy data in each generation".
- Sizes: `branching_factor=2` default; examples `n=3`, `n=1`.
- Conditions: "incompatible with the Active Memory Manager's ReduceReplicas policy"; disable the policy or the AMM first.
- Cannot do: "It does not guarantee replication of data to future workers."
- Depends on: none.
- Place: `replicate` 1720-1752; `amm` accessor 873-874.

## O2b-38. Rebalance: data moved to even out memory (X-241 A14)
- What it is: "Move data between workers to roughly balance memory burden", for a subset of keys and workers or the
  whole network; algorithm in the scheduler-side `rebalance()`.
- Law: not stated here (referred to the scheduler method).
- Sizes: none stated.
- Conditions: "This operation is generally not well tested against normal operation of the scheduler. It is not
  recommended to use it while waiting on computations."
- Cannot do: see conditions.
- Depends on: O2b-34.
- Place: `rebalance` 1682-1698.

## O2b-39. Named datasets shared between clients through the scheduler (X-241 A14)
- What it is: `publish_dataset` "stores a named reference to one or more dask collections or futures on the scheduler.
  These references are available to other Clients which can download the collections or futures with get_dataset."
  `list_datasets`, `unpublish_dataset` complete it.
- Law: none stated.
- Sizes: `override=False` default: "raise KeyError if a dataset with the same name already exists".
- Conditions: "Datasets are not immediately computed. You should call persist prior to publishing a dataset. Any
  unpersisted keys will be stored on the scheduler uncomputed and returned as-is to the user when calling get_dataset."
  `get_dataset` raises `KeyError` if absent unless a default is given.
- Cannot do: see conditions.
- Depends on: O2b-33 (persist).
- Place: `get_dataset` 1254-1270; `list_datasets` 1404-1409; `publish_dataset` 1643-1681; `unpublish_dataset`
  2128-2145.

## O2b-40. Small administrative metadata kept on the scheduler, cleaned with its task (X-241 A14)
- What it is: `set_metadata` "allows you to store small amounts of data on the central scheduler process for
  administrative purposes. Data should be msgpack serializable"; "If the key corresponds to a task then that key will be
  cleaned up when the task is forgotten by the scheduler." A list key indexes a nested dictionary, created on demand.
- Law: lifetime tied to the task's when the key is a task key.
- Sizes: "small amounts" (no figure).
- Conditions: msgpack-serialisable values. Cannot do: none stated.
- Depends on: none.
- Place: `get_metadata` 1288-1299; `set_metadata` 2005-2032.

## O2b-41. Worker lifecycle: restart, restart some, retire, wait for (X-241 A14)
- What it is: `restart` restarts all workers and resets local state; "Workers without nannies are shut down, hoping an
  external deployment system will restart them"; "After restart, all connected workers are new"; workers that fail to
  shut down in time are removed. `restart_workers` restarts named workers only ("Only workers being monitored by a
  distributed.Nanny can be restarted") and returns per worker "OK" | "removed" | "timed out"; unlike `restart` it does
  not reset cluster state ("all keys are released" only with `restart`). `retire_workers` retires chosen workers
  (`close_workers=True` default). `wait_for_workers(n_workers)` blocks until n workers are present.
- Law: none stated.
- Sizes: `timeout` in seconds; `wait_for_workers=True` default for `restart`.
- Conditions: without nannies and without an external restarter, `restart` "will just shut down all workers, then time
  out!"
- Cannot do: `restart_workers` "does not gracefully handle tasks that are being executed when a worker is restarted.
  These tasks may fail or have their suspicious count incremented."
- Depends on: none.
- Place: `restart` 1753-1774; `restart_workers` 1775-1807; `retire_workers` 1808-1822; `wait_for_workers` 2226-2233.

## O2b-42. Code and setup sent to every worker, inside and outside the task system (X-241 A14)
- What it is: `register_worker_callbacks(setup)` "will run immediately on all currently connected workers. It will
  also be run upon connection by any workers that are added in the future. Multiple setup functions can be registered -
  these will be called in the order they were added." `register_plugin` registers nanny, scheduler or worker plugins
  (worker plugin hooks shown: setup, teardown, transition(key, start, finish), release_key; teardown called on
  unregistration). `upload_file` sends a .py, .egg or .zip to the scheduler and all workers, into each node's working
  directory, added to the import path. `run` "Run[s] a function on all workers outside of task scheduling system ...
  generally used for side effects such as collecting diagnostic information or installing libraries"; `run_on_scheduler`
  runs a function in the scheduler process, "typically used for live debugging".
- Law: setup callbacks run on present and future workers in registration order.
- Sizes: `run(on_error=...)`: "raise" (default; "The output from other workers will be lost"), "return" (the exception
  object per worker), "ignore" (the worker removed from the result).
- Conditions: `run` reaches "all currently known workers".
- Cannot do: none stated.
- Depends on: none.
- Place: `register_plugin` 1699-1707; `register_worker_callbacks` 1708-1719; `run` 1830-1887; `run_on_scheduler`
  1888-1913; `unregister_scheduler_plugin` 2146-2169; `unregister_worker_plugin` 2170-2194; `upload_file` 2201-2225.

## O2b-43. Observation of a running cluster: task stream, logs, events, stories, profiles (X-241 A14)
- What it is: `get_task_stream` collects "the start, stop, transfer, and deserialization time of every task for a
  particular duration"; "the task stream diagnostic does not run by default", so call it once before the work and again
  after. `get_scheduler_logs`, `get_worker_logs` (newest first). `forward_logging` forwards worker-side log records to
  the client logger of the same name, adding the worker's address; "the 'effective' level of the client-side forwarded
  logging is the maximum of each logger's client-side and worker-side levels". `log_event(topic, msg)`,
  `subscribe_topic`, `get_events`: structured topic logs, timestamps from the scheduler's clock. `story(*keys_or_
  stimuli)`: "a cluster-wide story for the given keys or stimulus_id's". `profile`: statistical profiling of recent
  work, of worker threads, a worker's administrative thread or the scheduler's. `benchmark_hardware`: disk, memory and
  network bandwidths by size, averaged over workers. `get_versions(check=True)` raises if packages do not match.
- Law: forwarded level = max(client level, worker level) (as quoted).
- Sizes: logs "Max[] out at 10000 by default, configurable via the distributed.admin.log-length"; worker-side root
  loggers default to level ERROR unless configured (line 1144-1149).
- Conditions: task stream must be primed; INFO records are not forwarded until the worker-side level is lowered.
- Cannot do: none stated beyond the conditions.
- Depends on: none.
- Place: `benchmark_hardware` 879-885; `forward_logging` 1078-1168; `get_events` 1271-1276; `get_scheduler_logs`
  1300-1308; `get_task_stream` 1309-1356; `get_versions` 1357-1367; `get_worker_logs` 1368-1383; `log_event`
  1410-1420; `profile` 1618-1642; `story` 2042-2043; `subscribe_topic` 2108-2124.

## O2b-44. A dump of the whole cluster state (X-241 A14)
- What it is: `dump_cluster_state` extracts the scheduler's state, every worker's state and versions into one
  structure, written as gzipped msgpack (default) or YAML, either by the scheduler straight to the target (default for
  URLs) or sent back to the client and written locally ("much less efficient for large dumps").
- Law: none stated.
- Sizes: none numeric; excluded by default: `run_spec`, "the serialized user code".
- Conditions: "intended for debugging purposes only". "Memory usage on the scheduler (and client, if writing the dump
  locally) can be large. On a large or long-running cluster, this can take several minutes. The scheduler may be
  unresponsive while the dump is processed."
- Cannot do: see conditions.
- Depends on: none.
- Place: `dump_cluster_state` 1013-1077.

## O2b-45. The future: a local proxy with five states (X-241 A14; adds to A14 mechanism 1)
- What it is: "A Future is a local proxy to a result running on a remote worker. A user manages future objects in the
  local Python process to determine what happens in the larger cluster." `status` is one of "pending" ("waiting to be
  computed"), "finished", "error", "cancelled", "lost" ("The future's data was lost from memory"), or None ("not yet
  bound to a client"). `add_done_callback(fn)`: called "regardless of if the future completes successfully, errs, or is
  cancelled", "executed in a separate thread". `result(timeout)` waits and gathers; `exception()` and `traceback()`
  return the failure; `release()` may be called from different threads (e.g. from `Future.__del__`).
- Law: none stated beyond the state list.
- Sizes: timeouts in seconds, raising `dask.distributed.TimeoutError`.
- Conditions: "Users should not instantiate futures manually. This can lead to state corruption and deadlocking
  clusters."
- Cannot do: see conditions.
- Depends on: O2b-26 (the client that owns it).
- Place: `class distributed.Future` 2267-2392 (note 2272-2274; `add_done_callback` 2295-2303; `release` 2338-2341;
  `result` 2342-2354; `status` 2359-2369; `traceback` 2370-2390).

## O2b-46. Coordination primitives mediated by the central scheduler (X-241 A14; adds to A14 mechanism 4)
- What it is: what the class reference adds to A14's mechanism 4. `Queue`: "multi-producer/multi-consumer queue. All
  metadata is sequentialized through the scheduler"; elements are futures or msgpack data; `get(batch=True)` returns
  all waiting elements, an integer that many; "This object is experimental". `Variable`: "a single mutable variable.
  All metadata is sequentialized through the scheduler. Race conditions can occur"; `delete` "affects all clients
  currently pointing to this variable". `Lock`: "Distributed Centralized Lock" built on `Semaphore`; same name in two
  processes coordinates them. `Event`: a single flag, false at start; `set` releases all waiters, `clear` makes them
  block. `Semaphore`: tracks leases on the scheduler up to `max_leases`; "The lifetime or leases are controlled using
  a timeout. This timeout is refreshed in regular intervals by the Client of this instance and provides protection from
  deadlocks or resource starvation in case of worker failure"; it "does not allow to release more often than it was
  acquired" (a warning, state unchanged); a release may be delayed "(e.g. scheduler overload)" but "will always be
  automatically released after a specific interval"; "a user should not retry this operation".
- Law: semaphore: acquire decrements a counter greater than zero, else waits for a release; at most `max_leases`
  holders ("an upper limit to the amount of parallel access to a specific resource").
- Sizes: `Queue(maxsize=0)` = unbounded; `Variable.set(timeout='30 s')`; `Semaphore(max_leases=1)`; timeouts may be
  strings such as "200ms"; configuration keys `distributed.scheduler.locks.lease-timeout` and
  `distributed.scheduler.locks.lease-validation-interval` (values not given).
- Conditions: Lock and Semaphore are "susceptible to lease overbooking": "if a lease is timing out, two or more
  instances could acquire the lock at the same time"; setting lease-timeout to `inf` prevents that, but "without lease
  timeouts, the Lock may deadlock in case of cluster downscaling or worker failures". Lock/Event timeouts count only
  time "in the scheduler", not "local coroutine time, network transfer time". A function that acquires and releases a
  semaphore has side effects and "can no longer be considered pure" (see O2b-30). Queue and Variable data pass through
  the scheduler: "it is wise not to send large objects. To share large objects scatter the data and share the future
  instead."
- Cannot do: Variable cannot prevent races; Lock cannot both exclude overbooking and avoid deadlock on worker loss (as
  quoted).
- Depends on: O2b-36 (scatter for large data); O2b-30 (purity).
- Place: `Queue` 2393-2442; `Variable` 2443-2485; `Lock` 2486-2524; `Event` 2525-2566; `Semaphore` 2567-2649.
