# A command that renders a template with a JSON file

Add the command `bin/mustache-json [options] <template-file> <data.json>`, run with `node bin/mustache-json`.

**Rendering.**

- It renders the template file with the parsed JSON file as the view, using the library through `lib/index.js`, and writes
  the result to standard output with no added newline, exit status 0. `--mode <name>` is passed as `config.mode`.
  Options may stand anywhere among the arguments.
- Wrong number of file arguments: a line starting with `usage` on standard error, status 64. The first line of every
  usage message and of `--help` is `usage: mustache-json [options] <template-file> <data.json>`.
- A file that cannot be read: `mustache: cannot read "<path>"` on standard error, status 66.
- Invalid JSON: `mustache: invalid JSON in "<path>"` on standard error, status 65.
- Any error raised by the library while rendering: its message on standard error, nothing on standard output, status 1.

**More options.** All of them take their value from the next argument unless said otherwise.

- `--tags "<open> <close>"`: the delimiters, exactly two non-empty words with one space between (`"<% %>"`) given to the
  render as `config.tags`. Any other value: `mustache: invalid --tags value`, status 64.
- `--partials <dir>`: partial `name` is the file `<dir>/<name>.mustache`. Only names made of letters, digits, `_`, `-`
  and `.` and not starting with `.` are looked up; any other name, a missing file and a missing directory give an empty
  partial. Without the option every partial is empty.
- `--out <file>`: the result is written to that file (created or replaced, no added newline) and nothing goes to standard
  output. If the file cannot be written: `mustache: cannot write "<file>"`, status 73. A render that fails writes no file.
- `--var <name>=<text>` and `--var-json <name>=<json>`, each may be repeated: after the data is read, the top-level key
  `<name>` of the data is set to the text, or to the parsed JSON. They are applied in the order they were given, so the
  last one for a name wins, and the text of `--var` may itself contain `=` (the first one splits). A value without a
  `=` or with an empty name: `mustache: invalid --var "<value>"` (or `--var-json`), status 64. Invalid JSON in
  `--var-json`: `mustache: invalid JSON in --var-json "<name>"`, status 65. If the data is not a JSON object (an array,
  a number, `null`) and any `--var` is given: `mustache: --var needs a JSON object in "<path>"`, status 65.
- A file argument that is `-` is read from standard input; only one of the two may be `-`
  (`mustache: standard input can be used for one file only`, status 64).
- Flags without a value: `--strict` (the render gets `strict: true`, step A4), `--strict-all` (it gets
  `strict: { variables: true, sections: true, partials: true }`), `--standalone-comments` (it gets
  `comments: { standalone: true }`, step A1), `--json-errors`: an error raised by the library is written to standard error as
  one line of JSON `{ "code", "message", "line", "column" }` (the last two left out when the error has none) instead of
  its message; status 1 as before.
- `--help` prints the usage message (the first line above, then a line for each option) to standard output, status 0.
  `--version` prints `mustache-json <Mustache.version>` and a newline to standard output, status 0.
- An option not listed here: `mustache: unknown option "<option>"`, status 64. An option that needs a value and is the
  last argument: `mustache: option "<option>" needs a value`, status 64.
- The order of the checks: errors in the arguments (status 64) first, before any file is read; then the template file, then
  the data file (66); then the JSON (65), the `--var` values and their applying; then the render (1); then the writing (73).
