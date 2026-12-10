# Account P37: the job-running software of laboratories, with scheduling (kit final, step 2)

Reader P37, 10 December 2026. Brief: `research-tree/build/briefs/KIT-FINAL-STEP2-READ.md`. Field account read first:
`research-tree/build/units/kit-redo/FIELD-KIT-labsched.md` (head, lines 1 to 60, and searched for Pegasus, WDL,
scatter, A17, A23, A25: no entry for any of the three texts; the word "scatter" appears only in other texts' entries,
lines 546 and 850 to 855). Everything below is therefore new to the field account. In the field's own terms only.

| id | key | plain copy | lines | lines read | entries |
|---|---|---|---|---|---|
| X-244 | A17 Pegasus reliability page | `research-runs\kit-arch-2026-12-01\A\pegasus-reliability\text.txt` (and `src.html`) | 12 | 1-12 (whole) | 0 |
| X-254 | A23 "The Evolution of the Pegasus Workflow Management Software" (Deelman et al., 2019) | `research-runs\kit-redo-2026-12-07\kit\A-labsched\pegasus-evolution-2019\text.txt` | 665 | 1-665 (whole) | 15 |
| X-257 | A25 WDL specification (scatter section; the file holds the whole development spec) | `research-runs\kit-redo-2026-12-07\kit\A-labsched\wdl-spec\SPEC.master.md` (and `SPEC.main.md`, 17 lines) | see below | see below | see below |

**X-244** holds no mechanism: the saved page is the site's "Page not found" (Error 404) page, both `text.txt` (lines
2-6: "Page not found – Pegasus WMS ... Error 404 ... Sorry, but the page you were trying to view does not exist") and
`src.html` (its `<title>` is "Page not found – Pegasus WMS"; the word "reliab" occurs 0 times in it). Nothing of
Pegasus reliability was fetched.

**X-254, a gap in the text itself:** the plain copy jumps from the page header "4" (line 175) to the page header "6"
(line 206). Printed page 5 is absent: the end of section 4's introduction, sections 4.1 and 4.2, and the start of 4.3
(task clustering; the text resumes mid-sentence "remote site. When workflows have thousands of tasks", line 208). A
fresh `pdftotext` of `paper.pdf` gives a byte-identical file (`cmp`: same); pdftotext reports "Page tree object is wrong
type" and "Invalid page count in page tree". Page 5 could not be read. Section titles 4.1 and 4.2 are not known.

---

## X-254. The Evolution of the Pegasus Workflow Management Software (Deelman, Vahi, Rynge, Mayani, Ferreira da Silva, Papadimitriou, Livny; 2019)

## P37-1. Separation of the abstract workflow from the executable workflow, joined by mapping (X-254, A23)
- What it is: the workflow is described "abstract in that it uses logical names for transformations (tasks) and for
  files (task input and output data)"; the system "then maps the abstract workflow to the resources based on their
  availability, performance, and the availability of input data at the resource, among others" (lines 83-88). The
  description is "devoid of resources information" (line 307), so the same workflow can be mapped onto other
  platforms "as the platform hardware and software change over time" "without many changes to their workflow
  description" (lines 109-116). The mapping needs three catalogs: a site catalog (resources and their properties), a
  transformation catalog ("location and resource needs of codes") and a replica catalog ("data location"), "provided
  by the user or the cyberinfrastructure" (lines 172-137 across the column break: 172-175, 134-137). Components are
  treated "as black boxes with specific inputs, parameters, and outputs"; "additional components (called shims [5],
  [6]) need to be added to execute the workflows correctly" (lines 22-30). The abstract format is the DAX, "Directed
  Acyclic Graph in XML" (lines 89-91). Pegasus builds on "directed acyclic graphs (DAGs), fundamental constructs
  (recursion), and scalable algorithms (graph traversals, graph node clustering)" (lines 135-137).
- Law: none stated as a formula. Rule as stated: "the separation between workflow description and workflow execution
  and the resulting mapping of the workflow description onto the available distributed resources as a key aspect"
  (lines 79-82).
