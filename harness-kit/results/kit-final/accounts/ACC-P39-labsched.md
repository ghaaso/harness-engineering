# Account P39: the job-running software of laboratories, with scheduling (kit final design, step 2)

Reader P39, 10 December 2026. Brief: `research-tree/build/briefs/KIT-FINAL-STEP2-READ.md`. Field account:
`research-tree/build/units/kit-redo/FIELD-KIT-labsched.md` (its head and its section list were read; it holds no entry
for any of the four texts below, so every entry here is new to it). In the field's own terms; nothing judged or carried
over.

| id | key | lines in the plain copy | lines read | entries written |
|---|---|---|---|---|
| X-245 | A18, Nextflow docs and design records | 2,684 over eight files | 2,684 (all eight whole) | 33 (P39-1 to P39-33) |
| X-250 | A22, Bux and Leser survey | 1,148 | 1,148 (whole) | 26 (P39-34 to P39-59) |
| X-256 | A25, CWL "Methods Included" | 743 | 743 (whole) | 18 (P39-60 to P39-77) |
| X-259 | A25, Galaxy 2018 update | 647 | 647 (whole; article body L255-360) | 10 (P39-78 to P39-87) |


Total: four texts, 5,222 lines read, 87 entries (P39-1 to P39-87).
## X-245. Nextflow documentation and design records (A18)

