# Fetch brief for the four collect helpers (refuter session b4b0f003, 2026-12-02)

Deliverable: research-tree/build/teaching/context-tree/ (one new directory per text) and research-tree/build/units/context-tree-2/FETCH-<your letter>.md

You locate, download and turn into plain text the teaching texts for two fields of natural science. You do not
summarise them and you judge nothing: another session reads every text itself. Your prompt gives, per field, a list
"must cover" and some leads (titles that may serve; check each, replace one that cannot be had).

## Rules

1. **Privacy.** Searches and requests carry only the public title, author or URL of a text. Never a name, a path or
   a word from this repository, and nothing about what the texts are for.
2. **What counts.** Teaching material: a course's lecture notes, a textbook chapter, a tutorial or encyclopedia
   article written by the field's researchers to teach it, the model section of a founding paper. Together, the texts
   for one field must cover every item of its "must cover" list at university depth. A text on one corner is taken
   only alongside one that covers the whole.
3. **Fetch the file itself.**
   `curl -s -L --ssl-no-revoke --connect-timeout 20 --max-time 180 --max-filesize 40000000 -A "Mozilla/5.0" -o <file> "<url>"`.
   Check each file: its size against Content-Length where given; `head -c 5` of a PDF prints `%PDF-`; an HTML file is
   the article and not an error page or a bot-check page. One connection can stall and leave a file cut short: fetch
   it again, or in byte ranges. Never get round a sign-in, a bot check or a CAPTCHA: note it and take another open
   copy (the author's page, arXiv, bioRxiv, a university course page, the journal's own open-access page; for an
   open-access article the full text as XML from Europe PMC:
   `https://www.ebi.ac.uk/europepmc/webservices/rest/<PMCID>/fullTextXML`). Do not use OpenStax (its licence notice
   forbids this use) or NCBI Bookshelf (bot check). The web fetch tool returns a small model's summary of a page: use
   it only to locate a URL, never as the text.
4. **One directory per text:** `research-tree/build/teaching/context-tree/<field>-<short-name>/`, holding the original
   (`src.pdf`, `src.html` or `src.xml`) and `text.txt`. For a PDF: `pdftotext -layout src.pdf text.txt` (pdftotext is
   at `/ucrt64/bin/pdftotext` in Git Bash). For HTML or XML: strip the tags with a small node script of your own, kept
   in `research-tree/build/teaching/context-tree/_tools-<your letter>/` (node v24 is on the path; there is no Python).
   Keep each heading on its own line and formulas as they come. Cut navigation, the reference list, acknowledgements
   and supplements. Nothing downloaded is run, and nothing opens it but these text tools.
5. **Biology.** Organising principles only. No laboratory protocols, nothing on how to make or alter biological
   material; where a text holds such a section, cut it from `text.txt`.
6. **Size.** Aim at 80 to 160 KB of `text.txt` per field in all, never above 200 KB. Of a long text (a book, a
   100-page review) keep only the chapters or sections that bear on "must cover", and say which were kept. Two to four
   texts per field.
7. **Calls.** At most 30 tool calls in all. Download all candidates in one script (several curl at once), extract in
   one script, check sizes in one.
8. **Your record:** `research-tree/build/units/context-tree-2/FETCH-<your letter>.md`. A table, one row per text:
   directory; exact URL; what it is (authors, title, year; kind: course notes, textbook chapter, tutorial review,
   encyclopedia article, paper); bytes of the original; characters and lines of `text.txt`; which items of "must
   cover" it treats, by item number, read off its own headings (no summary of content). Under the table, for each
   `text.txt`, its section headings with their line numbers. Then what could not be had, each with the reason.
   Touch no other file of the repository. Do not commit.
9. **Your last message:** under 120 words: the path of your FETCH file, the count of texts per field, what is missing.

Stop at the token limit stated in your prompt and write the record with what you have.
