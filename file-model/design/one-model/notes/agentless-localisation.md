# Xia, Deng, Dunn, Zhang, "Agentless: Demystifying LLM-based Software Engineering Agents" (arXiv 2407.01489): its localisation step

**What was read.** The parts about localisation, in full: section 1 (introduction), section 3 opening and 3.1 (the three
localisation steps), section 4 (set-up), 5.1.2 (localisation results), 5.2.1 (the localisation ablation), 6.1 (the
classification of the benchmark's issues by how much location they give away). Not read: related work (2), repair and
patch validation (3.2, 3.3), the repair and validation results and ablations (5.1.1, 5.1.3, 5.1.4, 5.2.2, 5.2.3), 6.2
and 6.3 (the filtered benchmarks), threats, conclusion, references. Why only these: the brief asks for the localisation
part; repair is outside our task. The numbers of table 2 did not come through as text; its findings are quoted from the
paragraph that describes it.

## The mechanism

- **No agent: a fixed pipeline of prompts.** The model does not decide what to do next; each step is one prompt with
  a fixed input (section 1, 3).
- **Step 1, files.** (a) The repository's file tree, printed like the `tree` command, plus the issue, go to a large
  model, which names the top N suspicious files from paths alone. (b) In parallel, the model names folders that are
  irrelevant; the files outside them are cut into 512-token chunks, embedded with a general embedding model, and the
  files holding the chunks most similar to the issue are retrieved. (c) The two lists are merged by taking the files
  most common to both. Default N = 3 (section 3.1.1, 4).
- **Step 2, elements.** For the chosen files a skeleton (class and function headers, fields, module and class
  comments) goes to the model, which names the classes and functions to look at (3.1.2).
- **Step 3, edit locations.** The code of those elements goes to the model, which names lines, functions or classes;
  sampled four times (3.1.3, 4).

## What it can do

- **Read a repository's paths as evidence.** The model's prompting from the file tree alone kept the right file in
  78.7 % of cases, the chunk embedding alone in 67.7 %, the two merged in 81.7 % (section 5.2.1, describing table 2).
  Read as mechanism: file and folder names carry much of the file-level signal for issue text, and the two channels
  find different files, so they complement each other.
- **Keep the reader's input short by narrowing in stages.** Whole files gave contexts over 3,000 lines and found fewer
  right elements than skeletons under 800 (5.2.1); "LLMs cannot handle long context very well, so providing the entire
  file contents can confuse the model". The shape is the two-stage pipeline of the lecture notes (cheap wide stage,
  expensive narrow stage), with the reader seeing a compressed view of each file rather than all of it.
- **Benefit from a question that already names the file.** The authors' manual reading of the 300 benchmark issues:
  "around half of the issues already provide the location of the file needed to be edited in the description" (6.1),
  in words or in a stack trace; under 10 % give the exact lines.

## What it cannot do, with the counterexample

1. **Rank.** It returns N = 3 files. Recall beyond three is undefined, and LocAgent (section 5.3) notes that it
   "identifies only a limited number of locations". Counterexample: a fix touching five files; at most three can be
   named, and the coding agent is given no ordered remainder.
2. **Be cheap.** Every question costs several prompts to a large model, the file tree of the whole repository among
   them (the tree of a large repository alone is many thousands of tokens), plus embedding the repository's chunks.
   It saves the agent's turns, not the large model's reading.
3. **Reach a file whose name and text do not resemble the issue.** Both channels are similarity to the issue: the
   tree prompt judges paths, the embedding judges chunks. Counterexample: a symptom in a view, the cause in a shared
   validator two calls away: neither channel sees the link (LocAgent's measure of "hops" exists for this case, and
   reports Agentless falling where exploration beyond the query is needed).
4. **Use history.** Nothing about what changed together.
5. **Tell skill from recall.** Run with a large commercial model on public issues of popular repositories, all before
   its training cut-off.

## What it means for the decisions

- **The path is a channel of its own.** A model that reads only file contents throws away the signal Agentless shows
  paths carry. The first stage should index the path (split into words) as well as the content, and the reader should
  see the path with each file's text.
- **Half of public issues name the file.** That is the same fact our record found in commit messages (a right file
  named in about a third of cases). A trained model's score on issue text is therefore mostly decided by whether the
  named-file channel is exact; what a learned model adds must be measured on the questions that do not name a right
  file, reported apart from those that do.
- **A compressed view of each file for the reader.** A cross-encoder that reads a fixed number of tokens per file
  should read the most informative part (the path, the skeleton or the best-matching chunk), not the first tokens.
  This is the MaxP choice of the lecture notes, with the skeleton as a cheap alternative unit.
- **Simplicity beat autonomy here for a reason that carries to us**: a fixed sequence of steps with a fixed input each
  cannot wander, and its cost is known in advance. Our design should have the same property: a fixed pipeline, no
  model-chosen actions.