- Sizes: workflow creation "can be done in less than one day" (line 98); users migrated "over the past 20 years"
  (line 115-116). LIGO gravitational-wave detection: "23,405 workflows. Each of these workflows contained 60,000
  computational tasks accessing 5,000 files (10GB total) and generating 60,000 output files (60GB total)" (lines
  317-320); for that run only the OSG and XSEDE resource information had to be supplied (lines 305-310). Usage
  recorded since January 2013: "approximately 1.5 million workflows with 1.2 billion jobs", "770 unique submit host
  domains", "89 countries" (lines 348-353).
- Conditions: holds when components are portable: "the workflow components cannot contain hard-coded paths" (lines
  101-103); remote resources "need to be able to accept incoming jobs, which may require interactions with the
  resource providers" (lines 103-106). The text says the hard part is not writing: "the challenge of the workflow
  creation lies in the conceptual workflow design" (lines 98-100). Mapping must "truthfully translate the abstract
  workflow to an executable workflow" because validated workflows cannot be changed: "workflows developed by
  scientists are carefully validated, sometimes over a period of months ... Modifications would result in the need to
  re-validate the analysis" (lines 321-329).
- Cannot do: none stated beyond the conditions.
- Depends on: P37-2 (the mapper), P37-3 (reduction during mapping).
- Place: sections 1, 2, 3, 6; lines 21-30, 79-120, 134-137, 166-175, 297-329, 348-353.

## P37-2. Five components in a chain: mapper, local workflow engine, job scheduler, remote engine, monitor (X-254, A23)
- What it is: (1) Mapper "Generates an executable workflow based on an abstract workflow"; it "may restructure the
  workflow to improve performance and adds data management and provenance capture jobs" (lines 166-172). (2) Local
  Workflow Execution Engine (DAGMan) "Submits and tracks the execution of the jobs defined in the executable workflow
  according to their dependencies and constraints on number of queued jobs" (lines 138-142). (3) Job Scheduler
  (HTCondor schedd) "Manages individual jobs, supervises their execution on local and remote resources, and provides
  task-level reliability" (lines 143-146). (4) Remote Workflow Execution Engine "Manages the execution of tasks, which
  can be structured as a sub-workflow, on remote resources" and "is scheduled with the sub-workflow to the remote
  resource" (lines 147-151). (5) Monitoring Component (P37-10). Pegasus "built on top of the HTCondor task management
  system [34] and its DAGMan workflow engine" for "separation of concerns and the benefits of re-use of robust
  software solutions" (lines 139-143); the two projects address "common challenges from different points of view
  (planning and scheduling)" (lines 144-148).
- Law: none stated.
- Sizes: "Initially, Pegasus had 3 main components: the mapper, the workflow engine, and the job scheduler"; first
  remote engine begun 2005 "to support task clustering"; web monitoring begun 2009; "This brought our main system
  components to five" (lines 150-162).
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: P37-1, P37-4.
- Place: section 3; lines 138-162 (right column), 134-151.

## P37-3. Data reuse: the workflow is reduced (pruned) to the results not yet present, bottom-up, like make (X-254, A23)
- What it is: the Mapper couples the files each task uses and produces with "location information of existing
  datasets discovered in data catalogs" (lines 168-171); "Based on the existence of the files named in the workflow,
  the Mapper reuses the existing data and reduces (prunes) the workflow to compute only the necessary results" (lines
  183-185). The same mechanism gives workflow-level checkpointing: "When intermediate results are saved and a fatal
  failure occurs during execution, the user can re-submit the abstract workflow and the system will reduce the
  workflow to include only the remaining tasks and map only those" (lines 200-204). Origin: GriPhyN's idea "to extend
  the database concept of view materialization to distributed environments": a requested data product "could already
  exist somewhere in the distributed environment, or it would have to be derived" (lines 77-83).