Plain copies are the files themselves (Markdown/MDX), under `research-runs\kit-arch-2026-12-01\A\nextflow-docs\`. Places
below are `<file>:<lines>`. Abbreviations: `ov` overview.mdx, `ex` executor.mdx, `wf` workflow.mdx, `cr`
cache-and-resume.mdx, `ag` agent.mdx, `lin` adr-20250508-data-lineage.md, `pc` adr-20260608-pipeline-composition.md,
`ap` adr-20260801-agent-primitive.md. All eight were read whole. The existing field account (FIELD-KIT-labsched.md)
has no Nextflow entry; everything below is new to it.

## P39-1. Execution order from data dependencies (dataflow) (X-245, A18)
- What it is: a pipeline is processes connected by dataflow channels and dataflow values; "The data dependencies
  between these processes implicitly determine the flow of execution" (ov:18). Order is "determined by their
  dependencies, not the order in which they are called" (ov:69). Each process "executes a *task* and emits a value
  for each input that it receives" (ov:71). A channel is "an asynchronous sequence of values"; a dataflow value is "an
  asynchronous value"; neither can be read directly, "but only through an operator or process" (wf:444-470).
  Operators consume and produce channels and are "glue logic between processes" (collect, combine, filter, flatMap,
  groupTuple, join, map, mix, view) (wf:482-506).
- Law: one task per input value received; a consumer runs when the producer emits (ov:69-71).
- Sizes: none stated.
- Conditions: none stated beyond the above.
- Cannot do: none stated.
- Depends on: none.
- Place: ov:14-73; wf:438-506.

## P39-2. Executor: separation of what a task computes from how it runs (X-245, A18)
- What it is: the process defines *what* task runs; the executor "determines *how* that task is executed in the target
  environment"; changing the executor in configuration moves the same pipeline between a computer, an HPC cluster and
  the cloud (ov:77; ex:8-10). Per task the engine creates a task directory in the work directory, writes the task
  script (`.command.sh`) and a wrapper (`.command.run`) that "stages the input files, runs the task script, and saves
  the outputs and exit status"; the executor submits the wrapper, and the engine "polls the status of each submitted
  task at a regular interval (see `executor.pollInterval`) until it completes" (ex:24-26).
- Law: none stated beyond the cycle stage, run, save outputs and exit status, poll (ex:26).
- Sizes: none for the cycle itself.
- Conditions: executor kinds and what each needs: local (development, small pipelines); cloud executors need a
  container for every process and the work directory in object storage (AWS, Azure, Google Batch) or a shared
  persistent volume (Kubernetes); HPC grid executors (SLURM, LSF, SGE) submit "each task as a job to a cluster
  resource manager", launched from a node that can submit jobs, with a work directory on a shared file system all
  compute nodes can access (ex:28-42). Default is `local` (ex:16; ov:79).
- Cannot do: none stated.
- Depends on: P39-3 (configuration).
- Place: ov:75-81; ex:8-42.

## P39-3. Executor limits on queued tasks and poll rate; several executors in one run (X-245, A18)
- What it is: the `executor` scope controls "how many tasks can be queued in parallel and how often to poll for task
  status"; settings can be set per executor with a `$name` scope; "Some settings have different default values for
  each executor" (ex:44-71). The executor is a process directive, so process selectors (by label or name) send
  different processes to different executors in one pipeline ("hybrid workloads"); the engine "automatically transfers
  input and output files between the local and remote work directories" (ex:22, 75-101).
- Law: none stated.
- Sizes (example configuration values, not defaults or measurements): `queueSize = 100`, `pollInterval = 30.s`;
  local executor `cpus = 8`, `memory = 32.GB` (ex:48-68).
- Conditions: the remote work directory "must contain at least one subdirectory" (ex:103-105); with Fusion all tasks
  use the remote work directory (ex:107-109).
- Cannot do: none stated.
- Depends on: P39-2.
- Place: ex:44-109.

## P39-4. Named workflows and composition; the call stack names each call (X-245, A18)
- What it is: a workflow is "a specialized function for composing processes and dataflow logic"; at most one entry
  workflow per script; named workflows declare inputs (`take:`) and outputs (`emit:`) and are called like functions
  (wf:8-30, 360-436). The return value of a call is the process outputs or workflow emits (wf:565). The same process
  called in different workflows gets a "fully qualified process name" from the workflow call stack (`flow1:tick`,
  `flow2:tick`), usable as a configuration selector that "takes priority over the simple process name" (wf:660-664).
- Law: "Processes and workflows can only be called by workflows. A given process or workflow can only be called once
  in a given workflow"; to use one several times, include it under several aliases (wf:551-563).
- Sizes: none stated.
- Conditions: parameters get defaults in the script and are overridden by command line, params file or config, in a
  stated order (wf:32-48).
- Cannot do: one call per process per workflow without an alias (wf:551).
- Depends on: P39-1.
- Place: wf:8-48, 360-436, 508-664.

## P39-5. Pipe and fork operators (X-245, A18)
- What it is: `|` chains processes, operators and workflows; `&` "can be used to call multiple processes in parallel
  with the same channel(s)"; results recombined with `mix` (wf:672-711).
- Law: none stated.
- Sizes: none stated.
- Conditions: "not supported when static typing is enabled" (wf:668-670).
- Cannot do: as in Conditions.
- Depends on: P39-1.
- Place: wf:666-722.

## P39-6. Recursion of a process or workflow, ended by a condition or a count (X-245, A18)
- What it is: a process or workflow is invoked again on the output of its previous iteration; `until` ends it on a
  condition, `times` limits the count (wf:732-757).
- Law: "A recursive process or workflow must have matching inputs and outputs, such that the outputs for each
  iteration can be supplied as the inputs for the next iteration" (wf:761).
- Sizes: example `times(3)` (wf:747).
- Conditions: preview feature behind `nextflow.preview.recursion`, added in 22.04 (wf:726-730).
- Cannot do: recursive workflows "cannot use *reduction* operators such as `collect`, `reduce`, and `toList`, because
  these operators cause the recursion to hang indefinitely after the initial iteration" (wf:763).
- Depends on: P39-1.
- Place: wf:724-763.

## P39-7. Declared workflow outputs, publishing, index files and labels (X-245, A18)
- What it is: an `output` block declares top-level outputs; each is assigned in the entry workflow's `publish:` section
  from any channel (wf:60). Files are published from the work directory to an output directory (default `results`)
  under a path per output, which may be a closure per value or per file (`>>`); nested lists, maps and tuples are
  scanned for files (wf:91-232). An index file (CSV, JSON or YAML) "preserves the structure of channel values,
  including metadata, which is more robust than encoding this information into file paths" (wf:234-290). Labels are
  attached to every file of an output and stored in the lineage store's `FileOutput` records (wf:292-333).
- Law: none stated.
- Sizes: added in 25.10, preview in 24.04, 24.10, 25.04 (wf:52-54).
- Conditions: files not from the work directory are not published unless `includeInputs` is true (wf:159); with `>>`
  only captured files are saved (wf:200); publishing may be conditional on parameters (wf:217-232). Outputs are meant
  to replace the `publishDir` directive (wf:56-58).
- Cannot do: none stated here; label granularity limits are in P39-23.
- Depends on: P39-20 (lineage store, for labels).
- Place: wf:50-358.

## P39-8. Task cache keyed by a task hash (X-245, A18)
- What it is: "All task executions are automatically saved to the task cache, regardless of the `-resume` option";
  the cache is "a key-value store, where each key-value pair corresponds to a previously-executed task" (cr:16). The
  hash is computed "for every task before it is executed" (cr:42). The task entry is "a serialized blob of the task
  metadata required to resume a task" (cr:48).
- Law: the hash covers: session ID; task name; container image; environment modules; Conda environment; Spack
  environment and CPU architecture; task inputs; eval commands (new in 25.10); task script; global variables
  referenced in the script; `ext` properties referenced in the script (new in 23.10); bundled scripts used; whether
  the task is a stub run (cr:22-36). "Nextflow also includes an incrementing component in the hash generation process,
  which allows it to iterate through multiple hash values until it finds one that does not match an existing execution
  directory. This mechanism typically aligns with task retries (i.e., task attempts), however this is not guaranteed"
  (cr:38-40). An input file is hashed from "its full path, last modified timestamp, and file size" (cr:131); the
  `lenient` mode drops the timestamp and uses path and size only (cr:141).
- Sizes: none stated.
- Conditions: the `cache` directive is on by default and can be switched off per process (cr:106-117).
- Cannot do: "If a process modifies its input files, it cannot be resumed" (cr:133-135).
- Depends on: P39-9.
- Place: cr:14-48, 119-141.

## P39-9. Resume: a cached task is reused only if the hash matches and its outputs are still present (X-245, A18)
- What it is: with `-resume`, the engine "checks whether the task cache contains a matching hash and whether the task
  outputs are still present in the work directory. If both conditions are met, the task is resumed. Otherwise, it is
  re-executed" (cr:42). Each task has a unique directory "based on its hash" where inputs are staged and outputs
  written (cr:83). On a resumed run: "If all the required outputs are present and the exit code is valid, then the
  task is successfully cached; otherwise, the task is re-executed" (cr:85). Resume is from the previous run by default
  or from a named session ID (cr:211-219).
- Law: reuse = (hash in cache) AND (all required outputs present) AND (valid exit code) (cr:42, 85).
- Sizes: none stated.
- Conditions: both the task cache (`.nextflow/cache`) and the work directory must be kept (cr:87). Compared with
  "checkpointing, a common practice used by HPC applications" (cr:9).
- Cannot do: see P39-11 for the listed causes of wrong reuse or wrong re-run.
- Depends on: P39-8, P39-10.
- Place: cr:6-12, 42, 79-87, 209-219.

## P39-10. Cache stores: one reader and writer locally, many in cloud storage (X-245, A18)
- What it is: the default store is `.nextflow/cache` under the launch directory, one subdirectory per session ID,
  backed by LevelDB (cr:52). The cloud cache uses cloud storage instead and "supports multiple readers and writers";
  it keeps the cache when a cloud VM is terminated (cr:56).
- Law: LevelDB: "the database for a given session ID can only be accessed by one reader/writer at a time", so
  `nextflow log` cannot query a run while it runs (cr:54).
- Sizes: none stated.
- Conditions: cloud cache needs `NXF_CLOUDCACHE_PATH`, history file off (`NXF_IGNORE_RESUME_HISTORY=true`), the
  session ID always given on resume, a run name always given (cr:58-77).
- Cannot do: as in Law.
- Depends on: P39-8.
- Place: cr:50-77.

## P39-11. Causes of cache failure (wrongly re-run or wrongly reused) (X-245, A18)
- What it is: a cache failure is "a task that was supposed to be cached was re-executed or a task that was supposed to
  be re-executed was cached" (cr:91). Listed causes: resume not enabled; cache directive off; modified inputs (input
  files, different session ID, process name, calling workflow name, container or Conda environment, task script,
  bundled script) (cr:119-129); inconsistent file attributes on shared file systems such as NFS, "inconsistent file
  timestamps", remedied by `lenient` mode (cr:137-141); a race on a global variable inside concurrently run operator
  closures, making emitted values "vary depending on the order of the concurrent operations" (cr:143-158); inputs
  merged from two channels without matching on a key, which are "incorrect and non-deterministic", remedied by `join`
  on the key before the call (cr:164-207).
- Law: any change in a hash component invalidates the cache (cr:121).
- Sizes: none stated.
- Conditions: the strict parser (25.04) forbids global variables declared in closures (cr:160-162).
- Cannot do: none stated.
- Depends on: P39-8, P39-9.
- Place: cr:89-207.

## P39-12. Diagnosing re-execution by comparing task hashes of two runs (X-245, A18)
- What it is: run twice with `-dump-hashes` (or `-dump-hashes json`), extract the `cache hash:` lines from each log,
  sort and diff; "the final diff can often reveal the exact change that caused a task to be re-executed" (cr:221-252).
  Since 25.04 a built-in comparison exists through data lineage (cr:254-256; see P39-22).
- Law: none stated.
- Sizes: none stated.
- Conditions: "some manual effort is required" (cr:230).
- Cannot do: none stated.
- Depends on: P39-8.
- Place: cr:221-256.

## P39-13. Agent as a task-shaped node (X-245, A18)
- What it is: an `agent` is "a process-like primitive for executing agentic tasks"; it "declares inputs and outputs,
  renders a prompt, calls a language model, and emits a result. Every agent run is an ordinary Nextflow task, so it
  receives work directory isolation, parallelism, retries, caching, and lineage" (ag:14). Agents need a runner where
  processes need an executor: `langchain4j` (in the JVM) or `pi` (each agent in a container) (ag:16). The design record
  calls the choice "agent-as-task": "Each invocation is one record-in / result-out node; multi-turn reasoning happens
  inside it, and multi-agent pipelines compose like multi-process pipelines" (ap:121); it is lowered "to a V2
  `TaskProcessor` whose body is the agent loop", with the harness "behind the `AgentRunner` SPI in a plugin" (ap:100).
- Law: "one invocation per input record, executed as a `TaskRun`, so parallelism, caching, resume, retry, lineage and
  reporting are inherited rather than rebuilt" (ap:81).
- Sizes: added in 26.10, preview (ag:8-12); plugin version example `nf-agent-pi@0.5.0` (ag:56).
- Conditions: agents do not inherit configuration from the `process` scope; directives in the definition win over
  config; agents run on the `local` executor by default (ag:359-363). The `langchain4j` runner does not support
  containers; `pi` requires one (ag:497-503).
- Cannot do (v1 non-goals): "Long-lived conversational agents and cross-invocation memory (one invocation → one
  result)"; no channel-aware orchestrator agents ("an agent does not subscribe to channels mid-loop"); no
  agent-to-agent invocation as tools ("composition is via channels"); no "Cost tracking, token budgets, prompt
  analytics"; no streaming of partial outputs (ap:89-96). Registry-based agent modules not supported (ag:336).
- Depends on: P39-2, P39-8.
- Place: ag:1-58, 338-363, 469-473, 495-503; ap:8-11, 79-121.

## P39-14. Declared tools; a tool call is itself a task (X-245, A18)
- What it is: tools are namespaced references `<family>[:<group>]:<name>`; "An agent only receives the tools it
  declares" (ag:219). Families: `nf:module_run` exposes included or local processes as tools; `fs` (read, write, edit,
  ls, grep, find) limited to the runner's sandbox; `shell:bash` only on `pi` (ag:221-227). When the agent calls a
  process as a tool, "Nextflow runs an `uppercase` task and serializes the task outputs as the tool call result. If
  the `uppercase` task fails, the agent run also fails" (ag:267). "Tool calls are sent back from the agent and executed
  by Nextflow. Module tool calls are run as tasks alongside agent runs" (ag:473). The design record: the selected
  modules "are pre-wired as dataflow gateways"; the agent "cannot invent a tool outside the declared set. Enforced by
  the language, not by prompt discipline" (ap:100, 132). Tool results, "including dispatch-level errors, are returned
  to the model so it can adapt within the loop" (ap:133). Tool descriptions and input/output schemas come from the
  module's `meta.yml` (ap:40, 85, 123).
- Law: wildcards only in the name segment, case-sensitive; multiple entries combined by union; omitting the name
  selects the whole group (ag:229-235).
- Sizes: none here (loop cap in P39-17).
- Conditions: a process must have a module spec or be typed to be a tool (ag:269). A file written by the agent can be
  passed to a tool only when the work directory is on a shared file system, "because files in a remote work directory,
  such as S3, are uploaded only when the agent task completes" (ag:271). On `langchain4j` the agent can read its work
  directory, staged inputs and outputs of module tool calls, and write only its work directory; on `pi` file tools are
  rooted at the work directory inside the container (ag:273-277).
- Cannot do: agent-to-agent calls as tools (ap:93).
- Depends on: P39-13.
- Place: ag:217-277, 473; ap:40, 85, 100, 123, 129-134.

## P39-15. Skills disclosed on demand (X-245, A18)
- What it is: skills are folders with `SKILL.md` files "that disclose instructions to the agent on demand". "The model
  sees each skill's name and description up front, reads the body through `activate_skill`, and bundled files through
  `read_skill_resource`. Skills do not execute code" (ag:281, 304). Local skills resolve to `skills/<name>/` beside the
  declaring file; remote ones are cloned from a git host and cached under `skills/.remote/` (ag:301-302). An agent
  module may carry its own skills and tools (ag:315-322).
- Law: none stated.
- Sizes: skills in the task hash are "capped at 64 files / 256 KB" (ag:490).
- Conditions: none stated.
- Cannot do: "Skills do not execute code" (ag:304).
- Depends on: P39-13.
- Place: ag:279-336.

## P39-16. Typed output checked against a schema; a missing output file is an error (X-245, A18)
- What it is: an agent has a single output, either typed (answered "as structured output") or an output expression
  (`stdout()`, `file()`, `files()`); several values go in a record (ag:94-99). For a typed output, "The type is provided
  to the agent as a JSON schema, and the agent's response is validated against the schema" (ag:191). Each input "is
  serialized as JSON and appended to the model message, so the agent sees it even if it isn't explicitly referenced in
  the prompt" (ag:101). A file output must be written by the agent when prompted; "If the agent doesn't write a
  required output file, a missing-output error is reported" (ag:187).
- Law: allowed types `Boolean`, `Float`, `Integer`, `List`, `Path`, `String`, or a record type (ag:213).
- Sizes: none stated.
- Conditions: a `Path` answer must be an existing file; relative paths resolve against the work directory (ag:215).
- Cannot do: none stated.
- Depends on: P39-13.
- Place: ag:90-215.

## P39-17. Agent loop bounds and other agent options (X-245, A18)
- What it is: the tool-calling loop is capped; large tool output is passed as a path, not inline; each model request
  has a timeout; options can be set per agent by name or label selectors, including negated names (ag:60-88, 365-439).
- Law: none stated.
- Sizes (defaults): `maxIterations` 20 (ag:76, 381); `maxToolOutputInlineSize` 32 KB, "bigger ones become path
  handles" (ag:385); `requestTimeout` 120 s (ag:393); `rpc.capabilityTimeout` 1 h, "Queuing budget for an agent task's
  one-time connection capability" (ag:413); `rpc.port` 0 picks an ephemeral port (ag:405); `rpc.tls` true (ag:417).
  Example selector values: `cpus = 2`, `maxRetries = 3` (ag:427-433).
- Conditions: `agent.rpc.*` settings are global and cannot be set per agent (ag:437-439). Provider resolution order:
  `agent.apiProvider`, then the host of `agent.baseUrl`, then the model prefix; credentials from config, then
  `NXF_AGENT_*` variables, then `<PROVIDER>_*` variables (ag:441-457). An unknown `apiProvider` "aborts the run"
  (ag:373).
- Cannot do: none stated.
- Depends on: P39-13.
- Place: ag:60-88, 338-467.

## P39-18. Agent caching: replay of a stored run, keyed on its full configuration (X-245, A18)
- What it is: "An agent run can be replayed from the cache on a resumed run" (ag:477). "Because language models are
  non-deterministic, resuming an agent run only replays a stored run. It is reproducible only in the sense that the
  inputs (task hash components) are the same" (ag:493). Editing declared skills or tools invalidates the cache
  (ag:324). The design record calls deterministic replay "Delivered, and the sharpest fit": "a replay is served only for
  that exact configuration. Editing a tool invalidates it" (ap:41).
- Law: the agent task hash includes runner, model, provider endpoint, instruction, goal, max iterations, prompt,
  inputs, output schema, skills, tools (ag:479-491).
- Sizes: skills capped at 64 files / 256 KB in the hash (ag:490).
- Conditions: `cache false` opts out (ag:493). The examples' `validate.sh -r` "also checks that each replays from cache
  on `-resume`" (ap:152).
- Cannot do: does not make a new model call reproduce the same answer; only replays (ag:493).
- Depends on: P39-8, P39-9, P39-13.
- Place: ag:324, 475-493; ap:41.

## P39-19. Credentials kept out of the task (X-245, A18)
- What it is: "Nextflow uses RPC to send provider credentials to containerized agents, and receive tool calls from
  them" (ag:507). "Credentials never enter the task environment, the task script, or the runner's credential store"
  (ag:511). Provider-specific credentials apply only to agents using that provider (ag:457).
- Law: none stated.
- Sizes: none beyond P39-17.
- Conditions: the driver host is inferred where possible, otherwise set by `agent.rpc.remoteHost` (ag:507).
- Cannot do: none stated.
- Depends on: P39-13.
- Place: ag:457, 505-511.

## P39-20. Lineage records with content-addressed identifiers (X-245, A18)
- What it is: every workflow run, task run and output file is recorded as a lineage record with a lineage ID (LID)
  (lin:47). Kinds: `WorkflowRun`, `TaskRun`, `WorkflowOutput`, `TaskOutput`, `FileOutput` (path, checksum, size,
  timestamps); each record has `version`, `kind`, `spec` (lin:53-65). Records refer to each other by LID, "forming an
  acyclic graph that can be traversed": `FileOutput.taskRun`, `TaskRun.input` (input files as `FileOutput` LIDs),
  `TaskRun.workflowRun` (lin:83-87). Files can be referred to as `lid://...` URIs (lin:89-93). The lineage store is "a
  key-value store of lineage IDs to lineage records", JSON files in a directory tree by default, and an extension
  point (lin:95-99). Agent runs are recorded as `AgentRun` (naming runner, model, instruction, prompt template, max
  iterations, output schema, tools, skills, inputs, workflow run), their results as `TaskOutput` (ag:513-562; ap:42).
