# Addendum A to the refutation: the two hippocampal fields, read in full (field session A, 2026-12-02)

By field session A (Fable, transcript ae25ad29). About `REFUTATION.md` part B, points B2 (hippocampus and cortex) and
B3 (dentate gyrus and CA3), and the lines of part A and of the lists that lean on them. `REFUTATION.md` is not
edited. Field files: `FIELD-HIPPOCAMPUS-CORTEX.md` (HC1 to HC17) and `FIELD-DENTATE-CA3.md` (DG1 to DG14), both
rewritten from full readings; the earlier versions are the `.passages.md` files. "H" is the design, as in the
refutation.

**Standing.** As in the refutation: a field shows that a function is served somewhere by a mechanism. It gives a
reason to look, never a proof (`METHOD.md` 2.1, 2.2). I am independent of the design: I repair nothing and design
nothing. Of H I read section 2, D5 and D8 in full and four rows of D11 (lines 1168, 1221, 1222, 1246); what is said
here about any other part of H is the refuters' statement, not mine. Nothing was built, run or measured.

## 1. In short

1. **B2 stands, and what it asks for is narrower and harder than "selection by worth".** The texts support choosing
   what is passed on by worth. They also say: what is chosen is what would change what is done, where it will be
   needed, which is not the same as what was surprising (HC10); the mark of worth is a separate thing, often set
   after the event, and it expires (HC9); a rule that never looks again at what it judged worthless is the
   textbook's own failure case (HC11); and selection needs a budget, it does not replace one (HC12).
2. **B2's reading of H's note-merging as "the field's fast and slow tiers" should be withdrawn.** The field's
   passing-on is not a merge of records. Both stores are written at the event, the fast one holding the binding
   (HC14); what the slow store ends up with is of another kind, general, and it can assert particulars that never
   occurred (HC4, HC13). H's merged note is a compaction in the database's sense. Nothing in the field makes it a
   slow store.
3. **The field names a way in which a store of generalisations produces false particulars** (HC13). That bears on
   his first aim and on A5 and A6: it is a mechanism, from the field, for the risk the refutation states from H's
   side only.
4. **His picture of this field as a log-structured merge tree does not survive the method's test.** Six features
   the database structure depends on are absent or reversed in the texts (field file HC, section 3). What survives
   is: a fast store, a slow store, and an offline process between them that works on a selection.
5. **B3 stands, with three corrections.** The first stage does not only separate: it makes near-repeats the same,
   on purpose (DG9). Recall from a part is recall of the single nearest stored item, with no "nothing here" and no
   sign of a poor match (DG4), so taking it brings A4's unseen miss back as an unseen wrong hit. And the collapse
   past capacity (DG5) belongs to stores whose entries share one representation; notes filed by key do not, so
   that limit does not carry over to them as it stands.
6. **"Hashing is the first" is against the texts.** A database's hash needs the whole exact key again at lookup,
   keeps the key to check against, and is blind to likeness. The field's first stage is learned, is sensitive to
   likeness, and is not used at lookup at all (DG10).
7. **Two things neither B2 nor B3 holds.** A filed item is found by a different path from the one that filed it,
   and the store must not answer while it is being written (DG3). A hit is useful only through a stable way back
   from the store's short code to the full content, with someone to keep it true (DG11).

## 2. B2, sentence by sentence

*"What is promoted ... is chosen by significance, 'statistically unusual but significant', and the weight can be set
after the fact."* Confirmed (HC3, HC9). Add: the reported signals are reward, newness, emotion and announced future
use; "surprising" is the authors' hypothesis, and the one formal rule read replaces surprise by gain times need
(HC10). An animal's backward replay falls when a reward shrinks, although that is a surprise.

*"Promotion happens in idle time, by repeated re-presentation mixed with other material."* Confirmed (HC2). Add
HC8: the same reactivation done in the middle of activity has the opposite effect (it opens the trace to change),
and the texts give that as the reason the process is offline.

