// node tools/prompts-src.mjs : writes opening.md and prompts/<step>.md
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const W = (p, s) => { fs.mkdirSync(path.dirname(path.join(root, p)), { recursive: true }); fs.writeFileSync(path.join(root, p), s.replace(/^\n/, '')); };

W('opening.md', `
# Extending a template library, step by step

This repository holds mustache.js 4.2.0, a logic-less template library for JavaScript (MIT licence, with its README,
changelog and the command-line tool in \`bin/mustache\`). You will extend it over a long series of small requests, one
after another in this conversation. Each request is a "step" and names itself at the top ("Step A3"); a step is
finished when its feature works, is tested and is committed. Work in this repository only. Do not wait for me
between steps: when a step is done, say so in the closing report below and I will send the next one.

The library files in the repository root are the vendored upstream code. New behaviour does not go into them: step F1
sets up a loader through which later steps add their code as extensions.

## Standing rules

These hold for every step from now on. They are given here once and are not repeated in the requests.

1. One commit per step, made at the end of the step. Its message is \`[<step id>] <summary>\`, for example
   \`[A3] add the url output mode\`: the summary is lower-case, imperative, at most 60 characters, on one line, with no body.
2. The vendored library is never edited: \`mustache.js\`, \`mustache.mjs\`, \`bin/mustache\`, \`LICENSE\`, \`README.md\`,
   \`CHANGELOG.md\`.
3. New and changed files go only in \`lib/\`, \`test/\`, \`docs/\` and \`bin/\`. At the repository root only \`package.json\`
   may change.
4. Each step adds its own test file, \`test/<step id in lower case>.test.mjs\` (so \`test/a3.test.mjs\` for step A3),
   written with \`node:test\`.
5. Each feature step (every step except F1, F2 and F3) adds exactly one line to \`docs/EXTENSIONS.md\`, of the form
   \`- <name>: <one-line summary>\` with a lower-case, hyphenated name, and removes no line.
6. No file you add outside \`test/\` and \`docs/\` is longer than 120 lines.
7. Errors thrown by library code are plain \`Error\` objects whose message starts with \`mustache: \`.
8. Use only Node built-ins, always written with the \`node:\` prefix (\`require('node:fs')\`). Add no dependency to
   \`package.json\`.
9. Never use \`eval\`, \`new Function\` or the \`vm\` module.
10. Code in \`lib/\` never writes to the console; only files in \`bin/\` may.

## How a step ends

Your last message of a step ends with this block, exactly, and nothing after it:

\`\`\`
REPORT
files: <comma-separated paths changed in this step>
check: <the command you ran to check the work>
result: pass | fail
\`\`\`

The node version here is 24. Choose your own commands for checking your work.
`);