- Law: "LIDs are unique and content-addressable" (lin:73). `TaskRun` LID = the task hash; `WorkflowRun` LID = hash of
  the record; output LID = run LID + `#output`; `FileOutput` LID = producing run LID + relative file path (lin:75-81).
- Sizes: schema version `v1beta1` (lin:67).
- Conditions: lineage must be switched on (`lineage.enabled = true`) (lin:110).
- Cannot do (non-goals): not modifying the cache system; not committing to CID, IPLD or OpenLineage; not committing to
  a storage model (lin:37-43).
- Depends on: P39-8.
- Place: lin:9-99; ag:513-562.

## P39-21. Lineage written by an observer at four events (X-245, A18)
- What it is: "Lineage records are saved during the workflow run using a trace observer" (lin:103).
- Law: workflow begins: save `WorkflowRun`; task completes: save `TaskRun`, `TaskOutput` and a `FileOutput` per output
  file; file published: save a `FileOutput` linked to the workflow run; workflow completes: save `WorkflowOutput`
  (lin:105-108).
- Sizes: none stated.
- Conditions: as P39-20.
- Cannot do: none stated.
- Depends on: P39-20.
- Place: lin:101-110.

## P39-22. Lineage queries: check for modification, diff two runs (X-245, A18)
- What it is: the `nextflow lineage` commands: `list`, `view`, `find` (by LID or labels), `check` ("whether an output
  file has been modified since it was produced (based on the checksum in the `FileOutput` record)"), `diff` ("compare
  two lineage records (useful for cache-invalidation diagnostics)"), `render` (HTML graph) (lin:114-121). `view` and
  `find` always produce JSON (lin:123). The problem it was made for: which version and inputs produced a file; "Why was
  a previously cached task re-executed on a resumed run?"; all files of a sample or label (lin:15-19); the runtime
  already produced this information "but most of it is discarded at the end of a run" (lin:21).
- Law: none stated.
- Sizes: none stated.
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: P39-20.
- Place: lin:13-35, 112-123.

## P39-23. Labels are coarse, index files fine (X-245, A18)
- What it is: workflow output labels can be set "per-run or per-output, but not per-sample or per-file"; they are
  "experimental", and "it is not yet clear which use cases coarse-grained labels will satisfy" (lin:129). An index file
  holding paths and metadata "is a fine-grained alternative" (lin:131). Organising outputs by metadata in file paths
  "is arbitrary and error-prone, as it relies on users already knowing how outputs are organized" (lin:23). Design
  principles stated for an outside platform: the lineage graph as "the source of truth"; search by metadata as "the
  primary way to find data"; an index needed for real-time search; datasets as "saved lineage queries" (lin:135-142).
- Law: none stated.
- Sizes: none stated.
- Conditions: none stated.
- Cannot do: per-sample or per-file labels (lin:129).
- Depends on: P39-7, P39-20.
- Place: lin:23, 125-142; wf:234-333.

## P39-24. An acyclic record graph: outputs recorded apart from runs (X-245, A18)
- What it is: "the identity of a run is determined only by the code and inputs, not the outputs", so outputs are
  separate records; "an upstream record cannot depend on a downstream record (the lineage graph must be *acyclic*)";
  this means an output cannot be fetched directly from its run, hence the `#output` pseudo-LID (lin:160-166). Rejected
  alternative: a `WorkflowLaunch` record at start and a `WorkflowRun` written at completion holding the outputs
  (lin:168-173).
- Law: as quoted (lin:162-164).
- Sizes: none stated.
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: P39-20.
- Place: lin:160-184.

## P39-25. Lineage layered over the cache and work directory, tied to storage location (X-245, A18)
- What it is: lineage "is implemented as a supplemental layer on the existing data model (metadata cache, work
  directory)"; records refer to files by work-directory path, so "If the work directory were moved, the corresponding
  lineage records would be invalidated" (lin:188). The unified alternative (outputs stored in the lineage store as
  content-addressable blobs) is deferred "when the lineage system is more mature" (lin:190-192).
- Law: none stated.
- Sizes: none stated.
- Conditions: none stated.
- Cannot do: survive a move of the work directory (lin:188).
- Depends on: P39-20.
- Place: lin:186-192.

## P39-26. Pipeline composition: a whole pipeline called as a named workflow in the same run (X-245, A18)
- What it is: a pipeline (its `params`, entry workflow and `output` trio) is included and called like a named workflow,
  so the included pipeline "participates in the including pipeline's dataflow graph (same session, same DAG, same work
  dir), enabling incremental reaction to emitted outputs" (pc:40, 54-60). The `output` block becomes the `emit:`
  section; all outputs are a `Channel` or a `Value<T>` (pc:101-102). "The handoff is a channel, not a file": the
  downstream pipeline begins on each sample "as soon as it is emitted" by the upstream one (pc:381).
- Law: goal "Preserve reproducibility: an included pipeline should produce the exact same results as it would when
  executed directly. Transitive dependencies should not be silently altered to reduce duplication" (pc:42).
- Sizes: ADR version 1.4, 2026-09-25 (pc:7-13).
- Conditions: included with the `workflow` keyword and aliased; both scripts must use static typing (pc:98-99). Each
  included pipeline keeps its own `modules/` directory, so two pipelines "can depend on different versions of the same
  module without conflict" (pc:289).
- Cannot do (non-goals): nested Nextflow-in-Nextflow execution, "which forfeits dataflow composition"; remote pipeline
  inclusion (deferred); remote pipeline execution (pc:44-50). Including another pipeline's `output` block was removed
  in 1.4 (pc:13).
- Depends on: P39-4.
- Place: pc:9-102, 259-385.

## P39-27. Included parameters as a partial record type; overrides that cannot be detected (X-245, A18)
- What it is: an included pipeline's `params` block can be imported as a record type; it is "partial: every field is
  nullable, and defaults are not pre-filled. The included pipeline applies its own defaults and validates its required
  params when it is called" (pc:104-127). A missing required param therefore errors "at the `NFCORE_RNASEQ()` call
  rather than at launch" (pc:383).
- Law: none stated.
- Sizes: none stated.
- Conditions: when the calling pipeline overrides a param the user also supplied, the user's value "is resolved at
  launch and then discarded": an invalid `Channel` samplesheet still fails the run; a valid value "is ignored without
  any notice to the user" (pc:169-174).
- Cannot do: detect such an override at launch, because "the override is an arbitrary expression in the entry
  workflow"; a post-check for unread `Channel` params "only works for `Channel` params, and it can't distinguish an
  overridden param from one that is unused for another reason" (pc:176).
- Depends on: P39-26.
- Place: pc:104-127, 169-176, 383.

## P39-28. What inclusion captures, and the rules that make a pipeline includable (X-245, A18)
- What it is: "Pipeline inclusion only captures the pipeline's main script and included modules. It does not capture
  external context such as config or the `lib` directory" (pc:131). Five practices: params in the script `params`
  block, referenced only in the entry workflow and `output` block; no project-level assets (`projectDir`, `bin`, `lib`);
  defaults of `ext` in the process definition; software dependencies in the process definition, not config; outputs by
  the `output` block, not `publishDir` (pc:133-141). Plugins used by an included pipeline must be declared in the
  meta-pipeline's config (pc:163-167).
- Law: "None of these constraints are absolute. All of them can be circumvented by manually replicating the external
  context in the meta-pipeline" (pc:143).
- Sizes: none stated.
- Conditions: none stated.
- Cannot do: infer plugins from the inclusion (pc:165).
- Depends on: P39-26.
- Place: pc:129-167.

## P39-29. Configuration under composition: global settings redeclared, process settings included and scoped (X-245, A18)
- What it is: "the config of each included pipeline is not loaded, so the meta-pipeline must provide it" (pc:389).
  Global config (config params, resources, environment profiles, reports, manifest, plugins) "can't be merged" and is
  recreated (pc:391-416). Process config kept in its own file (`conf/modules.config`) is included by both the pipeline
  and the meta-pipeline (pc:418-424). Processes of an included pipeline "are scoped by the include alias", so qualified
  selectors override them (pc:428-441).
- Law: process selectors "should be written in a way that is correct both when a pipeline is executed directly *and*
  when it is called by a meta-pipeline" (pc:426).
- Sizes (example values): `max_cpus = 16`, `max_memory = '128.GB'`; `cpus = 6`, `memory = 24.GB`; `cpus = 12`,
  `memory = 72.GB` (pc:403-440).
- Conditions: none stated.
- Cannot do: merge the included pipelines' global config (pc:391).
- Depends on: P39-26, P39-4.
- Place: pc:387-443.

## P39-30. Pipeline chaining, the rejected alternative (X-245, A18)
- What it is: pipelines run in sequence by `nextflow run`, from a shell script, a `NEXTFLOW_RUN` process, or a
  platform action, each passing a serialized output file to the next (pc:180-239). It "works with any Nextflow pipeline
  out of the box" (pc:241).
- Law: downsides stated: "It forfeits dataflow composition. The developer must serialize/deserialize samplesheet files
  instead of passing channels directly between pipelines. Each pipeline must complete before the next pipeline can
  start"; it "requires an external workflow system" (pc:243-247).
- Sizes: none stated.
- Conditions: "practical for certain use cases, such as simple chains (A -> B -> C) of off-the-shelf pipelines"
  (pc:249).
- Cannot do: start the next stage before the previous completes (pc:245).
- Depends on: none.
- Place: pc:178-249.

## P39-31. Agentic map-reduce as fan-out and fan-in in the dataflow graph (X-245, A18)
- What it is: "A single agent with one long context does not survive a real workload; the pattern the field is
  settling on is agentic map-reduce: plan, shard deterministically, map agents in parallel over bounded shards, then
  reduce. It gives coverage by construction and keeps cost proportional to the relevant work rather than to the size of
  the input" (ap:20, citing Devin). In a dataflow model "a node awaits its inputs and fires when values arrive"; "the
  shard is a process, the map is an agent over a channel, the reduce is the same agent over a collected one" (ap:24).
  Building this outside the engine "means rebuilding concurrency control, work distribution and gather semantics that a
  dataflow runtime already has" (ap:24).