*"What arrives is general, not particular."* Confirmed, and sharper (HC4, HC13, HC14): not moved, changed in kind,
and able to report as remembered what was only typical.

*"How fast an item is taken in depends on whether it fits what is known."* Confirmed (HC5). A caution from the
boxes of the same review (box 8): where a change is seen after a single night, it may be the fast store's own trace
grown stronger and not yet a passing-on; the fast route into the slow store is claimed only for what fits.

*"H: entries per visit are merged by program 'into one current note, the latest value winning' (H D8.7 iii): the
field's fast and slow tiers, joined by recency."* **Corrected**, see 1.2. H's own words there are the database's:
"as a log-structured store keeps the latest change per key". What the field would call fast and slow are two stores
that answer two different questions, "what happened in that episode" and "what is now known". H has one store of
notes, and the merged note replaces the entries as the thing a start reads.

*"What a start carries is what the plan names and what was read at least twice (H D5.2): selection by count, which
HC3 names as the thing significance overrides."* **Corrected in part.** In the rule read (HC10) worth has two
factors. Need, how soon and how often an item will matter, is estimated from use and from what lies ahead. H has
this factor, and well: the plan's next steps, the count of reads, and a chance of need p in its inline-or-pointer
test (H D5.2, D5.9). The field says of itself that need can only be learned from experience; H also has the plan,
which the field's animal does not. What H lacks is the other factor, gain: whether having the item would change
what the session does. Nothing in H D5 or D8 estimates it; the statistics kept for the next job are rates (H D8.7
v). H also lacks the textbook's remedy for a rule that goes by believed usefulness (HC11): H D5.2 lists "finished
items" under "never", and I found no clock since an item was last confirmed against the code. H D6, which the
refutation cites for notices of change to registered reads, I did not read; it may answer part of this.

*"Idle time is used to prepare starts (H D8.5, D8.7 iv), not to go over what was learned."* Confirmed from H D8.
H has the offline slot the field requires (the keeper's tick, a session's idle time) and spends it on loading.

*"The principle appears once in H, by hand ... 'anything else has to earn its place the same way' (H D5.12)."*
Confirmed. In the field's terms that sentence is a gain test applied once by a person: a miss was measured, and the
item changed what sessions did.

*"Would need: a worth per stored trace that a program can read, and a guard against runaway."* Confirmed. Add,
each from a text: an estimate of need apart from an estimate of gain (HC10); for each stored finding, the list of
what depends on it, without which "work backward from what changed" has nothing to walk (HC11); a clock per item
since it was last checked, with a deliberate re-check of the longest unchecked (HC11); a rule for how long an
unused mark of worth counts (HC9); and a statement of what happens to a trace that is never selected (HC12: the
texts leave open whether it fades or is removed).

*"One of the field's two reasons for having two stores does not carry over to notes kept by key."* Confirmed
(HC1). It follows that the field does not argue for a second store of notes. It argues for keeping the general
store (rules, the map, what every start loads) apart from the record of episodes, and for care about what a single
episode is allowed to change in the general one.

## 3. B3, sentence by sentence

*"A step on the way in keeps similar items apart."* Confirmed for moderately similar items. **Corrected** for very
similar ones, which the same step makes identical (DG9; the store's own response has the same two-sided curve,
DG6). The field's point is the decision "same or different" made by likeness, with both wrong outcomes named:
a known thing filed as new, a new thing answered with an old one.

*"A different path recalls a whole item from any sufficient part of it, 'content addressable'."* Confirmed (DG3,
DG4), with what the earlier reading did not have: it returns one item, the nearest by one built-in measure; it
cannot say that nothing fits; unseparated, similar items come back as their average or as a mixture.

*"Capacity is limited and failure past it is abrupt."* Confirmed (DG5): "most of the memories in the network become
unretrievable". Add: capacity is set by connections per unit and does not grow with the number of units; a few
entries much stronger than the rest lower it by capturing cues that belong to others; the texts' ways of making
room are decay, overwriting, and keeping what is used.
**The transfer needs its condition stated** (`METHOD.md` 2.2). The collapse comes from every item being laid over
the same connections. A list of notes by key has no such overlay: it gets longer and dearer to read, and does not
lose the old entries. DG5 applies to a session's store only if the designer builds one in which entries share a
representation. One place in a session where everything held does share one representation is the window itself;
that remark is mine, not a text's, and nothing here was measured.

