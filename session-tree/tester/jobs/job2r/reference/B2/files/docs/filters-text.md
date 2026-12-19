# Text filters

Add filters for the pipe syntax of step F2, all named in lower case. The value is converted to its string form first;
numbers are used in their usual string form; a missing value behaves as step F2 sets out. A filter whose arguments do not
fit its description returns the string form of the value unchanged. Arguments follow step F2 (words, or text in double
quotes). Every name below is added to the registry, so `registry.filterNames()` lists it. Lengths are counted in
characters as `String.prototype.length` counts them.

**Cutting.**

- `truncate N`: when the string form of the value is longer than N characters, it is cut so that the result is exactly N
  characters long and ends with the single character `…` (U+2026). Otherwise the value is returned unchanged. If N is not
  a whole number of at least 1, the value is returned unchanged.
- `truncatewords N`: when the text has more than N words (words are separated by runs of whitespace), the first N words
  joined by single spaces and followed by `…`; otherwise the text exactly as it was. N must be a whole number of at
  least 1.
- `slug`: the string form of the value in lower case, with every run of characters other than `a-z` and `0-9` replaced by
  one `-`, and no `-` at the start or end. Accented letters are not transliterated; they count as other characters.
- `striptags`: every `<` up to the next `>` removed (`a <b class="x">b</b> <br/>c` gives `a b c`); a `<` without a later `>`
  stays.
- `default TEXT`: the text when the string form of the value is the empty string (no text given means the empty string),
  otherwise the value. `0` and `false` are values; a missing value never reaches a filter, as step F2 says.

**Padding.** N is a whole number of at least 0, FILL is optional text, a space if not given.

- `padstart N FILL` and `padend N FILL`: the value padded with FILL, repeated and cut as needed, at the start or the end
  until it is N characters long; a value that is already that long, or an empty FILL, changes nothing.
- `center N FILL`: padded on both sides to N characters, half of the padding at the start (rounded down) and the rest at
  the end (`center 5 "*"` on `ab` gives `*ab**`). No room gives the value unchanged.
- `repeat N`: the text repeated N times, N a whole number from 0 to 100 (outside that, unchanged).
- `indent N`: N spaces put in front of every line that is not empty; `indent 0` changes nothing.

**Editing.**

- `replace FROM TO`: every occurrence of the text FROM (a literal text, not a pattern) replaced by TO; without TO the
  occurrences are removed. An empty or missing FROM changes nothing.
- `reverse`: the characters in the opposite order, a surrogate pair staying together.
- `wrap N`: each line of the text (the text is split at its newlines, which are kept) is cut into lines of at most N
  characters by breaking at spaces, words kept whole (a word longer than N gets its own line), runs of spaces between words
  becoming one space; N is a whole number of at least 1.

Filters chain and feed sections as step F2 sets out, and the output of an escaped tag is escaped afterwards.