- Law: "The underlying algorithm [8] is similar to "make" functionality while building software. It works bottom up
  for each task whose output locations exist in the data catalog. If the outputs exist, the task is removed and the
  operation gets applied to task's immediate parents, marking them for deletion (unless they are required to derive
  some other data product in that workflow)" (lines 185-192). Degenerate case: "where the final outputs of a workflow
  already exist, all the compute jobs in the workflow will be deleted"; the Mapper then adds only "the data movement
  nodes that copy the final outputs from their existing locations recorded in the data catalog to the location the user
  requested" (lines 192-197).
- Sizes: none stated.
- Conditions: needs the outputs registered in the data (replica) catalog; reuse is decided by existence of the named
  files ("Based on the existence of the files named in the workflow", line 183); needs "a single logical file name
  space for a set of related workflows (also an assumption needed for the Virtual Data paradigm)" (lines 279-281).
  Stated use: "useful for collaborating groups and for workflow-level checkpointing" (lines 199-201).
- Cannot do: none stated (the text does not say whether contents or provenance of an existing file are checked; it
  names existence only).
- Depends on: P37-1 (catalogs), P37-11 (replica catalog).
- Place: section 3.1 "Mapper and Data Reuse"; lines 163-205.

## P37-4. Recovery at three levels: mapper, executable workflow, scheduler (X-254, A23)
- What it is: "In addition to abstract workflow-level checkpointing, which provides fault tolerance at the mapper
  level, building on top of HTCondor allowed us to leverage its resilience capabilities such as checkpointing at the
  level of the executable workflow and job retries at the scheduler level" (lines 205, 183-186). Pegasus MPI Cluster
  adds a rescue log (P37-9). Both LIGO and SCEC needed "reliability (the need to automatically recover from failures)"
  (lines 331-332).
- Law: none stated.
- Sizes: none stated (no retry counts given).
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: P37-3 (mapper-level), P37-2 (DAGMan, HTCondor schedd).
- Place: end of section 3.1; lines 183-186, 205; line 331-332.

## P37-5. Task clustering: small tasks merged into larger jobs to cut per-job overhead; cluster size against recovery cost (X-254, A23)
- What it is: (the start of this section is on the missing page 5) "When workflows have thousands of tasks, these
  overheads can overwhelm the computations. Clustering "small" tasks into "larger", more compute-intensive jobs can
  reduce the overhead incurred by the overall workflow" (lines 208-211). Clustering algorithms "can take into account
  the availability of resources, the potential parallelism in the workflow, and the overheads incurred when
  scheduling tasks onto distributed resources" (lines 212-215). Fault-tolerant clustering "explored the tradeoff
  between the size of the clusters and the need of task cluster rescheduling in case of failures"; algorithms
  "dynamically adjusted cluster size based on the observed failures in the environment [39]" (lines 220-226).
  Clustering also "could help reduce the size of the workflow that was mapped onto the resources" (lines 234-235).
  Remote engine work began in 2005 "to support task clustering" (lines 156-158). Montage "greatly benefitted from our
  task clustering algorithms ... eventually supplanting the in-house MPI-based code" (lines 362-365).
- Law: "As the size of the task cluster grew, so did the cost of fault recovery" (lines 223-224). No formula.
- Sizes: astronomy application: "performance of the workflow was improved by over 90% compared to the default
  configuration when appropriate task clustering was used [38]" (lines 215-219).
- Conditions: stated for workflows of "thousands of tasks" where per-job overheads at the "remote site" dominate
  (lines 208-210); "appropriate" clustering only (line 218). Failures: larger clusters raise recovery cost.
- Cannot do: none stated.
- Depends on: P37-2 (remote engine runs the cluster), P37-9.
- Place: section 4.3 (title on the missing page), lines 208-226; also 156-158, 234-235, 362-365.