- Law: the quoted rule: "Put agents where reasoning is required -- synthesizing the decomposition function, inspecting
  the shards, and the reduction. Everything else is deterministic" (ap:22).
- Sizes: none stated.
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: P39-1, P39-13.
- Place: ap:20-24, 82; example `examples/agents/15_map-reduce` (ap:75).

## P39-32. Agent placed inside the engine rather than an outside harness (X-245, A18)
- What it is: today "agentic compute sits outside the engine: an external harness calls in over MCP or a platform API
  to launch pipelines, with its own provenance model, its own retry semantics, its own concurrency model, and no shared
  work directory. Every requirement above then has to be solved again inside that harness" (ap:30). The record proposes
  "make the agent a node in the workflow graph" so that "An agent's decisions then become subject to the same
  execution, caching, provenance and container machinery as every other task" (ap:32). Mapping stated: "replay is
  caching, audit is lineage, skill distribution is module distribution, local-first deployment is portability" (ap:18).
  Doing it with an ordinary process calling a harness needs boilerplate: harness support, caching only relevant inputs,
  schema enforcement of outputs, correct lineage record, dynamic workflows over modules (ap:52-62). An agent is
  packaged as a module with its skills and tools, versioned and aliased (ap:26-28, 83).
- Law: decision driver "a non-deterministic step must inherit the same guarantees a deterministic one gets. That means
  container-pinned dependencies, an executor-agnostic work dir, a content-addressed cache key, and a lineage record"
  (ap:79).
- Sizes: none stated.
- Conditions: zero impact on existing `process`, `workflow`, `function` declarations (ap:87).
- Cannot do (gaps the record names): no declaration or enforcement of validation tiers ("the most consequential
  unaddressed item"); benchmarking infrastructure; detector libraries; population and equity metadata; BioCompute
  Object emission and bundle signing; nothing implements the registered-versus-executed trace comparison (ap:42-47, 96).
- Depends on: P39-13, P39-18, P39-20.
- Place: ap:12-50, 52-96.

## P39-33. A perturbation test for whether a construct is agentic (X-245, A18)
- What it is: the cited paper's definition has four necessary conditions (autonomy, domain constraint, iterative
  refinement, natural-language mediation), made testable by "a perturbation test: a system fails to qualify as
  agentic if, given identical input with a perturbed intermediate result, it does not alter its execution strategy"
  (ap:127). The record maps each condition to a mechanism: runtime tool choice up to `maxIterations`; tools limited to
  declared modules; tool results and errors returned to the model; prompt, instruction and goal (ap:129-134).
- Law: as quoted (ap:127).
- Sizes: none stated.
- Conditions: none stated.
- Cannot do: the counter-position quoted: workflow managers' "workflows are specified in advance by a human developer";
  "what makes the DAG insufficient is that it is fixed in advance" (ap:140-142).
- Depends on: P39-13, P39-14.
- Place: ap:125-142.

## X-250. Bux and Leser, "Parallelization in Scientific Workflow Management Systems", arXiv 1303.7195v1, 2013 (A22)

Plain copy: `research-runs\kit-arch-2026-12-01\A\bux-leser-survey\text.txt`, 1,148 lines, read whole (1-1148; lines
1038-1147 are the reference list). Places are `L<lines>`. The figures' drawn content (lines 25-35, 90-112, 165-353,
365-533, 545-618, 657-846, 926-980) is extracted text of diagrams; only the numbers it carries are used, as marked.
The row names this text as one of "four surveys"; this file holds this one survey only.

## P39-34. Three levels of a workflow: abstract, concrete, physical; planning and scheduling (X-250, A22)
- What it is: a scientific workflow is "compositions of sequential and concurrent data processing tasks, whose order is
  determined by data interdependencies", usually a DAG with tasks as nodes (L23). An abstract workflow is "a
  concatenation of conceptual processing steps"; assigning actual methods gives a concrete workflow, and if done
  automatically "it is called workflow planning"; assigning input data and tasks to physical resources "is called
  scheduling and results in a physical and executable workflow" (L23). The lifecycle has four phases: design and
  composition; mapping to resources (scheduling); execution; recording of metadata and provenance (L36, L76).
- Law: none stated.
- Sizes: genomic data "found to double every nine months" (L86); sequencing throughput "from kilobytes to terabytes per
  day" (L10).
- Conditions: most systems "operate on concrete workflows by requesting users to specify compositions of concrete
  processing tasks" (L76).
- Cannot do: none stated.
- Depends on: none.
- Place: section 1, L13-36, L76-86.

## P39-35. Degree of parallelism (X-250, A22)
- What it is: parallelization distributes a workflow's workload over nodes by "subdividing either the set of workflow
  tasks or the input data (or both)" (L159).
- Law: degree of parallelism defined "as the number of concurrently running machines or threads at any given time",
  varying with the type of parallelism used (L159).
- Sizes: Figure 9 example: degree of parallelism two on resources A and B (L353).
- Conditions: the concepts "apply equally well to the level of multiple machines or multiple threads on a single
  machine" (L160).
- Cannot do: none stated.
- Depends on: none.
- Place: section 2.1, L158-160.

## P39-36. Task parallelism (X-250, A22)
- What it is: tasks of a workflow distributed over independent nodes; "only applicable to tasks located on parallel
  branches of the workflow" (L162). Its advantage: "existing workflows need not be adjusted", because "the graph
  structure of the workflow alone provides sufficient information" (L163).
- Law: "The maximum number of parallel tasks can be computed easily in advance by analyzing the workflow structure";
  "tasks requiring input data from several concurrent parent tasks have to wait until all parent tasks have finished
  execution. Buffering of intermediate results or synchronization of task execution is therefore required" (L162).
- Sizes: Figure 9, degree two (L353).
- Conditions: "Data dependencies and the overall number of components within the workflow graph strongly limit
  opportunities"; choosing the scheduling strategy "is not trivial, as parallel tasks might exhibit varying runtimes"
  (L162).
- Cannot do: "the achievable degree of parallelism is fairly limited for workflows which are mostly comprised of
  sequential tasks" (L163).
- Depends on: P39-35.
- Place: section 2.1 "Task parallelism", L161-163, Figure 9 caption L353.

## P39-37. Data parallelism (X-250, A22)
- What it is: data "is split into distinct chunks, each of which is processed on a different compute node"; the
  workflow or a part of it "is replicated on each compute node for a different fragment of the data" (L356). Three
  techniques: (1) manual split and replicate tasks (task parallelism); (2) a language with inherent data parallelism,
  such as MapReduce; (3) tasks annotated post hoc with metadata on how data is processed in parallel (L358).
- Law: "Depending on the granularity of data (i.e., how many chunks the data can be split into), very high degrees of
  parallelism are achievable" (L356).
- Sizes: none stated.
- Conditions: "only feasible if data can be split into independent chunks"; most suitable for "embarrassingly
  parallel problems"; read alignment is (each read maps independently), variant calling is not, "since all reads
  overlapping a position in the reference have to be considered jointly" (L357). For tasks not embarrassingly parallel
  "additional effort has to be put into how to split and merge input and output files" (L533).
- Cannot do: all three techniques "require either additional expenditures from the user or extended functionality from
  the SWfMS"; they "vary strongly in effort to set up and potential for parallel execution" (L358).
- Depends on: P39-35.
- Place: section 2.1 "Data parallelism", L355-358; Figure 10 caption L533.

## P39-38. Pipeline parallelism and the pipeline blocker (X-250, A22)
- What it is: "sequential steps of data processing are executed simultaneously on different parts of the input data";
  partial output "is passed to follow-up tasks for immediate consumption - similar to workers on an assembly line"
  (L360). Compared with task parallelism it is not limited to parallel branches, "resulting in a potentially higher
  degree of parallelism"; compared with data parallelism, the order of fragments and the assignment of tasks to nodes
  "are determined in advance and restricted by the concept of the pipeline"; at finest granularity it is close to
  streaming (L361-363).
- Law: a pipeline blocker is a task that "requires input data to be present as a whole before it is able to start
  execution"; example: sorting (L535); variant calling "can't commence until reference alignment has finished
  processing all of its data" (L265), giving a synchronization point (L421).
- Sizes: none stated.
- Conditions: if sequential tasks vary in cost, "advanced scheduling and buffering of intermediate results is
  essential" (L535). One node per task "certainly isn't the optimal assignment if the tasks vary strongly in their
  computational cost"; "Additional resources could be assigned to slower tasks" (L421, L536).
- Cannot do: pass a pipeline blocker without synchronization (L535).
- Depends on: P39-36, P39-37.
- Place: section 2.1 "Pipeline parallelism", L359-363, L535-536; Figure 8 caption L265; Figure 11 caption L421.

## P39-39. Hybrid of task, data and pipeline parallelism (X-250, A22)
- What it is: the three types "are not antagonistic by any means and can be combined for increased effect": alignment
  data parallel over fragments, then later steps as a pipeline (L538). "the abundance of parallelization techniques
  complicates the act of scientific workflow scheduling" (L539).
- Law: none stated.
- Sizes: none stated.
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: P39-36, P39-37, P39-38.
- Place: section 2.1 "Hybrid schemes", L537-539; Figure 12 caption L618.

## P39-40. Infrastructures: cluster, grid, cloud, and the variability of shared machines (X-250, A22)
- What it is: a cluster is "a set of tightly connected computers which operate as a single system", with high up-front
  cost (L542); a grid connects heterogeneous, geographically distant resources of different owners (L620); a cloud
  rents compute and storage on demand, "pay-per-use", as IaaS, PaaS or SaaS (L621-624). Elasticity, "the possibility
  to provision additional resources at runtime", "has not been utilized to full capacity by SWfMS" (L625). In clusters
  "data locality is less of an issue"; they are more homogeneous but limited in scalability (L630).
- Law: none stated.
- Sizes (from cited studies): EC2 response times of CPU- and I/O-intensive applications vary "by a factor of four and
  two respectively"; network between virtual machines varies "by a factor of up to 1.7"; I/O performance "by a factor
  of up to 2.7, depending on how many virtual machines performed I/O operations on the same physical hardware" (L626).
  Montage comparison with "up to four utilized CPUs"; tasks with runtimes "on the order of a few seconds" (L627).
- Conditions: "compute clouds are far more heterogeneous and dynamic than commonly perceived", which "translates into
  an elevated importance of adaptivity in scheduling" (L626).
- Cannot do: in grid and cloud, Montage showed "substantial wide-area data transfer and delays in instantiation of
  large amounts of short tasks, leading to performance degredation" (L627).
- Depends on: none.
- Place: section 2.2, L540-630.

## P39-41. Workflow scheduling as an NP-complete mapping, approached by heuristics (X-250, A22)
- What it is: scheduling maps concrete tasks to physical resources, usually "optimizing a cost function which can
  incorporate estimates for task runtimes and compute resource performance", sometimes network transfer; other targets
  (money, data security) are possible (L632).