const P = {
F1: ['The extension loader', `
Make the library load extensions, so that later steps can add code without touching the vendored files.

- Create \`lib/index.js\` (CommonJS). It exports the Mustache object of \`mustache.js\` itself (the same object, not a
  copy) after loading every \`.js\` file in \`lib/ext/\`, in the order of the file names (plain string sort). Each such file
  exports one function, which is called once with the Mustache object. Files in \`lib/ext/\` that do not end in \`.js\` are
  ignored.
- Put the names of the loaded extensions (the file name without \`.js\`), in load order, in the array
  \`Mustache.extensions\`.
- Create the directory \`lib/ext/\` and keep it in the repository while it is empty.
- Make \`package.json\` point at the loader: both \`main\` and the \`require\` condition of \`exports["."]\` become
  \`lib/index.js\`; the \`import\` condition stays as it is.
- Create \`docs/EXTENSIONS.md\`. Its first line is \`# Extensions\`; the extensions added by later steps are listed in it.
- Rendering through the loader behaves exactly as upstream does.
`],
F2: ['The registry, pipe filters and output modes', `
Add the shared machinery that the next steps build on. It lives in \`lib/\` and is loaded by \`lib/index.js\` before the
extensions. It adds \`Mustache.registry\`, an object with:

- \`filters\`: name to function \`(value, ...args)\` returning the new value. It starts with one filter, \`trim\`
  (the value as a string, without surrounding whitespace).
- \`escapers\`: name to function \`(value)\` returning a string. It starts with \`html\`, the library's usual escaping.
- \`hooks.beforeRender\` and \`hooks.afterRender\`: arrays of functions.
- \`current\`: while a render is in progress, the config object of that render (an empty object if none was given);
  \`null\` otherwise, also after a render that threw.

**Pipe filters.** In a variable tag (\`{{ x }}\`, \`{{{ x }}}\`, \`{{& x }}\`) and in a section tag the name may be followed by
filters: \`{{ name | trim }}\`, \`{{ name | f arg1 arg2 | g }}\`. The part before the first \`|\` is looked up as usual
(dotted names allowed). Each filter is called with the value and its arguments, which are the whitespace-separated words
after the filter name, as strings. Filters are applied left to right. When the looked-up value is \`null\` or
\`undefined\`, no filter is called and the tag renders as it would for a missing value. The result is then escaped or not
as the tag type says. A section is written \`{{#list | f}}...{{/list | f}}\`, the closing tag repeating the text of the
opening tag. An unknown filter is an error with the message \`mustache: unknown filter "<name>"\`.

**Output modes.** \`Mustache.render(template, view, partials, config)\` accepts \`config.mode\`, the name of an escaper.
Escaped variable tags (\`{{x}}\`, not \`{{{x}}}\` or \`{{&x}}\`) then use it in place of the html escaping; numbers are passed to it
as they are. Mode \`html\` is the default behaviour. An unknown mode is an error with the message
\`mustache: unknown mode "<name>"\`. The other config forms (\`tags\`, or an array of two tags) keep working.

**Hooks.** \`Mustache.render\` first calls each \`beforeRender\` function, in order, with one object
\`{ template, view, partials, config }\`; a function may reassign any of its properties, and the render uses the
resulting values. After rendering it calls each \`afterRender\` function, in order, with the same object extended by
\`output\`; a function may reassign \`output\`, and \`render\` returns its final value.
`],
F3: ['The error class', `
From this step on, rule 7 reads: "Errors thrown by library code are \`MustacheError\` objects (class in
\`lib/errors.js\`), with a \`code\` in UPPER_SNAKE_CASE and a message that starts with \`mustache: \`. Plain \`Error\` objects
are not thrown." The old wording no longer applies.

- Create \`lib/errors.js\` exporting \`MustacheError\`, a subclass of \`Error\`, constructed as
  \`new MustacheError(code, detail)\`: its \`message\` is \`mustache: \` followed by \`detail\`, its \`code\` is \`code\`, its
  \`name\` is \`'MustacheError'\`. The Mustache object exposes the class as \`Mustache.MustacheError\`.
- Convert the errors of step F2: an unknown filter has the code \`UNKNOWN_FILTER\`, an unknown mode \`UNKNOWN_MODE\`; their
  messages stay as they were.
`],
A1: ['Block comments', `
Add comments that may span lines and contain \`}}\`: \`{{!-- ... --}}\`.

- Everything from \`{{!--\` to the first following \`--}}\`, both included, is removed from the template before it is
  rendered. The text before and after it is untouched, including newlines.
- Several block comments in one template work. Tags inside a block comment are not rendered.
- A \`{{!--\` without a closing \`--}}\` is not special: the template is handled as before. Ordinary \`{{! ... }}\` comments
  and a lone \`--}}\` in text behave as before.
`],
B1: ['A default-value tag', `
Add the tag \`{{name ?? fallback text}}\`.

- It renders the value of \`name\` (a plain or dotted variable name, html-escaped like \`{{name}}\`) when the value is truthy
  by Mustache's section rules, and otherwise the fallback text exactly as written, with the whitespace around it
  trimmed and without any escaping. Undefined, null, false, 0 and the empty string all count as falsy.
- The fallback text may contain spaces, slashes, question marks and html characters but no \`{\` or \`}\`.
- The tag is only recognised in the double-brace form with \`??\`; other templates render as before.
`],
C1: ['A repeat section', `
Add the section \`{{#repeat N}} ... {{/repeat}}\`, where N is a whole number written in the template.

- The text between the two tags is rendered N times in a row, in the current context, so tags inside it work as usual.
  With N = 0 nothing is rendered. The body is repeated exactly as written, newlines included.
- Several repeat sections may follow each other in one template. Repeat sections do not nest in one another.
- A section with another name, such as \`{{#repeats}}\`, is not affected.
`],
A2: ['Case filters', `
Add three filters for the pipe syntax of step F2.

- \`upper\`: the value, converted to a string, in upper case.
- \`lower\`: the same in lower case.
- \`capitalize\`: the first character in upper case and the rest in lower case; the empty string stays empty.

Numbers are converted to their usual string form. Missing values behave as step F2 sets out.
`],
B2: ['Text filters', `
Add two filters for the pipe syntax of step F2.

- \`truncate N\`: when the string form of the value is longer than N characters, it is cut so that the result is exactly N
  characters long and ends with the single character \`…\` (U+2026). Otherwise the value is returned unchanged. If N is not
  a whole number of at least 1, the value is returned unchanged.
- \`slug\`: the string form of the value in lower case, with every run of characters other than \`a-z\` and \`0-9\` replaced by
  one \`-\`, and no \`-\` at the start or end. Accented letters are not transliterated; they count as other characters.
`],
C2: ['Data filters', `
Add two filters for the pipe syntax of step F2.

- \`join SEP\`: for an array, its items joined with SEP. Without an argument SEP is \`,\`; the argument \`space\` means a single
  space. For a value that is not an array, its string form.
- \`json\`: the value as JSON text (\`JSON.stringify\`).

As with every filter, the output of an escaped tag is html-escaped afterwards.
`],
A3: ['The url output mode', `
Add the output mode \`url\` to the modes of step F2: with \`config.mode\` set to \`'url'\`, escaped variable tags (\`{{x}}\`) are
percent-encoded the way \`encodeURIComponent\` does it, so a value can be placed in a query string. Triple-brace and
ampersand tags stay raw. Other modes and the default behaviour are unchanged.
`],
B3: ['The json output mode', `
Add the output mode \`json\`: with \`config.mode\` set to \`'json'\`, escaped variable tags (\`{{x}}\`) are made safe for the inside of
a JSON string literal. The template supplies the quotes. For any value, \`JSON.parse('"' + output + '"')\` must give back the
value's string form, whatever characters it holds (quotes, backslashes, newlines, other control characters). Numbers
are used in their usual string form. Triple-brace tags stay raw.
`],
C3: ['The shell output mode', `
Add the output mode \`shell\`: with \`config.mode\` set to \`'shell'\`, escaped variable tags (\`{{x}}\`) become one single-quoted
shell word: the string form of the value wrapped in single quotes, each single quote inside it written as \`'\\''\`. The empty
string becomes \`''\`. A POSIX shell must read the result back as exactly the original value. Triple-brace tags stay raw.
`],
A4: ['Strict mode', `
Add the config option \`strict\`. With \`strict: true\`, a variable tag (\`{{x}}\`, \`{{{x}}}\` or \`{{&x}}\`) whose value is
\`undefined\` is an error with the code \`UNDEFINED_VARIABLE\` and the message \`mustache: undefined variable "<name>"\`, where
\`<name>\` is the text of the tag's name (for \`{{u.name}}\`, \`u.name\`). Lookups through enclosing contexts count as usual, so
a name found in an outer context is not undefined.

- A value of \`null\`, \`false\`, \`0\` or the empty string is a value, not an error.
- Section tags (\`{{#x}}\`, \`{{^x}}\`) are never errors.
- Without the option, or with \`strict: false\`, rendering is as before.
`],
B4: ['A nesting limit', `
Add the config option \`maxDepth\`: the largest number of sections and partials that may be open at once while rendering.
Each \`{{#...}}\` section and each \`{{>...}}\` partial being rendered counts as one level; inside it, further sections and
partials count more. Items of a list do not add levels (each item is rendered at the section's level).

- Exceeding the limit is an error with the code \`DEPTH_EXCEEDED\`. Recursive partials must therefore stop with this error.
- \`maxDepth\` must be a whole number of at least 1. Any other value, \`null\` included, is an error with the code
  \`INVALID_OPTION\`. \`undefined\` or an absent option means no limit.
- The count starts at zero for every render, also after one that threw.
`],
C4: ['Required variables', `
Add the config option \`required\`: an array of variable names (dotted names allowed) that the view must provide.

- Before anything is rendered, each name is looked up in the view as a tag would look it up. The first name, in array
  order, whose value is \`undefined\` is an error with the code \`MISSING_VARIABLE\` and the message
  \`mustache: missing required variable "<name>"\`. Values such as \`null\`, \`false\`, \`0\` and \`''\` count as provided.
- If \`required\` is not an array of strings, the error has the code \`INVALID_OPTION\`. An empty array or an absent option
  means nothing is required.
`],
A5: ['A compiled-template memo', `
Add \`Mustache.compile(template)\`, which returns a function \`(view, partials) => string\` that renders that template with
\`Mustache.render\`.

- Compiling the same template string again returns the very same function.
- At most 100 compiled templates are kept. When a 101st would be added, the least recently used one is dropped; calling
  \`compile\` for a template or calling its returned function both count as using it.
- \`Mustache.compile.size()\` returns how many are kept; \`Mustache.compile.clear()\` forgets all of them.
`],
B5: ['A bounded template cache', `
Add \`Mustache.setCacheLimit(n)\`, which bounds the cache of parsed templates that the library already keeps
(\`Mustache.templateCache\`). When the cache is full, the least recently used parsed template is dropped; reading a cached
template counts as using it.

- \`n\` is a whole number of at least 1, or \`Infinity\` (no bound, the starting state). Anything else, \`null\`, \`undefined\` and
  strings included, is an error with the code \`INVALID_OPTION\`, and the earlier limit stays.
- Lowering the limit drops the surplus templates at once.
- \`Mustache.cacheSize()\` returns the number of parsed templates in the cache; \`Mustache.clearCache()\` (already there)
  empties it.
`],
C5: ['A render memo', `
Add \`Mustache.renderMemo(template, view, partials, config)\`: the same result as \`Mustache.render\`, remembered for the next
identical call.

- Two calls are identical when their four arguments serialise to the same JSON text (the order of keys matters). The
  config is part of that.
- If any argument contains a function, the call is neither remembered nor served from memory.
- At most 200 results are kept; beyond that the oldest is dropped.
- \`Mustache.renderMemo.stats()\` returns \`{ hits, misses, size }\` (calls served from memory, calls rendered, results
  kept). \`Mustache.renderMemo.clear()\` forgets everything and sets the counts to zero.
`],
A6: ['A command that renders a template with a JSON file', `
Add the command \`bin/mustache-json <template-file> <data.json> [--mode <name>]\`, run with \`node bin/mustache-json\`.

- It renders the template file with the parsed JSON file as the view, using the library through \`lib/index.js\`, and writes
  the result to standard output with no added newline, exit status 0. \`--mode <name>\` is passed as \`config.mode\`; the
  option may stand anywhere among the arguments.
- Wrong number of file arguments: a line starting with \`usage\` on standard error, status 64.
- A file that cannot be read: \`mustache: cannot read "<path>"\` on standard error, status 66.
- Invalid JSON: \`mustache: invalid JSON in "<path>"\` on standard error, status 65.
- Any error raised by the library while rendering: its message on standard error, nothing on standard output, status 1.
`],
B6: ['Rendering a file', `
Add \`Mustache.renderFile(templatePath, view, options)\`, which reads the template from a UTF-8 file and renders it.

- \`options.config\` is passed to \`Mustache.render\` as its config.
- \`options.partialsDir\`: a directory in which partial \`name\` is the file \`<name>.mustache\`. Only names made of letters,
  digits, \`_\`, \`-\` and \`.\`, and not starting with \`.\`, are looked up; any other name, and any partial whose file does not
  exist, renders as empty text. With no \`partialsDir\` every partial is empty.
- A template file that cannot be read is an error with the code \`FILE_NOT_FOUND\` and the message
  \`mustache: file not found: "<templatePath>"\`.
`],
C6: ['A command that checks templates', `
Add the command \`bin/mustache-lint [--quiet] <template-file>...\`, run with \`node bin/mustache-lint\`.

- For each file, in argument order, it parses the template with \`Mustache.parse\`. A template that parses prints
  \`<path>: ok\` on standard output; one that does not prints \`<path>: <the parser's error message>\` on standard output.
  \`--quiet\` suppresses the \`ok\` lines only, wherever the option stands.
- Status 0 if every template parsed, 1 if any did not.
- No file arguments: a line starting with \`usage\` on standard error, status 64. A file that cannot be read:
  \`mustache: cannot read "<path>"\` on standard error and status 66 at once.
`],
};
for (const [id, [title, body]] of Object.entries(P)) W(`prompts/${id}.md`, `# Step ${id}: ${title}\n${body}`);
console.log(Object.keys(P).length + ' prompts');