## P37-6. Workflow partitioning and just-in-time planning (X-254, A23)
- What it is: "As the users started to push the scale of the workflows ... we started exploring the benefits of
  scheduling portions of a workflow at a time. Additionally, resource availability in a distributed environment could
  change while the workflow was executing" (lines 230-234); "to address the dynamic nature of the resources, it was
  best to do the mapping of the abstract workflow to the resources "just-in-time"" (lines 236-238). Three approaches:
  "1) workflow partitioning, 2) hierarchical workflow description, and 3) the specialized PegasusLite engine" (lines
  239-241). "Workflow partitioning algorithms divide the workflow graph into smaller portions so that Pegasus can
  operate on the workflow a partition at a time [8], [40]" (lines 241-244).
- Law: "Dependencies between the partitions reflect the dependencies in the original workflow. This allows Pegasus to
  map and execute the partitions in order of their dependencies" (lines 244-247).
- Sizes: none stated.
- Conditions: motivated by scale and by resources changing during execution (lines 230-238). SCEC's simulation needs
  "drove ... algorithms for task clustering and workflow partitioning" (lines 289-293). Reference [40] is titled
  "Partitioning and scheduling workflows across multiple sites with storage constraints" (lines 575-578).
- Cannot do: none stated.
- Depends on: P37-7, P37-8.
- Place: section 4.4 "Workflow Partitioning, Just-in-time Planning"; lines 228-247.

## P37-7. Hierarchical workflows: a workflow within a workflow, planned one sub-workflow at a time (X-254, A23)
- What it is: "Hierarchical workflows allow for a definition of a workflow within a workflow. As a result, they can
  help with scalability and just-in-time planning by having the workflow management system work on one subworkflow at
  a time. However, hierarchical workflows also support dynamic execution since they can be used to represent loops and
  conditional execution" (lines 247-253). Workflows in general "can be cyclic or acyclic, hierarchical (a workflow
  within a workflow), and form workflow ensembles (sets of interrelated workflows)" (lines 34-36).
- Law: none stated.
- Sizes: Galactic Plane atlas: "hierarchical workflows to create 900 image tiles, with each tile being a resultant
  output of the execution of a 5 degree Montage workflow. Overall, 18 million input files were processed", on Amazon
  cloud resources (lines 369-375); 16 wavelengths at "a common spatial sampling of 1 arcsec" (lines 367-368).
  CyberShake: "A run of Cybershake can be composed of 336 workflows that can run for 38 days and generate 0.5 PB of
  data" (lines 324-327).
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: P37-2 (remote engine "can be structured as a sub-workflow", lines 148-151).
- Place: section 4.4; lines 247-253, 34-36, 324-327, 369-375.

## P37-8. PegasusLite: an engine staged with each job that finds its place, stages data in and out, and cleans up (X-254, A23)
- What it is: "Because LIGO was executing on HTCondor pools, the WMS did not know exactly which resource the jobs would
  be scheduled to. As a result, Pegasus could not stage data ahead of the job execution. Thus, we developed the
  PegasusLite remote workflow engine, which is staged with the job and has the functionality to discover the
  appropriate directory to run the job in, locate the input data, and to stage the input data dynamically to the
  computing resource. Then, PegasusLite remote workflow engine runs the job, stages the data out to a repository, and
  cleans up the directory on the remote node" (lines 253-264). Later used on clouds (2008) and "to setup the
  application container if required for a user's task", Docker and Singularity (lines 264-268).
- Law: none stated; the step order is as quoted.
- Sizes: none stated.
- Conditions: holds where the target node is not known at planning time (lines 253-257).
- Cannot do: before it, "Pegasus could not stage data ahead of the job execution" (lines 255-257).
- Depends on: P37-6.
- Place: section 4.4; lines 253-268.

## P37-9. Pegasus MPI Cluster: a master-worker engine inside one HPC allocation, with a rescue log (X-254, A23)
- What it is: workflows such as SCEC "have large numbers of data-intensive single core tasks that should be co-located
  with large-scale parallel computations"; "It is impossible to schedule hundreds of thousands of single core tasks to
  an HPC scheduler. Thus, we developed the Pegasus MPI Cluster (PMC) [43] workflow engine. The PMC uses MPI [44] ...
  and the master-worker paradigm to execute large, fine-grained workflows. In case of failure, PMC generates a rescue
  log which can be used to recover the state of a failed workflow when it is resumed" (right column, lines 208-222).
  Co-location reason: "Because the data that needs to flow between MPI and single core tasks is large (on the order of
  hundreds of TBs), it is often beneficial to co-locate the MPI and single core computation within the HPC system"
  (lines 327-330). The same engine let LIGO run on XSEDE without changing its workflows (lines 305-316).
