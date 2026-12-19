# A command that checks templates

Add the command `bin/mustache-lint [options] <template-file>...`, run with `node bin/mustache-lint`.

**Checking.**

- For each file, in argument order, it parses the template with `Mustache.parse`. A template that parses prints
  `<path>: ok` on standard output; one that does not prints `<path>: <the parser's error message>` on standard output.
  Templates that use the repeat section of step C1 are parsed as the library parses them (a repeat inside a repeat is the
  error `mustache: repeat sections cannot nest`). `--quiet` suppresses the `ok` lines only, wherever the option stands.
- Status 0 if every template parsed (and passed the checks below), 1 if any did not.
- No file arguments: a line starting with `usage` on standard error, status 64. A file that cannot be read:
  `mustache: cannot read "<path>"` on standard error and status 66 at once (what was printed before stays printed).
- `--help` prints the usage message (its first line is `usage: mustache-lint [options] <template-file>...`, then a line for
  each option) to standard output, status 0.

**Options.** `--format` and `--tags` take their value from the next argument. Argument errors are status 64, a message on
standard error and nothing on standard output, and come before any file is read.

- `--format text|json`: `text` is the default and prints as above. With `json` each file gives one line of JSON, an
  object: `{ "file": <path>, "ok": true }` for a template that parses, `{ "file", "ok": false, "code", "message", "line",
  "column" }` for one that does not (the error's own `code` and `message`; `line` and `column` left out when the error has
  none). `--quiet` leaves out the objects with `"ok": true` only. Any other value: `mustache: invalid --format value "<v>"`.
  A missing value: `mustache: option "<option>" needs a value`.
- `--tags "<open> <close>"`: the delimiters used to parse, exactly two non-empty words with one space between. Any other
  value: `mustache: invalid --tags value`.
- `--vars`: for a template that parses, also the variables of its top level as `Mustache.variablesOf` (step C4) gives them: in
  `text` a second line `<path>: vars <a>, <b>` after the `ok` line (`<path>: vars (none)` when there are none; `--quiet`
  does not hide it), in `json` a key `"vars"` with the array in the object of the file.
- `--check-filters`: a template that parses is also searched, in the order of the text and inside sections too, for the first
  filter name (the first word of each part after a `|` in a variable or section tag) that is not in `Mustache.registry.filters`
  as an own property. Such a file fails: in `text` as `<path>: mustache: unknown filter "<name>"`, in `json` as an object with
  `"code": "UNKNOWN_FILTER"` and that message. Partial tags are not followed and the tag `{{#repeat ...}}` is not read for filters.
  Without the option filters are not looked at.
- `--summary`: after all the files, a last line `<n> files, <k> failed` in `text`, or `{ "summary": { "files": n, "failed": k } }`
  as an object in `json`; it is printed also with `--quiet`. `n` counts the files that were checked.
- A file argument that is `-` is read from standard input and is called `<stdin>` in the output.
- `--recursive` or `-r`: an argument that is a directory is replaced by the files whose names end in `.mustache` found in it
  and in the directories below it, in this order: the names of each directory sorted as plain strings, a directory's
  content in its place among them. Their paths are written as the argument (without a trailing `/`), a `/` and the names
  joined by `/`. A directory that holds none gives no output. Without the option a directory is an unreadable file.
- An option not listed here: `mustache: unknown option "<option>"`.
