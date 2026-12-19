# The url output mode

Add the output mode `url` to the modes of step F2: with `config.mode` set to `'url'`, escaped variable tags (`{{x}}`) are
percent-encoded the way `encodeURIComponent` does it, so a value can be placed in a query string. Triple-brace and
ampersand tags stay raw. Other modes and the default behaviour are unchanged.

**Values.** The string form of the value is encoded (an array gives `a%20b%2Cc` for `['a b', 'c']`, `true` gives `true`).
A lone surrogate in the text is replaced by U+FFFD before encoding, so the encoding never throws.

**The option `config.urlOptions`**, an object, all keys optional, read only while the mode is `url`:

- `space`: `'percent'` (default, a space is `%20`) or `'plus'` (a space is `+`; a real `+` stays `%2B`).
- `keep`: a string of characters that are left as they are, each one of `! # $ & ' ( ) * + , / : ; = ? @ [ ]`.
- `strict`: `true` also encodes `!`, `'`, `(`, `)` and `*` (as `%21`, `%27`, `%28`, `%29`, `%2A`), which
  `encodeURIComponent` leaves. `keep` still wins over it for the characters it names.
- Errors have the code `INVALID_OPTION` and are raised when the render starts, also for a template with no escaped tag:
  `urlOptions` not an object (`mustache: urlOptions must be an object`); a key other than the three above
  (`mustache: unknown url option "<key>"`); `space` of another value (`mustache: url option "space" must be "percent" or
  "plus"`); `keep` not a string (`mustache: url option "keep" must be a string`); a character in `keep` that is not
  allowed (`mustache: invalid url keep character "<c>"`); `strict` not a boolean (`mustache: url option "strict" must be
  true or false`). The keys are checked in the order `space`, `keep`, `strict`; unknown keys come first. With another
  mode the option is not looked at.

**Functions and filters** (registered in any mode):

- `Mustache.url.encode(value, options)` encodes as above with the options of `urlOptions` (checked in the same way) and
  `Mustache.url.decode(text, options)` reverses percent-encoding; with `options.space` set to `'plus'` a `+` is read as a
  space. Text that is not valid percent-encoding is returned unchanged.
- Filter `urlencode`: the same encoding for any mode, with the words `plus` and/or `strict` as arguments to switch those
  on (`{{{ s | urlencode plus strict }}}`). Filter `urldecode`: decoding, with the argument `plus` for `+` as space.
- Filter `qs`: for a plain object, a query string `key=value` pairs joined by `&`, keys and values encoded as
  `encodeURIComponent` does it, in the order of the object's keys; an array value gives one pair for each item, in
  order; `null` and `undefined` values and items give no pair. A value that is not a plain object (a string, a number,
  an array) is returned unchanged.

**Reading a query string back.**

- `Mustache.url.parse(query, options)` returns an object made from a query string: one leading `?` is dropped, the rest is split
  at `&` (empty parts are skipped), each part at its first `=` (a part without `=` has the value `''`), keys and values are
  decoded as `Mustache.url.decode` does (`options.space` of `'plus'` reads `+` as a space; the options are checked as above). A
  key that comes more than once gives an array of its values in order. The empty string and `?` give an empty object. The
  object has no prototype.
- Filter `qsparse`: the same for the value, with the argument `plus` for `+` as space, so that it can feed a section:
  `{{#q | qsparse}}{{a}}-{{b}}{{/q | qsparse}}`.
