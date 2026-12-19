"""The language pack hands out parsers offline (spec M14, mb-GRAM). Run in d2-embed-gpu:5 with --network none: any
download attempt would raise DownloadError, so a pass means none was needed. The parsers' cache is the image's
(TREE_SITTER_LANGUAGE_PACK_CACHE_DIR); with it absent these tests fail (shown once in the unit notes)."""
import pytest
import tree_sitter_language_pack as tslp

# One short, valid file per language (valid by the language's own grammar, worked by hand).
SNIPPETS = {
    "python": "def f(x):\n    return x + 1\n",
    "javascript": "function f(x) { return x + 1; }\n",
    "typescript": "function f(x: number): number { return x + 1; }\n",
    "tsx": "const A = (p: {x: number}) => <div>{p.x}</div>;\n",
    "go": "package main\nfunc f(x int) int { return x + 1 }\n",
    "rust": "fn f(x: i32) -> i32 { x + 1 }\n",
    "java": "class A { int f(int x) { return x + 1; } }\n",
    "c": "int f(int x) { return x + 1; }\n",
    "cpp": "int f(int x) { return x + 1; }\nclass A { public: int g(); };\n",
    "c_sharp": "class A { int F(int x) { return x + 1; } }\n",
    "ruby": "def f(x)\n  x + 1\nend\n",
    "php": "<?php\nfunction f($x) { return $x + 1; }\n",
    "kotlin": "fun f(x: Int): Int { return x + 1 }\n",
    "swift": "func f(_ x: Int) -> Int { return x + 1 }\n",
}


def test_cache_has_every_manifest_language():
    assert len(tslp.manifest_languages()) == 371
    assert len(tslp.downloaded_languages()) >= 371


@pytest.mark.parametrize("lang", sorted(SNIPPETS))
def test_short_file_parses_without_error(lang):
    root = tslp.get_parser(lang).parse(SNIPPETS[lang].encode()).root_node
    assert root.type != "ERROR"
    assert not root.has_error, root


# Found by running it: 370 of 371 load. norg needs GLIBCXX_3.4.32; the image's libstdc++ is older (ldd in the unit notes).
# Whether to upgrade the system library is not this unit's call (no install): handed back. The test pins the known gap
# exactly, so a second failing language, or norg starting to load, fails it.
KNOWN_UNLOADABLE = {"norg"}


def test_every_manifest_language_hands_out_a_parser():
    bad = {}
    for name in tslp.manifest_languages():
        try:
            tslp.get_parser(name)
        except Exception as e:  # collected, then asserted: one list of every failure
            bad[name] = f"{type(e).__name__}: {str(e)[:80]}"
    assert set(bad) == KNOWN_UNLOADABLE, bad


def test_broken_file_gives_an_error_node_so_the_check_can_fail():
    # A parser that accepts anything would make the tests above empty: a broken Python file must show an error.
    root = tslp.get_parser("python").parse(b"def (:\n  )))\n").root_node
    assert root.has_error