- Law: none stated.
- Sizes: "hundreds of thousands of single core tasks" (line 215); inter-task data "on the order of hundreds of TBs"
  (line 328).
- Conditions: for "large, fine-grained workflows" on HPC systems (lines 219-220).
- Cannot do: the HPC scheduler cannot take "hundreds of thousands of single core tasks" (line 215).
- Depends on: P37-4 (rescue log as recovery), P37-5.
- Place: section 4.5 "Pegasus MPI Cluster: A Remote Workflow Execution Engine"; lines 208-222 (right column), 289-295,
  327-330.

## P37-10. Online monitoring: logs parsed into a relational store that feeds a dashboard, statistics and notifications (X-254, A23)
- What it is: the Monitoring Component "Monitors the progress of the workflow, parses jobs and task logs, and populates
  the jobs and task logs into a database. The database stores both performance and provenance information. It also
  sends notifications back to the user about events such as failure, success, and completion of tasks, jobs, and
  workflows, as well as user-defined events. The database provides information to the dashboard, which displays
  real-time monitoring information and helps with debugging" (lines 152-161). "Because the workflows can be large and
  contain millions of tasks, scalability and reliability are critical, implying the need for multi-level monitoring,
  fault detection, and debugging tools"; the infrastructure "takes logs of a running workflow and populates them into a
  relational datastore [45]"; "debugging and performance statistics tools ... pull information from this datastore"
  (right column, lines 226-240).
- Law: none stated.
- Sizes: "millions of tasks" (line 229); web monitoring begun 2009 (lines 158-160).
- Conditions: none stated.
- Cannot do: none stated. The text calls monitoring "an important but often overlooked aspect of workflow execution"
  (lines 226-228).
- Depends on: P37-2.
- Place: section 3 item 5 and section 4.6 "Online Monitoring"; lines 152-161, 224-240.

## P37-11. Data management under storage limits: replica catalog, cleanup of intermediate data, multi-protocol transfer (X-254, A23)
- What it is: for LIGO (distributed data, large inputs, "potentially storage-constrained systems that supported
  different data transfer protocols") Pegasus "assumed a single logical file name space for a set of related
  workflows", "included data file discovery through the use of replica catalogs (which maps logical files to
  potentially multiple physical file locations), developed algorithms for efficient "data cleanup", and developed a data
  transfer tool (pegasus-transfer)" (lines 275-287). The Mapper "adds data management and provenance capture jobs to the
  workflow" (lines 171-172). Cleanup "minimize[s] the workflow data footprint on the scratch filesystems" (lines
  348-351).
- Law: none stated.
- Sizes: SoyKB on Wrangler: cleanup "reduces the peak workflow footprint from 3TB to 1.8TB" (lines 350-352, Fig. 5
  caption lines 341-344). Transfer protocols named: GridFTP, iRods, S3, GS, SCP, HTTP (line 287).
- Conditions: storage-constrained targets (lines 277-279).
- Cannot do: none stated.
- Depends on: P37-1 (catalogs), P37-3.
- Place: section 6 and section 7; lines 275-287, 341-352.

## P37-12. Goal-driven AI planning of workflows, tried and dropped (X-254, A23)
- What it is: "Initially, we pursued the use of artificial intelligence (AI) planning technologies to create a plan
  based on the user's request (goal)." The system "would determine whether the data was already instantiated and if
  not, ... how to compute the data. Next, the system would plan the data movements and computations required to obtain
  the results and would then execute that plan" (lines 107-120), with the Prodigy AI planner (line 65). Two failures:
  "the LIGO scientists did not like our approach. The request representation (metadata entered via a web interface) was
  too abstract and the users preferred to manipulate the science workflows ... directly"; and scalability (lines
  122-128, 65-71). Result: "we focused on facilitating explicit workflow design and efficient and scalable workflow
  management" (lines 69-71).