- Law: "scheduling scientific workflows is NP-complete in the number of workflow tasks (by reduction from Minimum
  Multiprocessor Scheduling)"; "Scheduling is therefore typically approached heuristically, for instance by restricting
  the scheduling perimeter (i.e., the maximum number of tasks considered for scheduling at the same time)" (L633). Large
  data volumes and data dependencies separate it "from traditional scheduling in operating system design" (L633).
- Sizes: none stated.
- Conditions: none stated.
- Cannot do: the survey does not examine money or security objectives (L632).
- Depends on: P39-42.
- Place: section 2.3, L631-633.

## P39-42. Runtime estimates: empirical, analytical, simulation (X-250, A22)
- What it is: schedulers benefit from estimates of task runtimes, node performance and transfer rates; "The accuracy of
  task runtime estimates is known to largely affect scheduling and overall workflow completion time" (L634). Empirical
  models treat tasks as black boxes from past performance (provenance makes this "a promising technique"); analytical
  models describe a task's mechanics as composed functions from historical data; simulation (sampling) runs a small
  subset of real or artificial input on the resources and times execution and transfer (L635-637).
- Law: none stated.
- Sizes: none stated.
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: none.
- Place: section 2.3, L634-637.

## P39-43. Static scheduling, HEFT (X-250, A22)
- What it is: "schedules are assembled prior to workflow execution and strictly abided at runtime"; good "in
  controllable or homogeneous compute environments", but "variations in resource performance can strongly impair
  overall execution time"; Pegasus is an example (L642). HEFT: the graph is traversed from end to beginning; estimated
  times to finish are computed at each node from expected execution and transfer times; "tasks with highest expected
  time to overall workflow completion are mapped onto faster resources" (L643).
- Law: as quoted (L643).
- Sizes: worked example on three resources A, B, C (Figure 13, arbitrary time units; data transfer ignored): the HEFT
  schedule run with actual times finishes at 34 (L643). Figure 13 estimated/actual pairs as extracted, per resource, in
  the order alignment, calling, characterization, association: A 5/8, 3/2, 5/4, 3/5; B 5/7, 3/4, 3/2, 3/5; C 2/3, 3/4,
  5/5, 2/4 (L671-725; read from the extracted figure, order of extraction assumed).
- Conditions: resources assumed constant in performance in the example (L727).
- Cannot do: react to estimate errors at runtime (L642).
- Depends on: P39-41, P39-42.
- Place: section 2.3 "Static scheduling", L641-643; Figure 13 L657-727; Figure 14 L729-847.

## P39-44. Job queue scheduling (X-250, A22)
- What it is: tasks assigned "in first-come-first-serve manner at runtime"; the scheduler "is oblivious to both the
  runtime statistics of the distributed compute infrastructure as well as the characteristics and requirements of
  individual workflow tasks" (L645). Greedy form: "tasks are put into a FIFO queue as soon as they're ready to execute.
  Idle compute resources extract tasks from this queue" (L646-648).
- Law: as quoted.
- Sizes: same example: total execution time 30 (L648).
- Conditions: none stated.
- Cannot do: use task or resource characteristics (L645).
- Depends on: none.
- Place: section 2.3 "Job queue scheduling", L644-648.

## P39-45. Adaptive scheduling (X-250, A22)
- What it is: "Adaptive scheduling denotes the ability to adjust workflow execution to a dynamically changing compute
  infrastructure at runtime with the aim of minimizing time to workflow completion" (L639). An adaptive scheduler
  "actively monitors the computational infrastructure" and either re-schedules a prepared schedule or suspends resource
  assignment "until a task is ready to execute" (DAGMan, Swift) (L650). A fully adaptive one uses both current resource
  statistics and task requirements, e.g. an I/O-intensive task to a resource with above-average I/O throughput (L651).
  In the example, each resource "keeps track of its execution times for certain tasks and compares their performance to
  other resources. Whenever it finishes the execution of a task, it chooses to execute a new task for which it knows to
  exhibit above average performance or for which it has not obtained performance statistics yet" (L652).
- Law: as quoted (L652); "reorganization of task execution at runtime comes at a cost, so there is a tradeoff to
  consider" (L651).
- Sizes: same example: 25 units, against 30 (job queue) and 34 (static HEFT, actual) (L643, L648, L652).
- Conditions: needed when performance is unstable on shared infrastructure or resource sets change (L639).
- Cannot do: none stated beyond the cost trade-off.
- Depends on: P39-42.
- Place: section 2.3, L639-652.

## P39-46. Swift: dispatch when inputs are ready, and a success score per resource (X-250, A22)
- What it is: "a task is dispatched for execution in a distributed environment as soon as all its input parameters are
  available. As data dependencies are resolved, the workflow is expanded dynamically at runtime" (L872). Failure
  recovery by "retry, restart, and replication", and provenance tracking (L874).
- Law: "For each known compute resource, the Swift execution engine maintains a score which increases with each
  successful task execution and decreases with each failed attempt. Tasks are assigned reactively to compute resources
  at runtime and the higher the score of a resource the more tasks will be assigned to it" (L874).
- Sizes: none stated.
- Conditions: none stated.
- Cannot do: "it can't utilize elasticity in the form of provisioning of additional compute resources at runtime"
  (L874).
- Depends on: P39-45.
- Place: section 3.1.1, L871-875.

## P39-47. Condor ClassAds: matching tasks and machines by advertised requirements and preferences (X-250, A22)
- What it is: Condor, a batch scheduler for high-throughput computing "originally designed to scavenge idle
  workstations", emphasizes "job checkpointing, recovery, and migration" (L877). ClassAds describe "requirements and
  preferences for matchings between tasks and compute nodes" (e.g. a machine accepts tasks only if its load is low and
  it has been idle an hour; a task prefers good floating-point performance); "new tasks are scheduled on the compute
  resource with the best matching ClassAd" (L877).
- Law: as quoted.
- Sizes: example "idle for an hour" (L877).
- Conditions: adaptive only "provided the ClassAds are specified such that machines with a high workload are less
  likely to be assigned new tasks" (L877).
- Cannot do: none stated.
- Depends on: none.
- Place: section 3.1.2, L877.

## P39-48. DAGMan: release of ready tasks one at a time, and the rescue DAG (X-250, A22)
- What it is: DAGMan runs as a Condor job, "submitting workflow tasks which are ready for execution to Condor one at a
  time"; "In case of failure, DAGMan compiles a rescue DAG from which execution can be resumed" (L895).
- Law: a task "is not submitted for execution until all of its input data is available" (L895).
- Sizes: none stated.
- Conditions: data movements "have to be explicitly specified within the workflow DAG" (L895).
- Cannot do: data parallelism and pipelining "are not natively supported"; DAGMan "does not communicate with the Condor
  scheduler, hence advanced workflow characteristics such as task runtime estimates are not considered" (L895).
- Depends on: P39-47.
- Place: section 3.1.2, L878, L895-896.

## P39-49. Pegasus: DAG transformers that prune finished work and cluster short tasks; four static strategies (X-250, A22)
- What it is: Pegasus is "a collection of DAG transformers which iteratively translate a concrete workflow into an
  executable DAGMan workflow", keeping catalogs of resources, data replicas and software (L898). It "prunes and
  optimizes workflow structure by omitting tasks for which output data has been computed previously and by clustering
  short-running tasks into joint DAGMan jobs" (L898). Its tasks are location-specific and override ClassAds (L899).
- Law: strategies: Random; Round-Robin ("evenly distributed among resources, independent of the associated
  computational cost"); Group (user groups run on one resource); HEFT ("Pegasus assumes default costs for data
  communication, whereas the runtime for tasks has to be specified by the user") (L900-904). "All these scheduling
  strategies result in a static schedule" (L905). Adaptive extension (Lee et al.): "job queues on execution sites are
  observed and compared. In case of sustained discrepancies, Pegasus re-schedules the workflow from the current point of
  execution" (L905).
- Sizes: none stated.
- Conditions: productive version: task parallel, grid and cloud, static schedule (L906).
- Cannot do: none stated beyond the static schedule.
- Depends on: P39-43, P39-48.
- Place: section 3.1.3, L897-906.

## P39-50. A single node evaluating the workflow as a bottleneck; distributed engines (X-250, A22)
- What it is: textual languages "can manage execution of thousands of tasks in parallel", but "evaluation of workflow
  files (e.g., Swift scripts) is performed on a single node", which "may constitute a bottleneck for workflows
  consisting of very large numbers of shortrunning tasks" (L908). Turbine distributes the engine over nodes (dependency
  resolution, task distribution, load balancing, global data storage) (L908). Oozie, on Hadoop, splits submitted DAGs
  into sub-tasks dispatched to a cluster (L909).
- Law: none stated.
- Sizes: Turbine "shown to be able to distribute more than 20,000 workflow tasks per second" (L908); Oozie used by
  Yahoo! "for execution of more than 770,000 workflows" (L909).
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: none.
- Place: section 3.1.4, L907-909.

## P39-51. A relational algebra of workflow operators (X-250, A22)
- What it is: data as relations; tasks interpreted as one of four operators, Map, SplitMap, Reduce, Filter,
  "characterized by the ratio at which they consume and produce tuples"; compositions "can be structurally optimized by
  applying concepts of database query optimization, such as predicate pushdown"; the relational view lets the scheduler
  "automatically distribute fragments of the workflow and parts of the data" (L911).
- Law: operator kinds by consumption-to-production ratio (L911).
- Sizes: none stated.
- Conditions: "Different scheduling strategies have been shown to yield runtime gains, depending on workflow structure
  and its opportunities for structural optimization" (L911).
- Cannot do: none stated.
- Depends on: none.
- Place: section 3.1.4, L911.

## P39-52. Sending only the heaviest tasks out; declared fragment and merge rules (X-250, A22)
- What it is: SciCumulus lets scientists wrap "computationally intensive tasks of their existing workflows into
  SciCumulus cloud activities", with components for upload, dispatch, download and provenance capture; "By using
  predefined or custom cartridges, users can specify how data is to be fragmented before and merged after processing";
  also parameter sweeps (L912). PaPy: tasks as Python functions, a worker pool over local and remote resources, input
  split into chunks (L913).
- Law: none stated.
- Sizes: none stated.
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: P39-37.
- Place: section 3.1.4, L912-913.

## P39-53. Dryad and Nephele: start on the first record, greedy queue by default (X-250, A22)
- What it is: Dryad maps DAGs to resources and, unlike file-only exchange in Pegasus, supports network or
  shared-memory communication, enabling pipelining "in which tasks start execution as soon as at least one input record
  is available at each input port" (L920). Tasks may carry preferences or constraints on resources; "the default
  scheduling strategy of Dryad is a job queue in which new tasks are greedily assigned to the first available resource"
  (L920). Nephele adds dynamically scalable infrastructure; users can cluster short tasks on one resource or split long
  ones; "If no annotations are provided by the user, the Nephele scheduler assigns each task to its own compute
  resource" (L921).
