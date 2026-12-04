#!/usr/bin/env bash
# lookup.sh: find library records without Node, Python or jq. Run it with Bash (Git Bash on this PC).
#   lookup.sh <id>            for example r57-0103, or only 0103: prints  id | kind | status | claim
#                             A word shaped like an id that matches no id (2698, C-006, gpt-5) is searched as a word.
#   lookup.sh <word> [word..] every current record whose claim or handles hold all the words (any case, any order).
#                             A quoted phrase counts as one word. Hyphen, underscore, plus and space are the same
#                             on both sides: first-page, "first page" and first+page are one word, "B+ tree" and
#                             b-tree too. If no record holds them all, the records that hold any one of them are
#                             printed instead (the most words first), and the first line says so.
#   lookup.sh -f <id or words>  the whole line of each record (every field, as stored)
#   lookup.sh -a <words>      match in every field of the line (evidence paths, quotes, notes), not claim and handles
#   lookup.sh -n <N> <words>  show at most N records of the top session, 5 records read from documents and 8 documents
#                             (N defaults to 15; the other two limits are the smaller of N and their own);
#                             -n 0 shows everything
#   lookup.sh --refresh ...   rebuild the document catalogue now (it is rebuilt when older than 5 minutes)
# "Current" means not named in the "supersedes" field of another record.
# Output order: a line of counts, then the records of the top session and its child sessions, then the records read
# from documents (each marked "[read from a document]": the prefixes are listed in library/reader-prefixes.txt;
# read the place one cites before a decision rests on it), then documents. A group cut by the limit ends with a line
# saying how many more there are. Within a group the order is: words held (more first); then words found as whole
# words, not inside another word (more first); then words found in the handles; then rulings before other kinds;
# then the newest date.
# An open task that a current record names in its "closes" field is marked "[CLOSED by <id>]".
# Documents: work documents (markdown files of this repository) are not records. A catalogue of them, built by
# tools/doc-catalogue.mjs into .harness/library-catalogue.tsv, is searched with the same words after the records.
# Each is printed as  document, not a record | date | path | heading . Records are the knowledge; a document is
# only the place to look, and a decision does not rest on a document's own claim without reading it.
# A claim is printed whole; pipe to  cut -c1-300  for a shorter view.

lib="$(cd "$(dirname "$0")" && pwd)"
root="$(dirname "$lib")"
dir="$lib/journal"
files=$(find "$dir" -name '*.jsonl' | sort)
[ -n "$files" ] || { echo "no journal files under $dir" >&2; exit 2; }

full=0; anyfield=0; limit=15; refresh=0
while [ $# -gt 0 ]; do
  case "$1" in
    -f) full=1; shift ;;
    -a) anyfield=1; shift ;;
    -n) case "${2:-}" in ''|*[!0-9]*) echo "usage: lookup.sh -n <number> <id or words>" >&2; exit 2 ;; esac
        limit="$2"; shift 2 ;;
    --refresh) refresh=1; shift ;;
    --) shift; break ;;
    *) break ;;
  esac
done
[ -n "$1" ] || { echo "usage: lookup.sh [-f] [-a] [-n N] <id or words>" >&2; exit 2; }
q="$*"

# Four columns from each record line. The claim ends at the first quote that is not escaped.
cols() {
  sed -E 's/^\{"id":"([^"]*)","kind":"([^"]*)"(,"status":"([^"]*)")?,"claim":"(([^"\\]|\\.)*)".*/\1 | \2 | \4 | \5/' |
    sed -E 's/\\"/"/g; s/\\\\/\\/g'
}

# Ids named as superseded anywhere in the journal.
superseded=$(cat $files | grep -o '"supersedes":\[[^]]*\]' | grep -oE '[A-Za-z0-9]+-[0-9]+' | sort -u)

# Ids of open tasks closed by a current record: its "closes" field, a list of ids. One " id=closer" per pair.
closed=$(cat $files | grep '"closes":\[' | awk -v sup=" $(printf '%s' "$superseded" | tr '\n' ' ') " '
  { rest = substr($0, 8); q = index(rest, "\""); id = substr(rest, 1, q - 1)
    if (index(sup, " " id " ")) next
    if (!match($0, /"closes":\[[^]]*\]/)) next
    s = substr($0, RSTART, RLENGTH)
    while (match(s, /[A-Za-z0-9]+-[0-9]+/)) { printf " %s=%s", substr(s, RSTART, RLENGTH), id; s = substr(s, RSTART + RLENGTH) } }
  END { printf " " }')

