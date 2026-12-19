# Rendering a file

Add `Mustache.renderFile(templatePath, view, options)`, which reads the template from a file and renders it.

**Basics.**

- `options.config` is passed to `Mustache.render` as its config.
- `options.partialsDir`: a directory in which partial `name` is the file `<name>.mustache`. Only names made of letters,
  digits, `_`, `-` and `.`, and not starting with `.`, are looked up; any other name, and any partial whose file does not
  exist, renders as empty text. With no `partialsDir` every partial is empty.
- A template file that cannot be read is an error with the code `FILE_NOT_FOUND` and the message
  `mustache: file not found: "<templatePath>"`.

**More options.** `options` is optional. Errors in the options have the code `INVALID_OPTION` and are raised before
anything is read, in the order of this list (the object check and the unknown keys first).

- `options` that is not an object (`null` and arrays included): `mustache: renderFile options must be an object`. A key
  that is not one of those named in this step: `mustache: unknown renderFile option "<key>"`.
- `encoding`: how the bytes of the files (template and partials) are read: `'utf8'` (default; `'utf-8'` means the same) or
  `'latin1'`, or `'ascii'`. Anything else: `mustache: unsupported encoding "<value>"`.
- `partialsExt`: the extension of partial files, default `.mustache`; a string made of a dot and one or more of letters,
  digits, `_` and `-`, otherwise `mustache: invalid partialsExt`.
- `eol`: `'keep'` (default) or `'lf'`, which turns every `\r\n` of the template and of the partials into `\n`; any other
  value: `mustache: eol must be "keep" or "lf"`.
- `maxBytes`: a whole number of at least 1: a template file or a partial file bigger than that many bytes is the error
  `FILE_TOO_LARGE` with the message `mustache: file too large: "<path>"` (a file of exactly that size is fine); a
  partial's error is raised when the render reaches it. Any other value: `mustache: maxBytes must be a whole number of at
  least 1`.
- `partials`: an object of partial texts kept in memory, which wins over `partialsDir` for a name it holds as its own key
  (names such as `constructor` are not found in it).
- `partialsNested: true`: a partial name may be several segments separated by `/` (`{{>layout/header}}` is the file
  `<partialsDir>/layout/header.mustache`); every segment follows the name rule above, so an empty segment or `..` makes the
  partial empty. Without the option a `/` in a name makes it empty.
- A byte order mark at the start of a file read as UTF-8 is dropped, from the template and from partials.
- A template path or a partial file that is a directory is the error `NOT_A_FILE` with the message
  `mustache: not a file: "<path>"`.

**Cache.** With `options.cache` set to `true`, the text of a file is kept after it is read, and used again as long as the
file's modification time and size are as they were when it was read and the `encoding` and `eol` used then are the same;
otherwise it is read again. The check looks at the file on every call, so a file that has been removed is
`FILE_NOT_FOUND` even if cached. `Mustache.renderFile.stats()` returns `{ reads, hits, size }`: files read from the disk
(with or without the cache option), reads served from the cache, and files kept. `Mustache.renderFile.clear()` empties the
cache and sets the counts to zero.

**`Mustache.renderFileAsync(templatePath, view, options)`** returns a promise of the same result; the template file is read
without blocking, partials are read as `renderFile` reads them. Everything that `renderFile` throws (option errors,
`FILE_NOT_FOUND`, render errors) is the promise's rejection with the same error, never a throw.