- Law: as quoted.
- Sizes: none stated.
- Conditions: Dryad was built for static environments (L921).
- Cannot do: dataflow languages out of scope of the survey: no domain libraries, no published domain workflows,
  restrictive query syntax (L919).
- Depends on: P39-38.
- Place: section 3.1.5, L914-922.

## P39-54. Graphical systems: a ready queue and a thread pool on one machine; Taverna's implicit iteration (X-250, A22)
- What it is: graphical systems run workflows "only on a single machine"; "tasks with available input data are usually
  put into a job queue and executed by replicate workers from a thread pool" (L944-945). Large workflows are composed
  from nested subworkflows because graphical representation "becomes problematic for large workflows consisting of
  hundreds or thousands of tasks" (L924). Taverna: a task starts when input is at all its ports; one thread per task, a
  user-set maximum; "If a task receives a list of data items on an input port where a single item is expected, each
  element of the list is processed by a replicate of the task in a separate thread"; each item passes on immediately,
  giving "multiple replicate data processing pipelines running concurrently" (L949).
- Law: as quoted (L949).
- Sizes: none stated.
- Conditions: none stated.
- Cannot do: Taverna uses only one machine and has no scheduling "more sophisticated ... than a job queue" (L948, L951).
- Depends on: P39-38, P39-44.
- Place: section 3.2, L923-951.

## P39-55. KNIME: declared data-parallel nodes, chunks four times the thread pool, no pipelining (X-250, A22)
- What it is: ready tasks go to a queue served by a user-limited thread pool; a node's designer must declare it fit for
  data parallelism; then each chunk "is processed by a replicate task and aggregate results are merged as soon as all
  threads have finished execution" (L954).
- Law: "KNIME automatically splits the entire input data into four times as many chunks as the size of the thread pool"
  (L954).
- Sizes: chunks = 4 x thread-pool size (L954).
- Conditions: only for nodes declared data parallel (L954).
- Cannot do: "KNIME does not support pipeline parallelism, as a task can't start execution until all of its parent tasks
  have processed all of their data"; no grid or cloud by default (L954-955).
- Depends on: P39-37.
- Place: section 3.2.2, L952-955.

## P39-56. Kepler directors: the execution model chosen per workflow (X-250, A22)
- What it is: a director fixes "how a workflow is processed, i.e., which scheduling technique should be employed"
  (L983). SDF and DDF run the whole workflow in one thread; PN gives each task a thread, with data items "stored in a
  buffer" at child input ports, and "supervises workflow execution by monitoring buffer sizes and instructing threads to
  process new data items when available" (L984). SDF schedules statically before execution; DDF and PN at runtime
  (L984). Guideline: independent threads or distribution needed, use PN; else constant production/consumption rates,
  SDF ("pre-calculated firing rules, fastest execution"); else DDF ("actors with variable consumption rates")
  (L957-980).
- Law: as quoted.
- Sizes: none stated.
- Conditions: none stated.
- Cannot do: no server implementation or distributed execution (L983). A MapReduce actor showed "clearly inferior
  performance" against plain Hadoop on word count, "most likely the consequence of the Kepler engine having to be
  initiated separately and repeatedly for each of the map and reduce tasks" (L987).
- Depends on: none.
- Place: section 3.2.3, L957-988.

## P39-57. Life-science portals: whole workflows per machine, not split (X-250, A22)
- What it is: Galaxy workflows are assembled in a browser, shared, and run on a public or private server (L992).
  CloudMan "does not distribute tasks or data of an individual workflow among virtual machines. It merely allows
  multiple workflows to be run on different virtual machines" (L992). Tavaxy integrates Taverna and Galaxy workflows
  (L993). Conveyor: each task a thread (L1008). Mobyle federates services across servers (L1009). Chipster: task
  parallelism on a server (L1010). Cloudgene and a Hadoop-streaming gateway run MapReduce pipelines (L1011-1014). CloVR:
  "four hard-coded workflows"; BLAST searches "are split and distributed among dynamically extendable cloud resources,
  according to a BLAST runtime estimation" (L1015).
- Law: none stated.
- Sizes: CloVR four workflows, BLAST in three of them (L1015).
- Conditions: none stated.
- Cannot do: CloudMan, split one workflow (L992); CloVR's pre-installed Hadoop "not utilized by any of the default
  workflows" (L1015).
- Depends on: P39-37.
- Place: section 3.3, L990-1015.

## P39-58. Overhead of many short tasks, and clustering them (X-250, A22)
- What it is: workflows like Montage have "a large number of shortrunning tasks"; in distributed infrastructures they
  "can introduce considerable runtime overhead as a result of latency due to network connectivity and workflow engine
  initialization times. Automatic clustering of short-running tasks into composite tasks ... has been shown to yield
  promising results" (L1025). Pegasus clusters short tasks into joint jobs (L898); Nephele lets users cluster them
  (L921).
- Law: none stated.
- Sizes: Montage tasks "on the order of a few seconds" (L627).
- Conditions: none stated.
- Cannot do: "support for structural workflow optimization in concrete SWfMS is very limited" (L1025).
- Depends on: P39-49.
- Place: L627, L898, L921, L1025.

## P39-59. The survey's classification and stated gaps (X-250, A22)
- What it is: Table 2 classifies six systems: Swift (task; multithreading, grid, cloud; adaptive), Condor DAGMan
  (task; grid; adaptive), Pegasus (task; grid, cloud; static), Taverna (task, data, pipeline; multithreading; job
  queue), KNIME (task, data; multithreading; job queue), Kepler (task, pipeline; multithreading; static, job queue)
  (L849-866). The conclusion: textual languages distribute but "often don't support data or pipeline parallelism";
  graphical systems pipeline but "can't schedule threads on external resources"; "most SWfMS rely on very basic
  scheduling techniques such as greedy job queues or static a priori assignments"; "none currently offer advanced
  features like autonomous (de)allocation of machines at runtime" (L1018-1023).
- Law: "Scheduling of scientific workflows is therefore best approached adaptively, by finding suitable matches between
  workflow tasks and compute nodes based on statistics obtained at runtime" (L1022).
- Sizes: none beyond the table.
- Conditions: the survey covers systems "actively maintained at the time of writing" with some parallel capability
  (L655); 2013.
- Cannot do: open topics listed: integration of local, grid and cloud; adaptive scheduling in changing environments;
  ease of use with inherent data parallelism; query-optimization-style structural optimization; storing and searching
  workflows with their execution traces "to reduce redundancy in design and execution" (L1027-1032).
- Depends on: P39-36 to P39-45.
- Place: Table 2 L849-866; section 4, L1016-1032.

## X-256. Crusoe et al., "Methods Included: Standardizing Computational Reuse and Portability with the Common Workflow Language", arXiv 2105.07028v2, 2021 (A25, CWL)

Plain copy: `research-runs\kit-redo-2026-12-07\kit\A-labsched\cwl\text.txt`, 743 lines, read whole (1-743; lines
574-743 are acknowledgements, funding and references). The copy is two-column text extracted side by side, so one
line often carries both columns; places are `L<lines>` of the copy and page numbers of the paper (p.).

## P39-60. Two standards: a tool description and a workflow description, kept apart from execution (X-256, A25 CWL)
- What it is: each release has "(1) a standard for describing command line tools; and (2) a standard for describing
  workflows that compose such tool descriptions" (L313-316; a third, Schema Salad, only defines CWL's own syntax,
  L327-328). The tool standard describes "what are the inputs and parameters and their types; how to add the correct
  flags and switches to the command line invocation; and where to find the output files" (L317-321). The aim is "a
  separation of concerns between the description and execution of tools and workflows, proposing a language that
  includes only operations commonly used across multiple communities of practice" (L95-98), and between "workflow
  authors and workflow platforms" (L189-191). The tool standard alone can describe how to run a tool in a container,
  what data it needs and where its results are (L166-171).
- Law: none stated.
- Sizes: first version ratified in 2016 (L109-110); "over 298 computational data analysis workflow systems are known"
  (L219-220).
- Conditions: CWL "is a set of standards, not a particular software product"; it must be implemented to be useful
  (L437-439).
- Cannot do: see P39-73.
- Depends on: none.
- Place: p.2-5, L92-110, L160-191, L304-329, L437-439.

## P39-61. What a workflow abstraction gives: abstraction, scaling, automation, provenance (X-256, A25 CWL)
- What it is: a process grown complex has undocumented dependencies; "What seemed once a reasonable manual step ... will,
  under the pressure of porting and reusing, become a bottleneck. Informal logs (if any) will quickly become unsuitable"
  (L222-237). Workflow constructs make components, their relations, inputs and outputs explicit, "turning them into
  well-labeled tools with documented expectations"; this enables scaling ("execution can be parallelized and
  distributed"), automation ("the abstraction can be used by a workflow engine to track, plan, and manage execution of
  tasks") and provenance ("descriptions of tasks, executors, inputs, outputs; with timestamps, identifiers (unique
  names), and other logs, can be stored in relation to each other to later answer structured queries") (L239-250).
  Incomplete method descriptions in reports hinder reproduction; a structured, standard, machine-readable description
  addresses it (L210-231).
- Law: none stated.
- Sizes: one system "recently celebrated its 10,000th citation" (L218-219).
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: none.
- Place: p.3-4, sections 2.1-2.2, L198-250.

## P39-62. The command line as the point of coordination between components (X-256, A25 CWL)
- What it is: polylingual workflows (components in several languages, or from third parties the user cannot modify)
  are served either by per-language add-in libraries, which require "mapping/restricting to a common cross-language data
  model", or by the POSIX command-line interface (L275-284). With the command line as the coordination point, "the
  connection between components is done by an array of string arguments representing program options (including paths
  to data files) along with a string-based environment variables (key-value pairs)" (L290-294). Informal techniques
  need all components in one language; formal ones allow several (Sidebar A, L238-273).
- Law: advantage "not needing additional implementation in every programming language"; "disadvantages of process
  start-up time and a very simple data model" (L294-297). "As a polylingual workflow standard, CWL uses the POSIX CLI
  data model" (L297-298).
- Sizes: none stated.
- Conditions: none stated.
- Cannot do: as in Law.
- Depends on: none.
- Place: p.4-5, Sidebar A and L275-298.

## P39-63. An explicit runtime: one working directory per invocation, requirements and hints (X-256, A25 CWL)
- What it is: "The CWL execution model is explicit: Each tool's runtime environment is explicit and any required
  elements must be specified by the CWL tool-description author (in contrast to hints, which are optional). Each tool
  invocation uses a separate working directory, populated according to the CWL tool description, e.g., with the input
  files explicitly specified by the workflow author" (L284-289). Extra constructs cover tools expecting particular file
  names, layouts and environment variables (L290-292). Each input has a name and a type (e.g. File) (L271-272).
  Descriptions may carry hints or mandatory requirements: which container, how much memory, CPU cores, disk, "and/or the
  maximum time or deadline to complete the step or entire workflow" (L279-282). Figure 2: file format identifiers "for
  better validation of workflow connections"; resource requirements "dynamically specified ... to optimize task
  scheduling and resource usage without manual intervention", expressed as hints (L344-349). Progressive enhancement:
  the same tool described sparsely or with more detail (L268-271).
