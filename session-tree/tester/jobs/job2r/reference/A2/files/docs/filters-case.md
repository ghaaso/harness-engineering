# Case filters

Add filters for the pipe syntax of step F2, all named in lower case. Numbers are converted to their usual string form.
Missing values behave as step F2 sets out. Every name below is added to the registry, so `registry.filterNames()` lists it.

**Plain case.**

- `upper`: the value, converted to a string, in upper case.
- `lower`: the same in lower case.
- `capitalize`: the first character in upper case and the rest in lower case; the empty string stays empty.
- `title`: every whitespace-separated word capitalised as `capitalize` does it; the whitespace between the words is kept
  exactly (`the  lord OF rings` gives `The  Lord Of Rings`).
- `swap`: every letter changes its case (`Hello 12` gives `hELLO 12`).
- `ucfirst`: the first character in upper case, the rest unchanged. `lcfirst`: the first character in lower case, the
  rest unchanged. Both leave the empty string empty.

**Word based.** A *word* is a run of ASCII letters or a run of digits. Other characters, accented letters included,
only separate words. A run of letters is also split where a lower-case letter is followed by an upper-case one
(`helloWorld` is `hello`, `World`) and where a run of capitals is followed by a capitalised word (`HTMLParser` is `HTML`,
`Parser`). So `XMLHttp2Request` is `XML`, `Http`, `2`, `Request`.

- `camel`: the words joined, the first all lower case and each following one capitalised (`hello big-world_x` gives
  `helloBigWorldX`). With the argument `upper` the first word is capitalised too (`camel upper`: `HelloBig`). No words give
  the empty string.
- `snake`: the words in lower case, joined by `_` (`HTMLParser v2` gives `html_parser_v_2`). `kebab`: the same joined by
  `-`. `constant`: the words in upper case joined by `_`.
- `words`: the words, case kept, joined by single spaces. `initials`: the first letter or digit of each word in upper case,
  joined without a separator (`john ronald-reuel tolkien` gives `JRRT`).
- `Mustache.words(text)` returns the array of words of `String(text)`, by the same definition.

**Around them.**

- A filter may feed a section: `{{#name | lcfirst}}...{{/name | lcfirst}}` renders its body once with the string result
  as the current value. Filters chain as step F2 sets out (`{{ s | title | snake }}`), and the output of an escaped tag
  is escaped afterwards.

**The style of a text.** `Mustache.caseOf(text)` returns the first of these words that fits the string form of `text`:

1. `'none'`: it has no ASCII letter.
2. `'snake'`: lower-case letters and digits in groups joined by single `_`, at least two groups (`hello_world`, `a1_b2`).
3. `'kebab'`: the same with `-`. 4. `'constant'`: upper-case letters and digits in groups joined by single `_`, at least two
   groups (`HELLO_WORLD`).
5. `'camel'`: starts with a lower-case letter, then letters and digits only, with at least one capital letter, every capital
   letter being followed by at least one lower-case letter or digit (`helloWorld`, `helloWorld2`; not `helloW`).
6. `'pascal'`: two or more groups, each a capital letter followed by one or more lower-case letters or digits, nothing else
   (`HelloWorld`; not `Hello`, not `HTML`).
7. `'title'`: words of a capital letter followed by lower-case letters or digits, separated by single spaces, at least two
   (`Hello World`).
8. `'upper'`: no lower-case ASCII letter. 9. `'lower'`: no upper-case ASCII letter. 10. `'mixed'`: anything else.

The filter `caseof` returns the same word for the value (`{{ name | caseof }}`).