# Records written by a reader from a document: the patterns of library/reader-prefixes.txt, one list for every tool.
reader_re=""
if [ -f "$lib/reader-prefixes.txt" ]; then
  reader_re=$(sed -E 's/\r$//; s/^[[:space:]]+//; s/[[:space:]]+$//' "$lib/reader-prefixes.txt" | grep -v '^#' | grep -v '^$' | paste -sd'|' -)
  [ -n "$reader_re" ] && reader_re="^($reader_re)-"
else
  echo "note: library/reader-prefixes.txt is missing, so records read from documents are not marked" >&2
fi

mark_reader="[read from a document] "

# An id: <prefix>-<digits> (four or more digits for the new numbering, four for the old), or only the digits.
# When no record has that id the word is searched as a word below.
if [ $# -eq 1 ] && echo "$q" | grep -qE '^([A-Za-z0-9]+-)?[0-9]+$'; then
  case "$q" in *-*) pat="\"id\":\"$q\"" ;; *) pat="\"id\":\"[A-Za-z0-9]*-$q\"" ;; esac
  hits=$(cat $files | grep -E "$pat")
  if [ -n "$hits" ]; then
    if [ $full -eq 1 ]; then printf '%s\n' "$hits"; exit 0; fi
    # Superseded records are still shown, with a mark.
    printf '%s\n' "$hits" | while IFS= read -r line; do
      id=$(printf '%s\n' "$line" | sed -E 's/^\{"id":"([^"]*)".*/\1/')
      mark=""
      printf '%s\n' "$superseded" | grep -qx "$id" && mark=" [SUPERSEDED]"
      pre=""
      [ -n "$reader_re" ] && printf '%s\n' "$id" | grep -qE "$reader_re" && pre="$mark_reader"
      case "$line" in *'"kind":"open"'*)
        case "$closed" in *" $id="*) c="${closed#* $id=}"; pre="[CLOSED by ${c%% *}] $pre" ;; esac ;;
      esac
      printf '%s\n' "$line" | cols | sed -E "s/^(([^|]*\\| ){3})/\\1$pre/" | sed "s/\$/$mark/"
    done
    exit 0
  fi
fi

# ---- Words. Each stage writes lines  group, words held, rank, date, order, text  (tab separated):
# group 0 top-session records, 1 records read from documents, 2 documents, 9 a count of superseded records that matched.
cat_file="${LIBRARY_CATALOGUE:-$root/.harness/library-catalogue.tsv}"
builder="$root/tools/doc-catalogue.mjs"
if [ -f "$builder" ] && command -v node >/dev/null 2>&1; then
  if [ ! -f "$cat_file" ] || [ $refresh -eq 1 ] || [ -n "$(find "$cat_file" -mmin +5 2>/dev/null)" ]; then
    node "$builder" --quiet --out "$cat_file" >/dev/null 2>&1
  fi
fi