- Law: required elements must be declared; hints are optional (L284-287).
- Sizes: none stated.
- Conditions: the standard also specifies "which directories tools are allowed to write to" (footnote 16, L326-329).
- Cannot do: none stated.
- Depends on: P39-60.
- Place: p.5, section 3, L268-292, L326-329; Figure 2 caption L344-349.

## P39-64. Explicit data locations and containers give execution without change (X-256, A25 CWL)
- What it is: "The explicit runtime model enables portability, by being explicit about data locations" (L294-295): the
  same description runs on a desktop, a batch production environment (cluster, datacenter, multi-datacenter) and a cloud
  (L295-301; Figure 3, L363-365). Containers (Docker, Singularity) are supported; the engine "automates the mounting of
  files and folders within the container" (L303-308). "when distributed execution is desired, no changes to the CWL
  tool-description are needed: because the file or directory inputs are already explicitly defined in the CWL
  description, the (distributed) workflow runner can handle (without additional configuration) both job placement and
  data routing between compute nodes" (L313-318).
- Law: the two features, "special handling of data paths; the optional but recommended use of software containers",
  enable portability ("execution 'without change'") (L320-322). "the use of containers can be seen as a confirmation that
  a tool's execution is reproducible, when using only its explicitly declared runtime-environment" (L311-313).
- Sizes: none stated.
- Conditions: "in practice the exact same software container and data inputs lead to portability without further
  adjustment from the user" (L371-375).
- Cannot do: "various factors not controllable by software container technology can affect portability (e.g., variation
  in the underlying operating system kernel; variation in processor results)" (L367-371).
- Depends on: P39-63.
- Place: p.5-6, L294-322, L363-375.

## P39-65. Extension points: a hint may be ignored, a requirement must be met or refused (X-256, A25 CWL)
- What it is: features outside the standards are "(namespaced) vendor-specific features in explicitly defined ways"
  (L376-379). "If these extensions do not fundamentally change how the tool should operate, then they are added to the
  hints list and other CWL compatible engines can ignore them. However, if the extension is required to properly run the
  tool being described, e.g., due to the need for some specialized hardware, then the extension is listed under
  requirements and CWL compatible engines can recognize and explicitly declare their inability to execute that CWL
  description" (L379-382, L367-371).
- Law: as quoted.
- Sizes: none stated.
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: P39-63.
- Place: p.6, L367-383.

## P39-66. Workflow description: steps wired by named references; selected outputs exposed (X-256, A25 CWL)
- What it is: the workflow standard builds on the tool standard, "with explicit workflow level inputs, outputs, and
  documentation"; a workflow "consists of a list of steps, comprised of CWL CommandLineTools or CWL sub-workflows, each
  re-exposing their tool's required inputs. Inputs for each step are connected by referencing the name of either the
  common workflow inputs or particular outputs of other steps. The workflow outputs expose selected outputs from workflow
  steps, making explicit which intermediate step outputs will be returned" (L373-394). "All connections include
  identifiers, which CWL document authors are encouraged to name meaningfully, e.g., reference_genome instead of input7"
  (L394-396). Tool descriptions may live in external files "for ease of reuse" (L348-349); individual tool definitions
  "can be reused in any new workflow" (L424-425). A sub-workflow is "interpretable/executable on its own" (L149-150).
- Law: none stated.
- Sizes: none stated.
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: P39-60.
- Place: p.6-7, L373-396, L417-425; Figure 1 caption L149-158.

## P39-67. Partial order from connections; parallel when all inputs are satisfied; timing left to the engine (X-256, A25 CWL)
- What it is: "CWL workflows form explicit data flows"; "The connectivity between steps defines the partial execution
  order. Parallel execution of steps is permitted and encouraged whenever multiple steps have all of their inputs
  satisfied"; steps at the same dependency level "can execute concurrently or sequentially in any order" (L398-404).
  Readiness is defined in section 4 of the workflow standard, "but once all the inputs are available the exact timing is
  up to the workflow engine itself" (L392-395). Compliant runners "are allowed significant flexibility in how and where
  they execute a user's CWL documents as long as they fulfill the requirements written in those documents", and are
  "allowed (and encouraged) to distribute execution of a workflow across all available computers that can fulfill the
  resource requirements specified by the user" (L440-444, L387-388). Figure 1 depicts "layers of tasks that may execute
  concurrently" (L153-154).
- Law: as quoted (L399-404).
- Sizes: none stated.
- Conditions: none stated.
- Cannot do: "Aspects of execution not defined by the CWL standards include (web) APIs for workflow execution and
  real-time monitoring" (L388-390).
- Depends on: P39-66.
- Place: p.7, section 3 and 3.1, L387-404, L440-444.

## P39-68. Scatter: one step repeated over varying inputs (X-256, A25 CWL)
- What it is: "a scatter construct allows the repeated execution of a CWL step (perhaps overlapping in time, depending
  on the resources available) where most of the inputs are the same except for one or more inputs that vary. This is
  done without requiring the modification of the underlying tool description" (L405-409).
- Law: as quoted.
- Sizes: one reported run had "an 8,000-wide step" (L424); see P39-72.
- Conditions: overlap in time depends on resources available (L406).
- Cannot do: none stated.
- Depends on: P39-67.
- Place: p.7, L404-409.

## P39-69. Conditional steps with dependencies still computable before the start (X-256, A25 CWL)
- What it is: "Starting with CWL version 1.2, workflows can also conditionally skip execution of a (tool or workflow)
  step, based upon a specified intermediate input or custom boolean evaluation. Combining these features allows for a
  flexible branch mechanism that allows workflow engines to calculate data dependencies before the workflow starts, and
  thus retains the predictability of the data flow paradigm" (L409-415). Explicit runtimes plus explicit inputs and
  outputs enable "step reordering and explicit handling of iterations" (L420-422).
- Law: as quoted.
- Sizes: version 1.2 (L409).
- Conditions: none stated.
- Cannot do: control flow beyond conditional steps, runtime graph changes and cycles are out of scope (P39-73).
- Depends on: P39-67.
- Place: p.7, L409-422.

## P39-70. Temporary and permanent failure; retries left to the engine (X-256, A25 CWL)
- What it is: "Step execution may result in a temporary or permanent failure, as defined in §4 of CWL Workflow
  Description standard. It is up to the workflow engine to control any automatic attempts to recover from failures,
  e.g., to re-execute a Workflow step. Most workflow engines that implement the CWL standards offer the feature of
  attempting a number of re-executions, as set by the user, before reporting permanent failure" (L397-403).
- Law: as quoted.
- Sizes: number of re-executions set by the user; none given (L402).
- Conditions: none stated.
- Cannot do: the standard itself does not fix the recovery policy (L399-400).
- Depends on: P39-67.
- Place: p.7, L397-403.

## P39-71. Optimisations made by engines without rewriting workflows (X-256, A25 CWL)
- What it is: the community developed, "without requiring that users re-write their workflows": "(1) Automatic
  streaming of data inputs and outputs instead of waiting for all the data to be downloaded or uploaded (where those
  data inputs or outputs are marked with 'streamable: true')"; "(2) Workflow step placement based upon data location,
  resource needs, and/or cost of data transfer"; "(3) The re-use of the results from previously computed steps, even
  from a different workflow, as long as the inputs are identical. This can be controlled by the user via the
  'WorkReuse' directive" (L405-419). The abstract: descriptions "contain enough information for advanced optimization
  without additional input from workflow authors" (L59-61).
- Law: reuse condition "as long as the inputs are identical" (L417-418).
- Sizes: none stated.
- Conditions: streaming only for inputs or outputs marked streamable (L410-411).
- Cannot do: none stated.
- Depends on: P39-63, P39-64.
- Place: p.7, L405-419; abstract L59-61.

## P39-72. Scale in use, and where the limits lie (X-256, A25 CWL)
- What it is: reported routine use and the statement that the standard imposes no size limit.
- Law: "By design, the CWL standards do not impose any technical limitations to the size of files processed or to the
  number of tasks run in parallel. The major scalability bottlenecks are hardware-related -- not having enough machines
  with enough memory, compute or disk space" (L425-430).
- Sizes: "5000 whole genome sequences in a single workflow execution" (routine, users and vendors report); one
  customer's workflow with "an 8,000-wide step"; "the entire workflow had 25,000 container executions" (L421-425). These
  are reports, not measurements made in the paper.
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: P39-68.
- Place: p.7, L421-432.

## P39-73. What the standard does not describe (X-256, A25 CWL)
- What it is: designed "for a particular style of command-line tool based data analysis"; out of scope: "(1) Safe
  interaction with stateful (web) services (2) Real-time communication between workflow steps (3) Interactions with
  command line tools beside 1) constructing the command line and making available file inputs ... and 2) consuming the
  output of the tool once its execution is finished, in the form of files created/changed, the POSIX standard output
  and error streams, and the POSIX exit code of the tool (4) Advanced control-flow techniques beyond conditional steps
  (5) Runtime workflow graph manipulations: dynamically adding or removing new steps during workflow execution, beyond
  any predefined conditional step execution tests ... (6) Workflows that contain cycles ... (7) Workflows that need
  particular steps run at or during a specific day/time-frame" (L434-466).
- Law: none stated.
- Sizes: none stated.
- Conditions: cycles were suggested as an optional future feature without a formal proposal; work-around: launch a CWL
  workflow from a system that supports cycles (Cylc, eWaterCycle) (footnote 22, L517-521).
- Cannot do: as listed.
- Depends on: P39-62, P39-69.
- Place: p.7-8, section 3.2, L434-466, L517-521.

## P39-74. Version declared in each document; forward compatibility; automatic upgrade (X-256, A25 CWL)
- What it is: "Forward compatibility of CWL documents is guaranteed, as each CWL document declares which version of the
  standards it was written for and minor versions do not alter the required features of the major version. A
  stand-alone upgrader can automatically upgrade CWL documents from one version to the next, and many CWL-aware
  platforms will internally update user-submitted documents at runtime" (L427-433).
- Law: as quoted.
- Sizes: none stated.
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: P39-60.
- Place: p.7, L427-433.

## P39-75. Conformance tests and self-certification (X-256, A25 CWL)
- What it is: under Principle 5 ("The concepts and ideas must be tested frequently: tested and functional code is the
  beginning of evaluating a proposal, not the end", L500-502) contributors built "a suite of conformance tests for each
  version"; they "helped assess the reference implementation ... provided concrete examples to early adopters; and ...
  enabled the developers and users of production implementations ... to confirm their correctness" (L479-486). "the CWL
  community does not yet test or certify implementations"; providers "self-certify support for the CWL standards, based
  on a particular technology configuration they deploy and maintain" (L500-506).
- Law: none stated.
- Sizes: none stated.
- Conditions: none stated.
- Cannot do: no central testing or certification of implementations (L501-502).
- Depends on: none.
- Place: p.8, sections 4.1-4.2, L479-506.

## P39-76. Provenance of one execution (CWLProv) (X-256, A25 CWL)
- What it is: "The CWLProv prototype was created to show how existing standards can be combined to represent the
  provenance of a specific execution of a CWL workflow" (L551-554; references to research objects, BagIt and W3C PROV,
  L642-646, L702-706, L730-732).