- Law: none stated.
- Sizes: "The LIGO workflows were expected to have at least tens of thousands of tasks with hundreds of thousands of
  files. AI planning techniques could not effectively reason about and arrive at a viable plan at that scale" (lines
  65-69).
- Conditions: fails at the stated scale and with a request representation users found "too abstract".
- Cannot do: "could not effectively reason about and arrive at a viable plan at that scale" (lines 68-69).
- Depends on: none.
- Place: section 2; lines 65-71, 107-128.

## P37-13. Split into many independent pieces, then merge: the shapes of the applications served (X-254, A23)
- What it is: OSG-GEM: "Due to storage and memory constraints on available compute nodes, the workflow splits raw input
  files into small pieces to process in parallel and merges intermediate output files" (lines 382-386). Population
  genomics: "a large set of independent simulations (100,000s to millions of tasks), followed by a set of merge and
  data summarization tasks" (lines 356-359). CyberShake: "a mix of highly parallel workflow tasks (simulations) ...
  followed by a large number of single core post-processing tasks" (lines 317-321). NIMH repository: "Upon submission
  of new datasets, automated quality control workflows are launched by Pegasus that ensure data submitted is in
  accordance with study-specific requirements" (lines 381-385).
- Law: none stated.
- Sizes: OSG-GEM "tens to thousands of samples" (line 382); population genomics "approximately 3 million tasks, using
  more than 7 million CPU hours on the OSG" (lines 359-360); PAGE "imputation of 50,000 subjects genotyped in 20
  different genome-wide association studies" (lines 362-364); NIMH "over 150,000 well characterized ... samples" (lines
  377-379); SNS workflow "almost 400,000 CPU hours of time on DOE leadership class systems" (lines 402-404).
- Conditions: splitting is driven by "storage and memory constraints on available compute nodes" (lines 382-384).
- Cannot do: none stated.
- Depends on: P37-5, P37-11.
- Place: section 7 "Examples of Pegasus Applications"; lines 341-404.

## P37-14. Submit locally, run globally (X-254, A23)
- What it is: "Scientists can deploy Pegasus in their local environment, requiring no support from a site
  administrator and eliminating any impact on the remote cyberinfrastructure. A collaboration can deploy Pegasus on a
  shared submit host to send jobs to [a] remote site" (lines 199-208). In the 2015-2016 LIGO case Pegasus "automatically
  generated the job submit files for the given infrastructures. It discovered the data locations, moved data to the
  computational resources, and moved the results back to LIGO archives, all without LIGO having to change its
  workflows" (lines 312-317).
- Law: none stated.
- Sizes: the LIGO sizes in P37-1 (lines 317-320); "770 unique submit host domains, where each host supports a
  collaboration" (lines 351-352).
- Conditions: needs P37-1's abstract description; "Time was of the essence" (line 302) and resources were added (OSG,
  XSEDE) without changes to workflows (lines 303-310).
- Cannot do: none stated.
- Depends on: P37-1, P37-9.
- Place: section 4 and section 6; lines 199-208, 297-329, 348-353.

## P37-15. How the software is kept working: professional developers, per-check-in builds, nightly end-to-end tests with realistic workflows (X-254, A23)
- What it is: "Employment of professional developers"; "Use of the Atlassian Bamboo system for full code and
  documentation built at each code check-in. We also automatically exercise the code via Atlassian Bamboo, which runs
  an extensive test suite nightly and at developers' requests. Our test suite consists of both unit tests and
  end-to-end workflow integration tests" (lines 250-272). "As new systems come online, we request access to them and
  test workflow execution with a suite of realistic test workflows" (lines 299-301). Conclusions: "Paying attention to
  good documentation, release notes, and nightly testing with realistic workloads and providing backward compatibility
  have also proven very useful" (lines 432-435); "providing more functionality can also lead to a more complex system,
  so it is important to carefully consider decisions about new features" (lines 416-419); students develop algorithms,
  "Promising algorithms are integrated into Pegasus" (lines 252-256), but "the core software has been developed and
  supported by professional developers" (lines 429-432).
