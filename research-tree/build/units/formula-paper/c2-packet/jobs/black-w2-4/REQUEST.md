Make the change described below in this repository.

The tests that judge it are already in the working tree (listed at the end); do not change them. The change is
finished when this command passes:

    python tests/test_black.py

Work on your own until it passes: do not ask questions, and decide for yourself wherever the description is silent.
Work from this repository alone: do not fetch this project's own code or history from the network.

What the change is, in its authors' own words (the commit messages, oldest first):

Include Grammar.txt in the distribution

Actually use the bundled Grammar.txt

Bummer, Python 3.8 builds don't work yet

testimonials += 1  # kennethreitz

Update code formatting

!XXX doesn't render as code formatting, XXX does
Mention *args and **kwargs backport

Use HTTPS

Add Python 3-only classifier

https://pypi.python.org/pypi?%3Aaction=list_classifiers
Fix invalid spacing of dots in relative imports

Fixes #6
Fixes #13

Fix spurious space in parenthesized set expressions

Fixes #7

Fix spurious extra spaces after opening parentheses and in default arguments

Fixes #14
Fixes #17

Fix spurious space after unary expression

This happened when the operand was a complex expression.

Fixes #15

Fixed malformed link to pathlib

Add --check

Fixes #9

Fix tests after introducing --check

Don't split on for-loop variable unpacks

Fixes #23

Only use trailing commas in function signatures when it's safe

Trailing commas after * or ** in a function signature are only safe for Python 3.6
code.  So now Black checks whether the file was already Python 3.6 to begin
with.  If so, trailing commas are used in such cases.  Otherwise, they're not.

When * and ** don't appear in a function signature, the trailing comma is
always safe.

Fixes #8

Add mypy to CI

Clean up typing ignores, fix build

Fix numpy-style array indexing

Fixes #33

Also run mypy on test_black.py

Fix spurious space after star-based unary expression

This happened when the operand was a complex expression.

Fixes #31

Bump version, update README with current fixes

Add flake8 to CI, too

Add words

Ignore empty bracket pairs while splitting

Fixes #35

Remove the trailing comma if there is only one argument to a call

This makes it consistent with removing the trailing comma when multiple
arguments to a call fit in a single line. It also makes it a tiny bit more
likely that an expression will fit a line that didn't use to.

Use implicit defaults for auto_attribs

It reads much nicer.