read -r -d '' COMMON_AWK <<'EOF'
# Spelling folded: lower case, a run of hyphens, underscores, plus signs and blanks is one space, ends trimmed.
function fold(s) {
  s = tolower(s); gsub(/[-_+ \t]+/, " ", s); sub(/^ /, "", s); sub(/ $/, "", s)
  return s
}
# 1 when w stands in text as a whole word or phrase: no letter or digit just before it or just after it.
function wholeword(text, w,   p, off, len, b, a) {
  len = length(w); off = 0
  while ((p = index(substr(text, off + 1), w)) > 0) {
    p += off
    b = (p == 1) ? " " : substr(text, p - 1, 1)
    a = substr(text, p + len, 1)
    if (b !~ /[a-z0-9]/ && a !~ /[a-z0-9]/) return 1
    off = p
  }
  return 0
}
# The words of the query, folded; an empty one (only separators) is dropped. Returns how many are left.
# F[i] is the longest piece of word i that holds no separator: any text that holds the word holds the piece in its
# raw, lower-cased form too, so the piece rules a line out cheaply before the line is folded (empty: no such test).
function load_words(   n, i, k, T, m, P, j, best) {
  n = split(ENVIRON["LK_WORDS"], T, "\n"); k = 0
  for (i = 1; i <= n; i++) {
    T[i] = fold(T[i])
    if (T[i] == "") continue
    W[++k] = T[i]
    m = split(T[i], P, " "); best = ""
    for (j = 1; j <= m; j++) if (length(P[j]) > length(best)) best = P[j]
    F[k] = (best ~ /[\\"]/) ? "" : best
  }
  return k
}
# 1 when the raw line may hold one of the words (a cheap necessary test).
function maybe(raw, nw,   i) {
  raw = tolower(raw)
  for (i = 1; i <= nw; i++) if (F[i] == "" || index(raw, F[i])) return 1
  return 0
}
EOF

read -r -d '' REC_AWK <<'EOF'
# One line per record that holds at least one word; the text is the printed form, or the whole line with LK_FULL=1.
function unesc(s,   out, i, c, n) {
  if (index(s, "\\") == 0) return s
  out = ""; n = length(s)
  for (i = 1; i <= n; i++) {
    c = substr(s, i, 1)
    if (c == "\\" && i < n) { i++; c = substr(s, i, 1); if (c == "n" || c == "t") c = " "; else if (c == "u") c = "\\u" }
    out = out c
  }
  return out
}
BEGIN {
  nw = load_words()
  whole = ENVIRON["LK_ALL"] == "1"; fullout = ENVIRON["LK_FULL"] == "1"
  sup = ENVIRON["LK_SUP"]; clo = ENVIRON["LK_CLOSED"]; rd = ENVIRON["LK_READER"]; TAB = "\t"; sh = 0
}
{
  line = $0
  if (substr(line, 1, 7) != "{\"id\":\"") next
  if (!maybe(line, nw)) next
  rest = substr(line, 8); q = index(rest, "\""); id = substr(rest, 1, q - 1)
  after = substr(rest, q)
  kind = ""; status = ""; claim = ""
  if (match(after, /^","kind":"[^"]*"/)) {
    kind = substr(after, 11, RLENGTH - 11); after = substr(after, RLENGTH + 1)
    if (match(after, /^,"status":"[^"]*"/)) { status = substr(after, 12, RLENGTH - 12); after = substr(after, RLENGTH + 1) }
    if (match(after, /^,"claim":"([^"\\]|\\.)*"/)) claim = unesc(substr(after, 11, RLENGTH - 11))
  }
  if (claim == "") claim = unesc(line)                       # a line of another shape is searched and shown whole
  hnd = ""
  if (match(line, /"handles":\[[^]]*\]/)) hnd = unesc(substr(line, RSTART + 10, RLENGTH - 10))
  if (whole) text = fold(unesc(line))
  else text = fold(claim " " hnd)
  htxt = fold(hnd)
  hit = 0; ww = 0; wh = 0
  for (i = 1; i <= nw; i++) {
    if (!index(text, W[i])) continue
    hit++
    if (wholeword(text, W[i])) { ww++; if (wholeword(htxt, W[i])) wh++ }
  }
  if (hit == 0) next
  if (index(sup, " " id " ")) { sh++; next }
  date = "0000-00-00"
  if (match(line, /"date":"[0-9-]*"/)) date = substr(line, RSTART + 8, RLENGTH - 9)
  g = (rd != "" && id ~ rd) ? 1 : 0
  rank = ww * 10000 + wh * 100 + (kind == "ruling" ? 1 : 0)
  mark = ""
  if (g == 1) mark = "[read from a document] "
  if (kind == "open" && (p = index(clo, " " id "=")) > 0) {
    c = substr(clo, p + length(id) + 2); c = substr(c, 1, index(c, " ") - 1)
    mark = "[CLOSED by " c "] " mark
  }
  print g TAB hit TAB rank TAB date TAB NR TAB (fullout ? line : id " | " kind " | " status " | " mark claim)
}
END { if (sh > 0) print 9 TAB 0 TAB 0 TAB 0 TAB 0 TAB "SUPERSEDED_HITS " sh }
EOF

read -r -d '' DOC_AWK <<'EOF'
# One line per catalogue document that holds at least one word. Rank: words found as whole words in the path or
# heading (twice each) and in the file's own name (a stream's file is named for it), plus one for a state or entry file;
# a word found only inside another word ranks far below; the full text also holds the opening lines.
BEGIN {
  FS = "\t"; TAB = "\t"
  nw = load_words()
  fullout = ENVIRON["LK_FULL"] == "1"
}
/^#/ { next }
{
  if (!maybe($0, nw)) next
  path = $1; ptxt = path; gsub(/[-_.\/]+/, " ", ptxt)
  title = fold(path " " ptxt " " $4)
  text = fold(title " " $5)
  base = tolower(path); sub(/^.*\//, "", base); sub(/\.md$/, "", base); gsub(/\./, " ", base); base = fold(base)
  hit = 0; tlw = 0; bnw = 0; tli = 0; bni = 0
  for (i = 1; i <= nw; i++) {
    if (index(text, W[i])) hit++
    if (index(title, W[i])) { if (wholeword(title, W[i])) tlw++; else tli++ }
    if (index(base, W[i])) { if (wholeword(base, W[i])) bnw++; else bni++ }
  }
  if (hit == 0) next
  rank = (tlw * 2 + bnw) * 100 + (tli * 2 + bni) + (($3 == "state" || $3 == "entry") ? 1 : 0)
  out = "document, not a record | " $2 " | " path " | " $4
  if (fullout) out = out " | " $3 " | " $5
  print 2 TAB hit TAB rank TAB $2 TAB NR TAB out
}
EOF

read -r -d '' FMT_AWK <<'EOF'
# Reads the stages' lines, sorted; keeps the lines that hold all the words if any line of that source does
# (records and documents decide separately); prints the counts, the best within each group, the "more" lines.
BEGIN {
  FS = "\t"
  nw = load_words(); lim = ENVIRON["LK_N"] + 0; Q = ENVIRON["LK_Q"]
  cap[0] = lim; cap[1] = (lim > 0 && lim < 5) ? lim : (lim > 0 ? 5 : 0); cap[2] = (lim > 0 && lim < 8) ? lim : (lim > 0 ? 8 : 0)
  sh = 0; n = 0
}
{
  if ($1 == 9) { split($6, a, " "); sh = a[2]; next }
  n++; g[n] = $1 + 0; h[n] = $2 + 0
  t = $0; sub(/^[^\t]*\t[^\t]*\t[^\t]*\t[^\t]*\t[^\t]*\t/, "", t); tx[n] = t
  s = (g[n] == 2) ? 1 : 0
  if (h[n] > mx[s]) mx[s] = h[n]
}
END {
  for (s = 0; s <= 1; s++) allw[s] = (mx[s] == nw)
  for (i = 1; i <= n; i++) {
    s = (g[i] == 2) ? 1 : 0
    if (allw[s] && h[i] != nw) continue
    c[g[i]]++
    if (cap[g[i]] == 0 || c[g[i]] <= cap[g[i]]) { body[g[i]] = body[g[i]] tx[i] "\n"; shown[g[i]]++ }
  }
  if (c[0] + c[1] + c[2] == 0) {
    if (sh > 0) print "not recorded: only superseded records hold \"" Q "\""
    else print "not recorded: no record holds \"" Q "\""
    exit 1
  }
  for (k = 0; k <= 2; k++) { c[k] += 0; shown[k] += 0 }
  head = "# " c[0] " current records of the top session and its child sessions, then " c[1] " records read from documents (marked), then " c[2] " documents (not records); best first; "
  if (c[0] + c[1] == 0) head = head "no record holds all of: " Q
  else if (allw[0]) head = head "holding all of: " Q
  else head = head "holding ANY ONE of: " Q " (no record holds them all)"
  if (c[2] > 0 && !allw[1]) head = head "; documents hold ANY ONE of them (none holds them all)"
  if (cap[0] > 0 && (c[0] > shown[0] || c[1] > shown[1] || c[2] > shown[2])) head = head "; shown " shown[0] "+" shown[1] "+" shown[2] " (-n 0 shows all)"
  out = head
  if (c[0] + c[1] == 0) out = "not recorded: no record holds \"" Q "\"; the documents below are not records" "\n" out
  split("current records of the top session and its child sessions|records read from documents|documents", nm, "|")
  for (k = 0; k <= 2; k++) {
    if (shown[k] > 0) { b = body[k]; sub(/\n$/, "", b); out = out "\n" b }
    if (c[k] > shown[k] && cap[k] > 0) out = out "\n... " (c[k] - shown[k]) " more " nm[k + 1] " not shown (narrow the words, or give -n 0)"
  }
  print out
  if (c[0] + c[1] == 0) exit 1
}
EOF

export LK_WORDS="$(printf '%s\n' "$@")" LK_ALL=$anyfield LK_FULL=$full LK_SUP=" $(printf '%s' "$superseded" | tr '\n' ' ') " LK_CLOSED="$closed" LK_READER="$reader_re" LK_N=$limit LK_Q="$q"

recs=$(awk "$COMMON_AWK
$REC_AWK" $files)
docs=""; docnote=""
if [ -f "$cat_file" ]; then docs=$(awk "$COMMON_AWK
$DOC_AWK" "$cat_file")
else docnote="# documents not searched: no catalogue (node tools/doc-catalogue.mjs builds it)"; fi

out=$(printf '%s\n%s\n' "$recs" "$docs" | grep -v '^$' | sort -t "$(printf '\t')" -k1,1n -k2,2nr -k3,3nr -k4,4r -k5,5nr | awk "$COMMON_AWK
$FMT_AWK")
rc=$?
[ -n "$docnote" ] && out="$out"$'\n'"$docnote"
# One write, so a closed pipe (for example "| head") ends the script quietly.
printf '%s\n' "$out" 2>/dev/null
exit $rc