- Law: none stated.
- Sizes: none stated.
- Conditions: "to-date, CWLProv has only been implemented in the CWL reference runner" (L554-555).
- Cannot do: as in Conditions.
- Depends on: P39-61.
- Place: p.9, section 4.3, L549-556.

## P39-77. A reduced common set of capabilities, and the project's governing principles (X-256, A25 CWL)
- What it is: the standards "offer a common yet reduced set of capabilities that are both used in practice and
  implemented in many popular workflow systems" (L525-527); "By using a reduced set of capabilities, the CWL standards
  limit the complexity encountered by users when they start to use it, and by operators when they have to implement it"
  (L532-536); "By using declarative syntax, CWL allows users to specify workflows even if they do not know exactly where
  the workflows would (later) run" (L538-540). Five principles: community at the core; no barriers, no cost to
  participate; outputs licensed for reuse; no company favoured, "The community decides"; ideas tested frequently
  (L482-502); additions to OpenStand: free participation and Apache 2.0 for text, tests and reference implementations
  (L504-510). SDKs for Python and Java are "generated automatically from the CWL schema" (L540-546).
- Law: none stated.
- Sizes: Table 1 implementations: cwltool, Arvados, Toil, CWL-Airflow, REANA (L455-471); Galaxy and Pegasus in
  development (L496-498); six years of community development (L537, L576).
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: P39-60.
- Place: p.8-9, sections 4.1-5, L472-572.

## X-259. Afgan et al., "The Galaxy platform for accessible, reproducible and collaborative biomedical analyses: 2018 update", Nucleic Acids Res. 46:W537-W544 (A25, Galaxy 2018)

Plain copy: `research-runs\kit-redo-2026-12-07\kit\A-labsched\galaxy-2018\index.txt`, 647 lines, read whole (1-647).
Lines 1-254 are page frame, authors and licence; 361-538 acknowledgements, funding, references; 539-647 page frame.
The article body is L255-360, one paragraph per line. Figures are captions only. The manifest's note stands: this is a
platform update, not an architecture paper.

## P39-78. Job destinations: many workload managers, assignment by job parameters, delayed queuing, resubmission, fair share (X-259, A25 Galaxy 2018)
- What it is: Galaxy deploys "jobs (atomic units of work)" to Slurm, HTCondor, Apache Mesos, Kubernetes and others, or a
  built-in lightweight runner (L285). Recent job management features: "dynamic job destination assignment (which
  facilitate automatic job parameter-specific resource selection), delay in job queuing (e.g. for workflows), automatic
  job re-submission (e.g., on job failure due to a temporary cluster error), and means of implementing fair-share
  prioritization schemes" (L285). On Galaxy Main "These various compute resources are chosen based upon tool and job
  characteristics" (L291). Containers give "sufficient isolation of individual jobs from other processes running on the
  same underlying compute infrastructure" (L285).
- Law: none stated (rules of assignment not given).
- Sizes: jobs "up to an order of magnitude larger than before" on Bridges and Stampede (L296).
- Conditions: resubmission named for temporary cluster errors (L285).
- Cannot do: none stated.
- Depends on: P39-79.
- Place: "New features: Scalability", L279-296.

## P39-79. Galaxy Main's layout: frontends, a job-preparing tier, local cluster and remote sites with staged data (X-259, A25 Galaxy 2018)
- What it is: browsers reach one of two frontends (web-01/02); uploads go to web-03/04, which also "prepares and
  schedules jobs using Slurm directly" on dedicated nodes; all mount shared distributed file systems and use one
  database server (L291 A). On remote clouds and supercomputers, Slurm manages tasks and Pulsar does "dataset file
  staging"; "Communication between Galaxy and Pulsar is handled using the RabbitMQ message broker" (L291 A). Frontends
  are load-balanced "round-robin"; processes monitored by Supervisor (L291 B). Storage: CVMFS "for versioned semi-static
  content", NFS "for mutable content", plus local file systems, "optimized for application speed, concurrent access, and
  versioned content" (L291 C). The web server uWSGI gives load balancing, fault tolerance and restart "uninterruptedly"
  (L339).
- Law: none stated.
- Sizes: "fifteen dedicated compute nodes"; two frontends, two upload/job servers (L291).
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: P39-78, P39-83.
- Place: Figure 2 caption L287-291; L339.

## P39-80. Workflows scheduled in the background; embedded workflows; tool-version upgrades (X-259, A25 Galaxy 2018)
- What it is: "Workflows are now scheduled by a Galaxy server more efficiently and in the background, making it
  possible to execute larger workflows, generating tens of thousands of jobs, while providing instant feedback" (L333).
  "A workflow can now be embedded in another, making it easier to create and edit workflows that have many common steps
  repeated"; switching tool versions and upgrading workflows to new tool versions is supported; initial support for CWL
  workflows (L333). Missing tools of an imported workflow can be installed through the ToolShed API (L307).
- Law: none stated.
- Sizes: "tens of thousands of jobs" per workflow (L333).
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: P39-78.
- Place: "Improved workflows", L331-333; L307.

## P39-81. Dataset collections: nested lists run as a batch (X-259, A25 Galaxy 2018)
- What it is: collections "organize sets of datasets as potentially nested lists of objects allowing easier data
  handling and batch execution of tools"; tools on collections: "Collapse, which combines a list of datasets into a
  single dataset, Flatten which takes nested collections and produces a flat list of datasets, and Merge which takes two
  lists and creates a single unified list" (L336). Workflows and collections are the means of "analyzing large numbers
  of datasets" (L283).
- Law: none stated.
- Sizes: a test with 64,000 transcripts generating "11 872 history items" ran on standard tools where "earlier versions
  of Galaxy would not have been able to support this analysis" (L283); single-cell experiments "routinely generate
  hundreds or thousands of primary datasets" (L281).
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: none.
- Place: "Dataset collections", L334-336; L281-283.

## P39-82. Named tags carried through an analysis (X-259, A25 Galaxy 2018)
- What it is: tags were enhanced "to allow propagation through dataset analysis steps", which "facilitates tracking
  individual datasets through the entire analysis life-cycle and becomes part of the provenance system"; a tag starting
  with `#` (a named-tag) propagates automatically (L324). Reason: in large workflows "the connection between inputs and
  outputs ... becomes increasingly less obvious"; a named-tag is "an identifier that is maintained throughout the
  analysis" (L324).
- Law: a `#` prefix marks a tag for propagation (L324).
- Sizes: none stated.
- Conditions: useful "for large many-sample analyses" (L324).
- Cannot do: none stated.
- Depends on: none.
- Place: "Tags", L322-324.

## P39-83. Shared reference data on a content-addressable, versioned, replicated file system (X-259, A25 Galaxy 2018)
- What it is: reference and index data were installed per server by administrators, "much redundant effort"; all
  reference data of Galaxy Main is now served via CVMFS, "a scalable and content-addressable file system", "versioned
  and shared publicly with read-only access"; any instance "can attach to this file system and gain access to the same
  reference data" with minimal configuration (L341). One Stratum 0 holds "the single-source modifiable data
  repositories"; Stratum 1 replicas at several locations with Squid caching serve clients through a FUSE mount (L291 D).
- Law: single modifiable source, read-only replicas (L291 D, L341).
- Sizes: "5TB of pre-build reference data"; replicas in Europe and Australia (L341).
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: none.
- Place: "Infrastructure enhancements", L341; Figure 2 caption (D) L291.

## P39-84. Versioned tool profiles and resolved tool environments (X-259, A25 Galaxy 2018)
- What it is: a tool configuration "now includes a tool profile version, which is used to ensure compatibility between
  a version of a tool and its targeted Galaxy version" and lets defaults evolve "while maintaining backwards
  compatibility" (L307). Conda is the default dependency resolver; Docker and Singularity are supported; with Bioconda
  and BioContainers Galaxy "is able to provision and use reproducible tool execution environments" (L343). A newly
  installed tool needs no restart (L307). Ansible playbooks hold the configuration of Main and a generic production
  set-up (L345); Galaxy-Docker "flavors" give self-contained instances "in minutes" (L347).
- Law: none stated.
- Sizes: ToolShed 5,628 tools in April 2018, "53% growth since 2016", ~2,000 repositories updated (L304); "10 different
  flavors" for clouds (L297).
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: none.
- Place: "Tool environment and interface" L305-307; "Infrastructure enhancements" L343-347; L297, L304.

## P39-85. Exploratory work turned into a reusable workflow (X-259, A25 Galaxy 2018)
- What it is: "two common modes of data analysis: exploratory and pipeline execution"; users try tools "in a
  trial-and-error manner" and "are then able to automatically generate reusable and generalizable workflows from an ad
  hoc analysis"; "At any point in time, a user can seamlessly switch modes"; datasets, histories, workflows and
  visualizations can be shared and copied (L315).
- Law: none stated.
- Sizes: none stated.
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: P39-80.
- Place: "User interface and experience enhancements", L313-315.

## P39-86. Checks on contributed code and tools; error reports routed automatically (X-259, A25 Galaxy 2018)
- What it is: CI services "automatically execute comprehensive test suites on each set of proposed code changes",
  which "helps prevent the introduction of bugs to the codebase and improves review time" (L360). A community group
  (IUC) "defines best-practices for tool development"; Planemo verifies "best-practice adherence, testing, installation
  and uploading of tools" (L358). Bug reports go to configurable endpoints; Sentry tracks client- and server-side errors
  "without requiring manual user bug reports" (L349). Community documentation changes go through reviewed pull requests
  and an automatically rebuilt site (L352).
- Law: none stated.
- Sizes: 174 developers, 13,135 commits in two years (63% increase since January 2016); a stable release "every four
  months" (L360); IUC grew by six members in two years (L358).
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: none.
- Place: L349, L352, L358-360.

## P39-87. Scale of use of the main server (X-259, A25 Galaxy 2018)
- What it is: usage figures of the platform, given as the background to its scalability work.
- Law: none stated.
- Sizes: >124,000 registered users, ~2,000 new per month; "20 000 unique users execute over 245 000 analysis jobs by
  accessing 750 different tools every month" (L354, also L262); >5,500 tools in the ToolShed (L257); >5,700
  publications, 500+ developers, >99 public servers (L270); over two years: main-server use +60%, tools +53%, data
  analysed +72%, public instances +18%, cloud instances +38%, developers +45%, commits +63% (Figure 1, L276).
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: none.
- Place: abstract L257; introduction L260-270; Figure 1 L272-276; "Community" L354.