*"H: ... Two findings on one place are merged with 'the latest value winning': a collision is settled by
overwriting."* Confirmed from H D8.7 (iii). The sharper statement after the full reading: H decides "same or
different" by the key alone (same place, same field of the note: same thing). The field decides it by likeness of
content. H's rule cannot keep two differing findings about one place, and cannot join two findings about different
places that are the same finding.

*"A session that does not know the key of what it needs has no way to it, which is A4's invisible miss seen from
the store's side."* Confirmed. Add the other side: the field's mechanism, taken as it is, would give an invisible
wrong hit, a confident answer that is merely the nearest. The texts give no built-in sign of match quality (DG4).

*"The field's mechanism is association formed at storing among the parts of one item; whether that needs a trained
part is for the designer to settle."* What the texts say: the store itself is filled in one exposure by a local
rule and "stores information in the form in which it is presented to the memory, without altering the
representation" (the textbook appendix, B.3.5); the learned part is the first stage, which decides the code (DG9).
And the textbook presents the network as standing in for a plain search for the stored item nearest the cue (ND
17.1.1). So the function is "nearest stored item to a partial cue"; what it needs is a representation in which
"part of" and "like" are defined. My texts do not say how to get that for findings about software.

*"Would need: items reachable from a partial description, a stated capacity, a rule for what leaves, and an answer
to wrong recall."* Confirmed. Add: a path for filing different from the path for finding, and no answering while
filing (DG3); a pointer from each entry to the full content that stays valid (DG11). On DG11 H is partly covered: a
carried item is "a short prefix inline and a pointer to the full text" (H D5.4), and a pointer into a transcript or
a commit cannot go stale. A pointer into a file that is still being edited can.

## 4. The refutation's summary lines, as they use these two fields

- Part B, "in short", (1): "four of them run a store of fixed capacity in which what stays is chosen by worth or by
  competition (HC3, ..., DG5)". Holds for both, with the condition on DG5 above.
- (2): "Three retrieve by likeness or from a part, with the error priced (DG4, ...)". For DG4 the error is **not**
  priced: the texts price neither a wrong hit nor a miss. Correct that for this field.
- (3): "Two keep two organisations side by side because one cannot serve both needs (HC1, ...)". Holds.
- (4): "Two guard what enters the store (..., DG1 to DG3)". For this field **not so**: the first stage tests
  nothing. It gives an entry a separate code. The nearest thing to a guard in the texts is that the store must not
  answer while it is written (DG3).
- "Each field names a failure that comes with its mechanism (..., DG6, ..., HC3's runaway)". Holds. Add for these
  two fields: false particulars from the general form (HC13); a wrong model made worse by replay (HC11); collapse
  past capacity and capture by over-strong entries (DG5); drifting codes in a learned separator (DG9).
- A3 (no access method). These fields add what an access path by content consists of in the one natural system
  read: a separating step at filing, a different path at finding, a store that completes, and a way back.
- A4 (the unseen miss). See B3 above: recall by likeness does not cure it and adds the unseen wrong hit.
- A5, A6 (the lossy write-back; no mechanism for fewer hallucinations). HC4 and HC13 give the field's version: a
  general form drops particulars by design and can supply typical ones in their place. H's refusal of a summary of
  everything (H D5, "Ruled out", r6) agrees with that.
- "What H declined: hashing ('destroy locality', H D11)". That row (line 1246) is about hashing for placing data.
  The course's note on hash tables, which H's material did not hold, would not have changed it, and it shows that
  the field's first stage is not a hash (DG10).
- "His wording against the texts" in `HAND-OVER.md`: "'drops the rest' was not found in the passages read". It is
  found in the full reading, as the outcome and as the model's prediction, with the mechanism left open (HC12).