- Law: none stated.
- Sizes: "a major release approximately every 9 months and regular minor releases in the interim" (lines 281-283);
  developers "on the project since 2001" (line 252).
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: none.
- Place: section 5 "Software Development Processes" and section 8; lines 242-301, 407-446.

(Lines 447-665 are the reference list, acknowledgements and author biographies; read, no mechanism.)

---

## X-257. Workflow Description Language specification, version 1.3.0 (openwdl; revision 2026-01-12)

Plain copy: `SPEC.master.md`, 14,159 lines; read lines 1-12399 in order (the end of the standard library, "Input and
Output Formats" and Appendices A to C, lines 12400-14159, were not read: window limit, see the hand-back).
`SPEC.main.md` (17 lines) read whole. Places below are lines of `SPEC.master.md` unless marked "main".

## P37-16. Conformance by executable examples, and versions that patches never change (X-257, A25)
- What it is: "For an execution engine to be considered compliant with WDL 1.3, you must pass 100% of the compliance
  tests using `spectool`" (line 3). The spec's own examples carry inputs, expected outputs and a "Test config": `"fail":
  true` for an example that must fail (e.g. lines 674-680), `"exclude_outputs"` (lines 1221-1227), `"tags":
  ["deprecated"]` (3818-3824), `"capabilities": ["cpu"]` etc. (5913-5919), `"ignore": true` (6028-6034),
  `"return_code"` (6220-6226). Revisions are patches: "No functionality is added or removed after the initial revision of
  the specification is ratified" (line 11); "all revisions that carry the same major and minor version numbers are
  considered equivalent" (4017). Main: semantic versioning, "non-breaking changes are added in minor version
  increments ... breaking changes ... in major version increments" (main line 3). Deprecated parts are marked and removed
  at the next major version (line 7).
- Law: imports must be "with the same major version and a minor version less than or equal to the minor version of the
  importing document" (4281). A file without a version statement "must be treated as draft-2" (4015).
- Sizes: compliance threshold 100% (line 3).
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: none.
- Place: header, Revisions, Versioning; lines 1-13, 3999-4017, 4281; main lines 1-17.

## P37-17. A task is a command template the engine instantiates; fixed order: localise inputs, evaluate declarations, run command, evaluate outputs (X-257, A25)
- What it is: "A task encapsulates a Bash script and a UNIX environment and presents them as a reusable function" (344).
  "The execution engine is responsible for instantiating the shell script ... in an environment that meets all specified
  runtime requirements, localizing any input files into that environment, executing the script, and generating any
  requested outputs" (4514). "The command template is evaluated after all of the inputs are staged and before the
  outputs are evaluated" (5078); "All non-output declarations ... must be evaluated prior to evaluating the command
  section" (5703); an output "is evaluated only after the task's command completes successfully" (5378). Only outputs
  are visible to the caller: private declarations "may not be specified by the task caller, nor is it accessible outside
  of the task scope" (4894); "call inputs and private declarations cannot be referenced by the calling workflow" (7635).
- Law: order as quoted; input and private declarations "may not reference declarations in the output section" (5705).
- Sizes: none stated.
- Conditions: the engine is "not responsible for interpreting the contents of the command section to check that it is a
  valid Bash script" (5266). Mixed tabs and spaces in the command: "the behavior is undefined" (5374).
- Cannot do: as in Conditions.
- Depends on: P37-24 (localisation), P37-27 (requirements).
- Place: Introduction; Task Definition; Command Section; Task Outputs; Evaluation of Task Declarations; lines 342-347,
  4494-4548, 4844-4948, 5064-5109, 5264-5266, 5376-5380, 5701-5707.

## P37-18. A workflow is a DAG of calls; the engine orders them by data dependency; "after" adds an order with no data (X-257, A25)
- What it is: "A WDL workflow instead describes the connections between the steps ... It is the responsibility of the
  execution engine to determine the proper ordering of the workflow steps, and to orchestrate the execution" (6870).
  "The execution engine may execute a call as soon as all its inputs are available. If call x's inputs are based on call
  y's outputs ..., x can be run as soon as - but not before - y has completed" (7579). "call x after y after z" creates
  "an explicit dependency ... (i.e., one that isn't based on the availability of y's outputs)", needed only when x must
  wait and does not already use y's output (7581). A declaration on two calls' outputs "is undefined until both ... have
  successfully completed"; "If either of the two tasks fail, the workflow would also fail" (2677). If an input with a
  call-based default is given a value, the dependent call "may start running as soon as the workflow starts"; if not, it
  waits (6981-6984). A call's outputs are usable "immediately after the execution of the call has completed" (7635).
- Law: "It must be possible to organize all of the statements within a scope into a directed acyclic graph (DAG); thus,
  circular references between declarations are not allowed" (2679).
- Sizes: none stated.
- Conditions: a primary file holds at most one workflow; workflows it calls by import are subworkflows (3993-3997).
- Cannot do: no cycles (2679).
- Depends on: P37-31 (names of calls).
- Place: Declarations; Workflow Definition; Evaluation of Workflow Elements; Call Statement; lines 2603-2715,
  3979-3997, 6868-6984, 7417-7690.

## P37-19. Scatter/gather: the body runs once per array element, possibly in parallel; the gather is implicit and keeps input order (X-257, A25)
- What it is: "Given a collection of inputs ..., the scatter step executes a set of operations on each input in
  parallel. In the gather step, the outputs of all the individual scatter-tasks are collected into the final output"
  (7849). Three parts: an expression of type Array[X], the scatter variable of type X visible only in the body, and a body
  of any nested statements (7851-7855). After all iterations, "for a declaration or call output T <name> within a scatter
  body, a declaration Array[T] <name> is implicitly available outside" (7857). Iterations may run "in a separate thread or
  subprocess" or "in a different virtual machine"; regardless, File values use "the workflow's file system context"
  (7923). Calls within one iteration may depend on each other (7925). The task id should include "The index of the task
  instance, if it is within a scatter statement" (6716-6719).
- Law: "The ordering of an exported array is guaranteed to match the ordering of the input array" (7857; also 393-396).
  "If scatters are nested to multiple levels, the output types are also nested to the same number of levels" (7927).
- Sizes: none stated (no limit on width given).
- Conditions: the scatter variable is not accessible outside the body (7925).
- Cannot do: none stated.
- Depends on: P37-18, P37-26; splitting helpers in P37-29b (chunk, zip, cross).
- Place: Advanced WDL Features; Scatter Statement; lines 366-420, 7847-8045, 6716-6719.

## P37-20. Conditional execution and what a skipped branch leaves behind (X-257, A25)
- What it is: clauses `if`, `else if`, `else` are evaluated in order; the first true clause runs "and the entire
  conditional statement suspends further evaluation" (8059). Names declared inside are promoted to the parent scope:
  those made available "under every condition, including the exhaustive else clause" keep their type; the rest become
  optional; a name not evaluated "is set to None" (8061-8066).
- Law: the three-step algorithm at lines 8068-8075 ("If there is no else clause, mark every type in the map as
  optional"); conflicting types with no common type are an error (8073); "The outputs of a conditional are only ever
  single-level optionals, even when there are nested conditionals" (8249).
- Sizes: none stated.
- Conditions: a promoted name that clashes with a parent name is an error (8066).
- Cannot do: no multi-level optional (8249).
- Depends on: P37-19 (inside a scatter a conditional yields Array[T?], lines 8155-8158).
- Place: Conditional Statement; lines 8047-8302.