Line breaks before logical operators (#36)

Fixes #21
blib2to3: Never put prefixes on DEDENT leaves

Describe fix for #21 in README

Don't put four empty lines between top-level functions split by a comment

Consolidate empty line handling in EmptyLineTracker

Previously, extra newlines left on imports were handled sort of by accident.
Now it's all handled uniformly in one place.

Don't fold postscriptum standalone comment into last statement

This happened when the last statement was a simple statement.

Fixes #18
Fixes #28

Set a 3.6+ python-tag for the wheel

Fixes #37

Native README.md support on PyPI \o/

See: https://dustingram.com/articles/2018/03/16/markdown-descriptions-on-pypi

18.3a2

Update formatting example

More support for numpy tuple indexing

Add piping from stdin to stdout with a - (#25)

Being able to format code by piping it through the formatter makes it much easier to integrate with tools like google/vim-codefmt or Chiel92/vim-autoformat.
Update README with stdin information

Restore ability to format code with legacy usage of `async` as a name

Fixes #20
Fixes #42

Don't remove single empty lines outside of bracketed expressions

Fixes #19

Fix numpy-style array indexing for real

Fixes #33

Don't write back stdin to stdout when --check is passed

Support skipping AST printing on test failure

Treat comments less magically

Mention joslarson.black-vscode

Fixes #45

Fix tests on 3.7

18.3a3

Twine 1.11.0

Extra newlines in code examples

Mention how stdio handling works

Fixes #57

Pin attrs to >=17.4.0 for @dataclass use

Fixes #54

Don't omit whitespace when the factor is not a math operator

Fixes #55

Omit extra space in kwarg unpacking if it's an argument

Fixes #46

Badges. BADGES. BAAADDDGGGEEESSS!!!

Don't remove the single trailing comma from square bracket indexing

Fixes #59

Mention fix for #59

Mention delimiter_split() in CannotSplit docstring

Only return exit code 1 when --check is used

Also, output less confusing messages in --check.

Fixes #50

Automatic detection of deprecated Python 2 forms of print and exec

Note: if those are handled, you can't use --safe because this check is using
Python 3.6+ builtin AST.

Fixes #49

Ignore typing error around Node/Leaf

Properle space complex expressions in default values of typed arguments

Fixes #60

Omit extra space in Sphinx auto-attribute comments

This feature of Sphinx is described in:
http://www.sphinx-doc.org/en/stable/ext/autodoc.html#directive-autoattribute

Fixes #68

add sphinx docs skeleton (#71)

Introduce DebugVisitor.show() + tests

blib2to3: Never put prefixes on INDENT leaves either

Implement `# fmt: off` and `# fmt: on`

Fixes #5

Documentation fixes for ReadTheDocs

More documentation fixes for ReadTheDocs

Compress the logos better

Link to ReadTheDocs

Not actually using the Model T logo after all

ReadTheDocs badge

The site is cleaner without the 'Related' cruft.

Coverage reporting

18.3a4

Consistently style the name (#76)

Any logo you like

Include .out file(s) in the distribution (#77)

> FileNotFoundError: [Errno 2] No such file or directory: '/home/user/pkg/build/black/src/black-18.3a4/tests/debug_visitor.out'
Custom MIT license badge

Self-host PyPI-related badges

Improve pypi badge template

Add Emacs text editor integration to the README. (#79)

Big documentation deduplication

Most is not generated from README.md so we no longer have to remember to update
two Change Logs, and so on!

If we decide to diverge from the README in Sphinx, that's fine, too. We will
just create dedicated documents.

Don't crash and burn on empty lines with trailing whitespace

Fixes #80

It's obviously not just me, yo. Thanks y'all 🖤

Allow up to two empty lines on module level and single empty lines otherwise

Fixes #74

First stab at the Vim plugin!

document classes, functions, exceptions (#82)

Auto-generated documentation-related fixes

More minor documentation-related changes

Add DebugVisitor.show() to documentation under utility functions

Show __str__ in UnformattedLines

Use imperative language in all docstrings

Fix --check with multiple files (#88)

Passing multiple files to --check would previously result in the report
being printed as if the files had been written to.
Remove the test-specific .flake8 file

use conda for rtd

Remove standalone comment hacks

Now Black properly splits standalone comments within bracketed expressions.
They are treated as another type of split instead of being bolted on with
whitespace prefixes.

A related fix: now multiple comments might appear after a given leaf.

Fixes #22

More comments tests

Mention fix for #22 in changelog

float python in doc build

Merge pull request #89 from willingc/doc-conda

use conda for readthedocs
Graceful shutdown in case of cancellation

Document asyncio fixes

Normalize string quotes (#75)

* Normalize string quotes

Convert single-quoted strings to double-quoted. Convert triple single-quoted strings to triple double-quoted. Do not touch any strings where conversion would increase the number of backslashes.

Fixes #51.

* reformat Black itself

Lines now break before all delimiters (#94)

The default behaviour is that now all lines break *before* delimiters,
instead of afterwards. The special cases for this are commas and
behaviour around args.

Resolves #73
Describe how string literals are handled (#96)

Support --diff for both files and stdin

Fixes #87

Improve test coverage a bit

Clarify why Black prefers double quotes

Don't insert trailing commas after standalone comments

Ignore `# fmt: off` as inline comment

Black cannot currently support this form due to its generator-based nature.
This is mostly a problem for existing `# yapf: disable` usage as trailing
comment.

Fixes #95

acks += zsol

18.4a0

[blib2to3] Make the grammar pickles faster

Add --quiet

Fixes #78

Fix --check for multiple files (#101)

3.6.5 grammar pickles

acks += ikatanic

Add integration for pre-commit.com (#104)

Fixes #103
Handle backslashes in raw strings while normalizing (#105)

In raw strings, a single backslash means a literal backslash. It is also used to escape quotes if it precedes them. This means it is impossible to change the quote type for strings that contain an unescaped version of the other quote type.
Fixes #100
Add a description for the pre-commit hook (#107)

This string appears on the hooks page on pre-commit.com.
Update `language-version` => `language_version` (#106)

Update change log

acks += asottile

Simplify delimiter logic

Handle arbitrary number of backslashes during string normalization (#110)

[blib2to3] Support non-ASCII identifiers

This support isn't *exactly* right per PEP 3131 as the regex engine is a bit
too limited for that and I didn't want to spend time on Other_ID_Start and
Other_ID_Continue unless they're actually needed.

Hopefully this doesn't slow it down too much.

Link VCS integration in documentation

team += autophagy

Document that W503 is not compliant with PEP 8 (#114)

README: Add instructions for PyCharm (#81)

Instructions to add `black` to "External Tools" in PyCharm.

Adapted from https://kirankoduru.github.io/python/pylint-with-pycharm.html

Add support for all valid string literals (#115)

Console formatting nits

team += zsol

Automatic parentheses management

Fixes #4

Fix an embarrassing UnboundLocalError

Don't omit escaping the second consecutive quote

This would produce invalid code for strings like `"x = ''; y = \"\""`.

18.4a1

Add windows support for black vim plugin (#123)

This is mostly a best effort support, and I only tested it on my
machine.
Fix parsing of unaligned standalone comments

Fixes #99
Fixes #112

Remove debug print

Fix placement of dictionary unpacking inside dict literals

Fixes #111

Make Vim plugin work on macOS/Linux again

Advertise Windows support in Vim plugin

Consistent empty lines in Change Log

Open temporary files with utf-8 encoding (#126)

This is not the default on Windows.
Handle unnecessarily escaped strings (#128)

18.4a2

Generalize star expression handling

Fixes #132

Parse complex expressions in parameters after * and **

use STARS instead of STAR | DOUBLESTAR

Add changelog entry

Merge pull request #138 from ambv/star-expr

Parse complex expressions in parameters after * and **
add sublack plugin for sublimetext (#137)

Added caching (#136)

Black will cache already formatted files using their file size and
modification timestamp. The cache is per-user and will always be used
unless Black is used with --diff or with code provided via standard
input.
Update 3.6.4 grammar pickle

Revert `format_file_in_place()` and `format_stdin_to_stdout()` to return bools

`Changed.CACHED` is meaningless for those two functions.

Simplify single-file vs. multi-file modes

Docstring for `max_delimiter_priority_in_atom()`

Update documentation

* Add "Ignore non-modified files" from the README
* Add missing functions to the reference

Solve the Travis failure with 3.7 from deadsnakes

Store pickles for 3.8.0a0

acks += ojii

Print exact Python version with build date

Remove dead code

fixed cache file location in readme (#150)

Skip handling signals on event loops that don't support it (#156)

Move delimiter token skipping to BracketTracker

Also, added lambda argument delimiter skipping.

Fixes #133

Add AppVeyor for Windows builds

[#149] Make check and diff not mutually exclusive (#161)

Fixes #149.
Fix tests on windows (#159)

Refactor `reformat_one` and `schedule_formatting` to decrease state

acks += csurfer

Show full path on diffs

Fixes #130

Put the PSF license in blib2to3/ to mark that code. (#162)

The blib2to3/ code is PSF licensed as that is where the code originated.
This change just drops a proper copy of that license file into the
directory tree to make that clear.
Remove nonsensical grammar from blib2to3

Accelerate Unicode identifier support (backport from Lib/tokenize.py)

Allow standalone comments to close code blocks

Fixes #16
Fixes #32

Improve change log message

Add install instructions for Vim plugin (#131)

[#154] Handle comments between decorators properly (#166)

Support sticky standalone comments (comments preceding defs, classes, and decorators)

Fixes #56
Fixes #154

Make cache work with non-default line lenghts (#163)

Split ternary expressions

Fixes #141

Do not enforce empty lines after control flow statements

Fixes #90

Split imports like isort

Fixes #127

Partially addresses #152

18.4a3

Add `explode_split` to documentation

Reword inspiration

Fixes #167

18.4a4 hotfix: don't populate the cache on --check

Fixes #175

.gititnore += .vscode

fix type errors in setup.py (#179)

Format subscriptions in a PEP-8 compliant way (#178)

Fixes #157
Should this be  "_cede_ control" (#187)

Remove unnecessary shebang lines (#189)

Since black.py is not marked as executable, the shebang in black.py serves
no purpose. black should be invoked through its entry point any way.

token.py is an internal module without a __name__ == '__main__' block or
other executable code. It contains just list of constants and small
helper functions.

Signed-off-by: Christian Heimes <christian@python.org>
More detailed isort configuration explanation

Add more files/directories to .gitignore (#191)

Ignore .tox, black.egg-info and __pycache__ directories.

Signed-off-by: Christian Heimes <christian@python.org>
Output something when no files are reformatted (#190)

Just executing ``black`` without any argument does not print any message
to stdout or stderr. It's rather confusing, because the user doesn't
know what happened.

In ``len(sources) == 0`` case, black now prints ``No paths given. Nothing to
do``.

Signed-off-by: Christian Heimes <christian@python.org>
Removing empty parentheses after class name (#180)

Formatting nits

Update README (change log; acks += skapil; acks += tiran)

Don't leave invalid trailing comma on imports

Fixes #185

Make parentheses invisible recursively in atoms

This fixes non-deterministic formatting when multiple pairs of removable
parentheses are used.

Fixes #183

Diff version

Don't fail the entire right_hand_split if an optional split failed

Fixes splitting long import lines with only a single name.

Upgrade dependencies

Addresses #174 Neovim Error (#197)

Neovim uses stdout for `msgpack` communication and the `subprocess` call for `virtualenv` was leaking that stream. Fix is to attach to a `subprocess.PIPE`.
Discover whether a file is Python 3.6+ also by stars in calls

Fixes a pathological situation where if a function signature used a trailing
comma but was later reformatted to a single line (with the trailing comma
removed), Black would change its mind whether a file is Python
3.6-compatible between runs.

Delimit multiline expressions according to math operator priority

Fixes #148

Fix docstrings of visit_stmt and normalize_invisible_parens

Automatic management of parentheses in assignments

Fixes #140

Note: this is an evolution but the end result needs to be different.  See
cantfit.py for some good examples on bad formatting caused by this change.

Support nested lambdas in BracketTracker

Automatic management of parentheses in `elif`, too

Clarify language in README

Fix docstring of is_vararg

Don't make parentheses invisible around yield expressions

Show badge for stable docs, not latest

Remove u prefix if unicode_literals is present (#199)

Adding Jupyter Notebook magic command (#200)

Document string prefix standardization

Update Travis to use the default 3.7-dev binary

fix a spelling typo (#206)

Check for broken symlinks before checking file data (#202)

Travis workaround script no longer necessary

acks += JelleZijlstra

Re-use indexes of current iteration in `comments_after()`

Don't explode trailers that fit in a single line

acks += miggaiowski

Add support for pyi files (#210)

Fixes #207
Warn that `right_hand_split()` modifies `bracket_depth` in leaves

Document .pyi formatting

Simplify `is_trivial_*` methods

Don't use optional parentheses in unnecessary situations

If an expression starts or ends with a bracket and only contains a single
delimiter, don't wrap it in additional optional parentheses.  We can use the
brackets for the split.

Fixes #177

Fixes #193

Link fix to issue

Report progress on multiple files incrementally

For omitting optional parentheses, ignore delimiters of lower priorities

Consider `in`, `not in`, `is`, `is not` operators

Implement fluent interfaces

Fixes #67

Explain automatic parentheses management better

Fix multiline strings unnecessarily wrapped in optional parentheses

Fixes #215

Fix double colon (#216)

Consistent empty lines in the README

Always explode data structure literals

Fixes #152

Avoid treating ellipsis as a dot delimiter

Fix consecutive string literals not forcing optional parentheses

Don't allow indexing to trigger omitting optional parentheses

Fix overly optimistic removal of optional parentheses

The current behavior is explained with much detail in
`can_omit_invisible_parens`.

Don't explode a one-element collection ending with a comma.

18.5b0

Include stub files (*.pyi) (#222)

Fixes: https://github.com/ambv/black/issues/221
Signed-off-by: Christian Heimes <christian@python.org>
Remove grammar pickles from git (#225)

There is no need to keep the pickled grammar files in git. PR #203 will
move them into a user-specific cache directory any way.

See: https://github.com/ambv/black/issues/192
Signed-off-by: Christian Heimes <christian@python.org>
Include blib2to3 LICENSE file (#230)

See: https://github.com/ambv/black/issues/226
Signed-off-by: Christian Heimes <christian@python.org>
Store grammar pickle caches in CACHE_DIR

Fixes #192

Fixes #203

README updates (#235)

* Consistent titles in 'Sentence case'
* Add console Markdown formatting
* Fix macOS typos
* Fix Homebrew typo
Add navigation (#229)

Mention fix for pickle files

Fix invalid code in an omitted trailer on large expressions

Fixes #237

Sentence case (#242)

Fix optional parentheses being removed within `# fmt: off` sections

Fixes #224

Fix invalid code on stars in long from-imports being wrapped in parentheses

Fixes #234

Fix unstable formatting on trailers omitted from line splitting with comments

Fixes #238

tweak grammar in docs about fluent interfaces (#247)

...to make the sentence a bit easier to understand.
Add --pyi and --py36 flags (#249)

Fixes #244.
Update changelog for PR 249.

Reword --pyi and --py36 documentation

Remove remains of extra empty lines for flow control statements

Add instructions for running Black on save in Vim (#255)

Add isort args to README (#268)

Reword isort configuration, add --combine-as

Fix dangling file in documentation

Class new line between docstrings / vars / methods (#219)

Partially addresses #144
Clean up PEP 257 support

I documented the new behavior, added it to the change log, greatly expanded
tests, added support for inner defs and classes, and added Luka to ACKS.

Fixes #196

Mention fix for #196 in the README

Refactor --pyi and --py36 into FileMode

Change minor whitespace in "Usage"

18.5b1

Move setuptools and wheel to dev deps, upgrade them, too

Improve doc regarding PyCharm keyboard shortcut (#271)

Add --skip-string-normalization

Fixes #118

Specify the minimum click version (#284)

acks += Stavros; document fix, add to Pipfile

Added --include and --exclude cli options (#281)

These 2 options allow you to pass in regular expressions that determine
whether files/directories are included or excluded in the recursive file
search.

Fixes #270 
Sort default excludes, include the leading slash

Reorder command-line options

Make empty --include mean "anything goes", simplify `gen_python_files_in_dir`

Don't over-eagerly make a path absolute if only one passed

If a directory or more than one file is passed, Black nicely shows the relative
paths in output.  Before this change, it showed an absolute path if only
a single file was passed as an argument.  This fixes the inconsistency.

Skip symlink test if can't create one (#287)

don't run tests from /build

`python_version` => `language_version` (#296)

Noticed this in `pytest`'s config -- `python_version` isn't a thing :D
Add .pie from tests to MANIFEST.in

Introduce "project root" as a concept

This is required for regular expressions in `--include=` and `--exclude=` not
to catch false positives from directories outside of the project.

Revert "don't run tests from /build"

This reverts commit 1687892d63fdff7525bb50a0166db3c5214ce2de.

This is no longer necessary with the fix in the previous commit.

[trivial] Simplify stdin handling

[trivial] Simplify `mode` and `write_back` calculation in main()

Add `--verbose` and report excluded paths in it, too

Fixes #283

Fix missing leading slash due to `relative_to()` resolution

Reformat docs/conf.py, too.

Preserve line endings when formatting a file in place (#288)

Make sure --verbose trumps --quiet

This is so that users can have a --quiet alias in their environment and only
occasionally add --verbose if they are surprised by the result.

Make source handling use sets instead of lists

Also, sort cached file output to be (more) deterministic.

Always show summary of reformatting

Nits

Properly format unified diff

Previously we weren't using timestamps.

Consider stars in testlist_star_expr unpacking (because they are)

Fixes #297

Fix handling of empty files

Fix long trivial assignments being wrapped in unnecessary parentheses

Fixes #273

Fix unnecessary parentheses when a line contains multiline strings

Fixes #232

18.6b0

Fixes #289

Print report on stderr.\n\nFixes #299.

✨ 🍰 ✨ isn't appropriate when it fails, fixes #300 (#301)

18.6b1

acks += beterbe

correct email for Peter Bengtsson (#302)

Link to GitHub + HTTPS + typos (#303)

* Link to GitHub, update 3.6 minor version

* http -> https

* Fix typos

* The Black style for Black, the project, is italics

List the Python extension for VS Code as an editor integration (#308)

Change tests with stdin/out to exercise black.main (#307)

Don't put a space after `*` in `g = 1, *"x"` (#309)

Fixes #305.

vim: add "--skip-string-normalization" support (#310)

Since 18.6b0 was released, there has been a new option to skip string
normalization when Black is called, but it wasn't able to be specified
from within the vim plugin. This commit adds that functionality.

Tested with g:black_skip_string_normalization set to 0 (off) and 1 (on).
Update beta link in docs

Fix improper unmodified file caching when `-S` was used

This will also future-proof the cache to changes to FileMode.

Move test data to data

Support pyproject.toml

Fixes #65

Use `black .` now that we can

Trim TOC to fit in two lines again

It works better when dependencies are installed. Who knew?

Fix link

Preliminary work on Poetry integration

2018 is not the year of Unicode on your desktop

Don't crash the Vim plugin

Fixes #312

fix handling of empty triple quoted strings (#314)

Add `-h` as a shortcut for `--help` (#316)

Return early from comment placement calculation on lines without comments

Update README with missing Change Log entries

18.6b2

Add .toml from tests to MANIFEST.in (#325)

Needed for `test_piping_diff()`.
Fix string normalization sometimes producing invalid fstrings (#327)

Move profiling data out of tests/data

Make `is_complex_subscript()` ignore list literals

This fixes catastrophically quadratic behavior on long lists.

Make test_black.py work in profilers

Cache child sibling lookups

Removes catastrophically quadratic behavior on nodes with very many siblings.

Don't mark subtrees as changed that were already marked.

Add failing test data

Fix string normalization eating all backslashes above 3

Exclude profiling data when doing black . in this repo

Remove reference to deprecated Visual Studio Code extension (#343)

Ignore symbolic links pointing outside of the root directory (#339)

Fixes #338

Harmonise with other instances (#347)

Add code snippet for using black badge in .rst (#356)

Add blank line after constants in stub file (#360)

Fixes #340

Add pyls-black to README (#361)

Add travis badge and GitHub Fork banner to docs (#365)

Cache generated comments

Update README with missing fixes in Change Log

Support `# fmt: off/on` pairs within brackets

Fixes #329

Use the separate pass for `# fmt: off` on all code

This removes the hacky exception-based handling that didn't work across
statement boundaries.

Fixes #335

Move INDENT value to the postponed prefix

This makes blib2to3's tree output valid again (which was broken by the previous
fiddling with INDENT and DEDENT nodes).

Fixes #334

Stop Click from crashing Black on invalid environments

Fixes #277

Trivial nits

More tests for `# fmt: off`

Two more known limitations that I don't feel like solving now.  Probably very
low priority.

18.6b3

Don't freeze when multiple comments directly precede # fmt: off

Fixes #371

18.6b4

Suggest BufWritePre instead of BufWritePost for vi (#376)

closes #321
TravisCI: Test on production Python 3.7 and 3.8-dev (#393)

Improve get_future_imports implementation.

Closes #389.

add change log entry

pre-commit: use exclusion instead of ever-growing regex (#382)

update to mypy 0.620 and make tests pass again

Fixes #408

Look at actual parenthesis when generating ignored leafs.

Fixes #385

normalize numeric literals (#454)

Fixes #452

I ended up making a couple of other normalizations to numeric literals
too (lowercase everything, don't allow leading or trailing . in floats,
remove redundant + sign in exponent). I don't care too much about those,
so I'm happy to change the behavior there.

For reference, here is Python's grammar for numeric literals:
https://docs.python.org/3/reference/lexical_analysis.html#numeric-literals
write cache in --check mode (#453)

Fixes #448.

This diff makes us always write to the cache in normal mode, except
if the file is already in the cache, and it makes us write to the
cache in --check mode if the file is already well formatted.

I also fixed some related docstrings.

WriteBack.NO is now used only in tests.
Use atom-black plugin for Atom integration (#456)

Add playground link (#437)

vim: Restore cursor/window position after format (#433)

Without this the cursor jumps to the top of the window after formatting
occurs.
added instructions for PyCharm File Watcher setup (#418)

* added instructions for PyCharm File Watcher setup

With these steps, PyCharm will run black on every file save.

* Update README.md

Remove mappings from Vim plugin. (#417)

They clashed with standard mappings.  Simplest just to let users define
their own.

Fixes #415
not enforcing python3.6 for precommit hook (#430)

this should allow precommit hooks to be used with py37
Update README with missing change log, etc.

Simplify caching logic.

Make schedule_formatting logic less nested.

Put missing blank lines after return statements.

Nits around numeral normalization.

PyPI downloads badge

committers += jelle

Fix minor typos (#443)

autodetect Python 3.6 on the basis of underscores (#461)

Support parsing of async generators in non-async functions (#165)

This is a new syntax added in python3.7, so black can't verify that reformatting will not change the ast unless black itself is run with 3.7. We'll need to change the error message black gives in this case. @ambv any ideas?

Fixes #125.
fix misformatting of floats with leading zeros (#464)

wrap atoms in invisible parens to split adjacent strings (#463)

fix bracket match bug (#470)

* fix bracket match bug

* add missing test file

add changelog entry for #468

change some numeric behavior (#469)

add test case for preserving newlines from stdin

fix lint errors

ISSUE_TEMPLATE.md: Add mention of online formatter (#481)

People can try out https://black.now.sh/?version=master to test against master. That should make issue reporting easier.

See https://github.com/jpadilla/black-playground/issues/6#issuecomment-416088863. Thanks @jpadilla!
Change my email in the README (#483)

Would prefer my personal email here. I realise it's still in the git log but c'est la vie.
Update pypi.python.org URL to pypi.org (#488)

For details on the new PyPI, see the blog post:

https://pythoninsider.blogspot.ca/2018/04/new-pypi-launched-legacy-pypi-shutting.html
Include license file in the generated wheel package (#484)

The wheel package format supports including the license file. This is
done using the [metadata] section in the setup.cfg file. For additional
information on this feature, see:

https://wheel.readthedocs.io/en/stable/index.html#including-the-license-in-the-generated-wheel-file

Helps project comply with its own license:

> The above copyright notice and this permission notice shall be
> included in all copies or substantial portions of the Software.
Add build & dist directories to .gitignore (#487)

Generated when running the command "python3 setup.py bdist_wheel".
Prefer https:// links where available (#485)

Add trove classifier for Python 3.7 support (#486)

Testing added in 3bdd42389128bbbe8b64a8e050563f09bff99979.
Make sure `async for` is not broken up to separate lines (#503)

Fixes #372.
Update atom plugin link to point to the python-black plugin (#505)

fix unstable formatting when unpacking big tuples (#514)

* fix unstable formatting when unpacking big tuples

* add changelog entry

blackd: a HTTP server for blackening (#460)

Move things around in change log for the latest version to sort in rough notability order

Fix documentation build

Update Poetry section in pyproject.toml (#490)

Improve Poetry support

Uppercase digits in hex literals (#530)

Add .nox directories to default exclude (#525)

[Nox](https://nox.readthedocs.io/) is similar to Tox. It creates a .nox directory that contains virtualenv for testing with different Python versions.
Add underscores to numeric literals with more than six digits (#529)

Add trailing comma when a single import doesn't fit on a line. (#504)

Fixes #250.
add blackd ignore pyproject (#536)

Refactor left_hand_split and right_hand_split to deduplicate line building logic

Add trailing comma for single `as` imports, too

Move should_explode handling to bracket_split_build_line

Make CHANGELOG more accurate

Fix mangling pweave and Spyder IDE special comments

Fixes #532.

Deploy linux binary (#362) (#410)

Remove whitespace at the beginning of the file

Fixes #399

Deploy windows binary (#422)

v18.9b0

Require attrs >= 18.1.0 to work around ctypes failure in Vim

Fixes #116, #539

add --skip-numeric-underscore-normalization in readme (#537)

Explicit # fmt: on/off indentation level (#554)

Link to Bugbear's documentation (#577)

use blackrelease github user for uploading release artifacts

Typo (#561)

delete unused code (#588)

patch main to ensure click_patch() gets called (#572)

set entry to black (#553)

Update isort config to use_parentheses instead of combine_as_imports (#547)

The `combine_as_imports=True` modifies isort style as a side-effect and was not the intended purpose of the suggested change in #250. The problem was that isort was actually replacing the parens with backslash and using `combine_as_imports=True` happened to also produce the same result.

The actual setting should be `use_parentheses` as this tells isort to use parenthesis for line continuation instead of \ for lines over the allotted line length limit and matches precisely what black is outputting.
remove unused variable (#604)

Fix two types to be Optional (#607)

Improves performance on large commented logical lines (#606)

Fixes #509
Refactor Travis (#614)

Fixes #305 

- Run separate jobs for mypy, self-formatting, flake8, and test runs.
- Don't run flake8 in 3.8 because it is broken (and we can't really expect flake8 to always keep up with 3.8 development).
- Fix unused variable in test

Add url to pep 257 in readme (#615)

Reflect renaming of IPython notebook to Jupyter (#616)

Silence expected stderr (#621)

* Silence expected stderr output during test

* Change based on PR comment

Add .eggs to default exclusions (#629)

Add CORS support to blackd (#627)

See issue #622. Use aiohttp-cors to allow cross-origin requests to blackd,
and add a dependency on it to the pipfile.

Fix multiprocessing support for Windows binary (#632)

* Fix multiprocessing support for Windows binary

The black and blackd binaries generated for Windows builds would fail on
reformatting multiple files due to a Windows-specific
multiprocessing issue. Fix by calling freeze_support() as
described in Python docs.

Improve an error message when failed to load pyproject.toml (#653)

README.md: fix mailto link (#660)

Add support for special comments in multiline functions (#642)

delete some dead code (#669)

dead code detected via [dead](https://github.com/asottile/dead)

- **`KEYWORDS`**: introduced (unreferenced) in e74117f172e29e8a980e2c9de929ad50d3769150
- **`FLOW_CONTROL`**: last referenced in e9a940d69e789ce8caf1f3c1ded786dc102df2fd

"clean" command:

```
dead --exclude '^(tests/data/|docs/conf.py|blib2to3/)' | grep -Ev '^(visit_.*|show|_stop_signal|lib2to3_unparse) '
```
Turn off pre-commit's automatic parallelization for black (#675)

black internally uses multiprocessing for speed.  In pre-commit 1.13.0 this is automated by the framework itself however if both pre-commit and black are forking processes this is slower and hits race-conditions in `black`.
Atomically write cache files (#674)

chore: Fix noqa comment (#684)

Omitting the colon makes Flake8 ignore all errors, rather than the specific code.
Fix location of expression.diff in the change notification message (#670)

Fix indent calculation with tabs when computing prefixes (#595)

Closes #262
Format pyi files correctly (#599)

Update readthedocs.yml (#611)

I'm pretty sure the name shouldn't be 'jupyterhub'
show how to exclude individual files in the exclude example (#663)

* show how to exclude individual files in the exclude example

* include comments in the regex

Properly close the code block in README (#695)

'sudo: required' no longer required https://blog.travis-ci.com/2018-11-19-required-linux-infrastructure-migration (#694)

Add `--target-version` option to allow users to choose targeted Python versions (#618)

Remove numeric underscore normalization (#696)

Add PyCharm setup step (#680)

add missing aiohttp dep (#699)

add missing aiohttp dep

Also mark 3.8 as allowed to fail for now; it will fail due to an aiohttp bug.

Fixes #690

Improve examples to use 88 chars line length (#677) (#714)

The examples were wrapping at less than 88 characters, which is not the
default for black.
Fix example with well formated code (add missing comma) (#720)

 split long del statements into multiple lines (#698)

Fixes #693

remove --py36 (#724)

Fixes #703.

Put cursor in last line if old position is invalid (#641)

remove Python implementation-specific versions (#736)

Add pip-wheel-metadata/ to ignores

Update Pipfile environment

Changes default logger used by blib2to3 Driver (#732)

... to stop it from spamming the log when black is used as a library in another
    python application.

When used indirectly by black the logger initiated in `driver.py` will emit
thousands of debug messages making the debug level of the root logger virtually
useless. By getting a named logger instead the verbosity of logging from this
module can easily be controlled by setting its log level.

Fixes #715

Simplify the #606 patch

Thanks for the original patch to solve #509, @hauntsaninja.

Updates to the change log

Fix PendingDeprecationWarning: Task.all_tasks() is deprecated, use asyncio.all_tasks() instead (#741)

Fix PyCharm instructions in README (#701)

Without this change, PyCharm won't refresh the file in the editor after Black runs.
Enhance the type comment patch

Mention fix for #632 in the change log

Update README.md - Pycharm instructions not working for files path containing white spaces (#659)

Indicate that PyCharm instructions also work with IntelliJ (#681)

* Indicate that PyCharm instructions also work with IntelliJ

* Update README.md

Mention atomic cache creation in the change log

Mention tab comment fixes, extend tests

Add back --py36 as a deprecated option (#750)

This partially reverts commit 21ab37a5d92c866a289320cba7c4689df70b3342.
v19.3b0

Fix print() function on Python 2 (#754)

Fixes #752

fix incorrect call (#762)

add change log entry (#764)

Use new github token for appveyor release

fix appveyor deploy section

redo grammar selection, add test (#765)

fix vim plugin for 19.3b0 (#755) (#766)

Terget version option kebab-style (#770)

Split the TRAILING_COMMA feature (#763)

minor: remove wrong comment in .flake8 (#788)

This is there since the initial commit, which did not have a setup.cfg.
Fix B011 (#820)

Do not call assert False since python -O removes these calls. Instead callers should raise AssertionError(). 
ambv/black -> python/black (#819)

Wrap `loop.run_in_executor` up in `asyncio.ensure_future` for reliable cross-platform berhavior. (#679)

Closes #494

Task completion should also remove the task from `pending`.

Only replicates on some platforms. (eg. Can replicate on Python 3.7+, with either Windows or whatever default Linux distro Travis uses.)

fix handling of comments in from imports (#829)

Fixes #671
add to CHANGELOG

Update calver version number (#835)

If released this month, it will be 19.5b0.
Remove unnecessary parens around yield (#834)

Add parentheses around tuple unpack assignment (#832)

Fixes #656
add to changelog

Remove deprecated license_file from setup.cfg (#825)

Starting with wheel 0.32.0 (2018-09-29), the "license_file" option is
deprecated.

https://wheel.readthedocs.io/en/stable/news.html

The wheel will continue to include LICENSE, it is now included
automatically:

https://wheel.readthedocs.io/en/stable/user_guide.html#including-license-files-in-the-generated-wheel-file
Add `black -c "code"` (#761)

Describe how to add black to Wing IDE (#758)

don't run more than 61 workers on Windows (#838)

Use g:pymode_python-defined interpreter if defined and exists, otherwise use existing defaults (#666)

This is helpful when using custom-compiled interpreters, or alternative
Python interpreters in non-standard locations
humility -= 1

Mention Elpy

Fixes #689

Minor README updates (#842)

* Header in sentence case, for consistency

* Black in italics

Avoid unstable formatting when comment follows escaped newline. (#839). Fixes #767.

Make --safe work for Python2.7 syntax, by using typed_ast for safe validation (#840)

Add PyCon talk link to README (#844)

Use  to handle legacy async/await handling in assert_equivalent

Remove spurious prints

Mention fix for backslashes before standalone comments

acks += revfried

Add support for always tokenizing async/await as keywords

Fixes #593

I looked into this bug with @ambv and @carljm, and we reached the
conclusion was that it's not possible for the tokenizer to determine if
async/await is a keyword inside all possible generators without breaking
the grammar for older versions of Python.

Instead, we introduce a new tokenizer mode for Python 3.7+ that will
cause all async/await instances to get parsed as a reserved keyword,
which should fix async/await inside generators.

Move tokenizer config onto grammar, rename flag

Based on the feedback in
https://github.com/python/black/pull/845#issuecomment-490622711

- Remove TokenizerConfig, and add a field to Grammar instead.
- Pass the Grammar to the tokenizer.
- Rename `ASYNC_IS_RESERVED_KEYWORD` to `ASYNC_KEYWORDS` and
  `ASYNC_IS_VALID_IDENTIFIER` to `ASYNC_IDENTIFIERS`.

The test files that judge it:

tests/data/async_as_identifier.py
tests/data/bracketmatch.py
tests/data/cantfit.py
tests/data/class_blank_parentheses.py
tests/data/class_methods_new_line.py
tests/data/comment_after_escaped_newline.py
tests/data/comments.py
tests/data/comments2.py
tests/data/comments3.py
tests/data/comments4.py
tests/data/comments5.py
tests/data/comments6.py
tests/data/comments7.py
tests/data/composition.py
tests/data/debug_visitor.out
tests/data/debug_visitor.py
tests/data/empty_lines.py
tests/data/empty_pyproject.toml
tests/data/expression.diff
tests/data/expression.py
tests/data/fmtonoff.py
tests/data/fmtonoff2.py
tests/data/force_py36.py
tests/data/force_pyi.py
tests/data/fstring.py
tests/data/function.py
tests/data/function2.py
tests/data/import_spacing.py
tests/data/include_exclude_tests/b/.definitely_exclude/a.pie
tests/data/include_exclude_tests/b/.definitely_exclude/a.py
tests/data/include_exclude_tests/b/.definitely_exclude/a.pyi
tests/data/include_exclude_tests/b/dont_exclude/a.pie
tests/data/include_exclude_tests/b/dont_exclude/a.py
tests/data/include_exclude_tests/b/dont_exclude/a.pyi
tests/data/include_exclude_tests/b/exclude/a.pie
tests/data/include_exclude_tests/b/exclude/a.py
tests/data/include_exclude_tests/b/exclude/a.pyi
tests/data/numeric_literals.py
tests/data/numeric_literals_py2.py
tests/data/numeric_literals_skip_underscores.py
tests/data/python2.py
tests/data/python2_print_function.py
tests/data/python2_unicode_literals.py
tests/data/python37.py
tests/data/slices.py
tests/data/string_prefixes.py
tests/data/string_quotes.py
tests/data/stub.pyi
tests/data/tupleassign.py
tests/empty.toml
tests/test_black.py