## 5. What the full reading adds for the designer (each a reason to look, with what would have to hold)

| what the field does | entries | would have to hold for sessions |
|---|---|---|
| keeps "what happened" and "what is known" in different stores and never answers one from the other | HC4, HC13, HC14 | a general store really distinct from the record of episodes |
| chooses what to handle again by what it would change times how soon it is needed, and re-checks the long-unchecked | HC10, HC11 | an estimate of both factors per item; dependants known; a clock per item |
| marks worth beside the item, late, and lets the mark expire | HC9 | events after the trace that a program can read |
| takes at once what fits and sends what contradicts by the slow path | HC5 | a test of fit against what is stored |
| goes over what was learned only while no input arrives | HC8 | idle time used for that |
| files by one path and finds by another; does not answer while filing | DG3 | something that tells the two acts apart |
| decides same-or-different by likeness | DG6, DG9 | a measure of likeness; both wrong outcomes watched |
| recalls the nearest item from a part | DG4 | a measure of match from outside; a "nothing here" |
| forgets by use to stay under a limit | DG5 | only where entries share a representation |
| keeps a stable way from a hit to the full content | DG11 | pointers kept true while content changes |

## 6. The method material

Read by me: `METHOD.md` in full, and the three practitioners' pages the first refuter had not read ("Define",
"Emulate", "Process"). They add one thing `METHOD.md` does not carry: before designing, sort the restated
strategies from the several sources by shared mechanism, context and constraint, and look for the pattern across
them. It is a tip, with no test attached. Section 5 above is that sorting for two fields.

**Not read by me:** the survey of reasoning by analogy, the synthesis training text, and the texts on judging
evidence and on design. The survey was refused twice by the reader (its second file is 35 very long lines, over the
limit per read), and by then my window was near its line. So I worked by `METHOD.md` points 1 to 6 as the first
refuter wrote them, and did not check them against the survey.

**Scope.** For judging one transfer at a time, the test in `METHOD.md` was enough in kind. For compiling several
fields into one judgment, the material I read holds only the tip above. That is short of this task, and the
designer should know it.

## 7. Read after the field files were written

- The last half page of the textbook section on forgetting: forgetting matters most for the hippocampal store
  "because there is a single network" there; in the general store "the challenge is more to incorporate new
  information to update previous representations, rather than to over-write them". It agrees with DG5 and DG12.
- Box 10 and the glossary of the two-store review: a machine memory read by likeness to a key shares its function
  with the attractor store, and there too "information is not stored and retained indiscriminately; instead it is
  selected based on an estimate of potential future relevance". Box 9: in the machine case replay re-uses each
  stored experience many times and breaks up the likeness of consecutive samples; the first version drew stored
  experiences evenly, a later one by the size of the prediction error.

## 8. What I am not sure of

- How sleep replay selects rests on two reviews and one paper; no teaching text was found. The computation of
  replay by priority is from a textbook.
- Three of the texts on the second field are one author's.
- My statements about H cover section 2, D5, D8 and four rows of D11. I did not read D6 or D7.
- The remark that a window is a store with a shared representation is mine.
- Nothing here shows that any of it would pay. Nothing was run.

## 9. After the limit was raised to 9 M (2026-12-02)

Session C raised this session's limit on the owner's word and asked for three things: the method texts read in
full and this addendum checked against them; a teaching text on how sleep replay selects; the design read as far as
B2 and B3 name it. The third was already done: every place of H that B2 and B3 name is read (D5.2, D5.5, D5.12,
D8.5, D8.7 iii to v, and the D11 rows they cite). The first two are **not done**, and not for want of tokens: this
session's window is at its line, each call re-reads about 0.6 M, and the method texts are about 1.2 MB. Nothing new
was read. Sections 6 and 8 above therefore still stand as written: the method was applied as `METHOD.md` states it,
unchecked by me against the survey. What is left, what was tried, the sizes and a start call for a fresh session
are in `HAND-OVER-A.md` in this folder.
