# Data filters

Add filters for the pipe syntax of step F2, all named in lower case. As with every filter, the output of an escaped tag is
html-escaped afterwards, a missing value never reaches a filter, and a filter that is given a value of a kind it does not
work on returns the value unchanged (unless it says otherwise). Filters that return lists or objects can be chained and
can feed a section (`{{#items | sort desc}}...{{/items | sort desc}}`); a list that is rendered as text is its string form
(`a,b`). The original value is never changed: filters return new lists. Every name is added to the registry, so
`registry.filterNames()` lists it. A "count" argument is digits only.

**Text of data.**

- `join SEP`: for an array, its items joined with SEP. Without an argument SEP is `,`; the argument `space` means a single
  space. For a value that is not an array, its string form.
- `json N`: the value as JSON text (`JSON.stringify`). With N a whole number from 1 to 10 the text is indented by that many
  spaces; any other N, or none, gives compact text.

**Lists and strings.**

- `first` and `last`: the first or last item of an array, or the first or last character of a string (an empty array
  gives nothing, so the tag renders as for a missing value). With a count, `first 2` and `last 2` give the first or last
  that many items of an array as an array, or characters of a string as a string; `last 0` is empty.
- `length`: the number of items of an array, characters of a string (`String.prototype.length`), own enumerable keys of a
  plain object; for any other value the length of its string form.
- `sort`: a new array in ascending order. When every item is a number they are compared as numbers, otherwise as strings by
  their code units (`C` before `a`). The word `desc` reverses the order. `sort by KEY`: for an array of objects, ordered
  by the own property KEY of each, the same comparison; items that are not objects or lack the key come last, in their
  original order, also with `desc` (`sort desc by n` is accepted too). The sort is stable.
- `uniq`: an array without repeated items, the first of each kept, items compared as `Set` compares them (`1` and `'1'`
  differ). `flip`: an array in the opposite order.

**Objects and numbers.**

- `keys` and `values`: for a plain object, an array of its own enumerable keys, or of their values, in order.
- `pick KEY`: for an array, a new array of the value of the own property KEY of those items that are objects having it
  (others are left out); for a plain object, the value of that own property (nothing if it has none).
- `get PATH`: follows a dotted path of own properties and array indexes through objects and arrays (`a.1.b`); nothing if a
  step is missing. Without PATH the value is returned.
- `sum`, `min` and `max`: for an array, take the items that are numbers or strings of a number (leave out `null`, booleans,
  empty strings and everything else that is not a finite number) and give their sum (0 when there are none), smallest or
  largest (nothing when there are none).
