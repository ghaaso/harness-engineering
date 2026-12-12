# The owner's review of the session tool's first page (2026-12-01 ~14:35 UTC)

He looked at the Rust tool live on his own sessions, in the app's browser pane (a narrow pane, about 600 px; the page is
made for about 1870 px). His words below are unedited and outrank every file, brief and plan. Nothing of this is built or
designed yet; by his rule of 2026-11-24 the next step is one static picture from his real data for his yes, before any build.

## His words
"Okay, I have the tool open. The first page, yeah, I can see that you've made it in a way of, I would say, how do I put it?
Mm, a vertical tree type structure. Like instead of like a normal tree, it's like in a straight line. And you use those
arrows on the left to like represent which goes where. I think a simple tree shape, like as seen, would be a much better
understanding of it. And it's also a bit hard to see. Like there are a lot of orchestrators and subsessions inside of them,
and I'm confused looking at this. Like from what I'm seeing, it all looks like that I have spawned all of these independent
sessions, and they aren't linked together in any way between the sessions and all of that stuff. Okay, so yeah, so another
session like quite 1 hour 17 minutes. There has to be, I would say, some a bit of diversity in this that actually gives,
like, if it's been quiet for 120 hour and 20 minutes, look into it, that whether the purpose of the session is over or not.
It's done. So it would be written finished instead of quiet. And if it is unfinished and just not continued or utilized,
abandoned, etc., just it should that should the description should reflect accurately accordingly. Okay, so this is my
first issue. And I was also noticing, I would also thinking, like, for example, there are like the harness kit decision
session has many subsessions inside of it. So we could create a level of a level of abstraction on the first page so it
doesn't overload the user, such that the harness kit decision and all of its internal sessions, component processes are
represented as one node or box or whatever on the first page in the tree, so that it may be expanded into and gone into
instead of it being shown straight up. Okay, so that's the first thing. And yeah, also, it's I think it was better if we had
an open space where I could even pull and move around the nodes uh, to my benefit or whatever. The whole a bit of
customizability to the page. I would say the structure remains the same, but if I pull one node, the line follows it.
Doesn't break anything, but the placement would be consistent. Like the hooks tier page, I could move that here and there
to whatever seems uh, I would say convenient and better for me. I hope you're getting the point here. Also, when I'm on the
all sessions tab, I go down, look at the hooks, and then I click hooks. It takes me to the top of the page when, like, it
should update the page accordingly and not move my perspective of the page. Do you understand? Similarly, when I click one
session, this doesn't happen. It does have it happens when I click the hooks, and let's say I say it's files. Okay, this is
a bit confusing. These four tabs, all sessions. I have all the sessions now. Now I click hooks, update. What does one
session mean? Like it highlights the sessions in blue. Can't see what else it's doing. It's a separate tab or not, because
since it's in the same uh, it's next to the other things that are like tabs and views. This it just prompts me to click a
session picture to open it or whatever. Okay, it's files. I click and it's similarly it highlights that shit. I mean, if it
is meant to educate the user on how to operate it, it shouldn't be next to the tabs and views buttons, because it gives the
impression that these would also do something in this page, not route me somewhere else. So there should be a like separate
distinction between them. The UI UX principles and for this like familiarity, like since I thought these two were one type,
the other two would be the same. Okay, and if I click narrower, what happens? Nothing really happened. And yeah, so I
clicked history. History is structured the same way as the normal now one is, and although you have represented things
correctly, the understandability is suffering a bit. Like for example, the timestamps are small. Like to fit all of it in,
you had to really make things small and stuff. So creating layers of abstraction that are accurate and consistent should
resolve this issue, in my opinion. So yeah, this is my review so far, and let me know if you understand my requirements
properly."

## The nine points, as the top (47fc0cb4) read them back to him
1. Shape: a normal tree (parent above, children branching below), not one column with rails on the left.
2. Links: who started or continued whom must be seen; today it reads as independent sessions all started by him.
3. Status words that are true: finished (purpose over), abandoned (left unfinished, not continued), quiet only for idle
   but alive; the tool works out which, above all for long-quiet sessions.
4. Layers: a session with many sub-sessions is ONE node on the first page, opened to go into it.
5. An open canvas: nodes (the hooks block too) can be dragged; lines follow; structure unchanged; placement remembered.
6. Changing view must not move his place on the page (clicking Hooks jumped to the top).
7. The four buttons look alike but behave differently (two change the page, two ask him to pick a session): make the
   difference visible, or make them behave alike.
8. Narrower did nothing he could see: a button either does something visible or says why not.
9. History: correct but too small and dense; the same layers should let it show less at once, larger.

## Facts for whoever designs it
- Today's design (SRS R-002, R-003): the four buttons are one ladder of depth (All sessions, Hooks, One session, Its
  files); Wider and Narrower step along it; One session and Its files need a session picked first. That meaning did not
  reach him.
- The Rust tool copies today's JavaScript tool exactly (parity is what the migration's checks measure), so these are
  changes to the tool's design, not faults of the port; baselines that freeze today's layout are remade when it changes.
- Earlier rulings on this picture: memory notes "A tree is nodes and lines", "Glance, not tables", "Proof of concept
  before build", "Readable without removing"; round 9's approved picture (docs/program/monitor/round9/).

## Added by him, 2026-12-01 ~14:50 UTC (on point 2; his words, unedited)
"Yes, I would like to add to the fact that right now it reads as if I started every session yourself. This is a very serious
mistake because this represents the system in a way that is actually isn't. It is inaccurate and gives the user a wrong
impression of what's going on, which is this very serious mistake that that could harm a person's analysis and progress. So
there should be some way of enforcing that this level of these mistakes should not be done across the tool itself.
Misrepresentation and lying. This is basically lying in some way, even if it's a mistake. Understood?"

10. Truth, enforced: the tool never shows as fact what it does not know. This outranks the other nine points.

## Where the tool does this today (read in the code by 47fc0cb4, 2026-12-01)
- `docs/program/monitor/round9/tool/live/convert.mjs:150`: `parent: s.parent && shownIds.has(s.parent) ? s.parent : null`.
  A session whose parent is not among the sessions on show loses its parent and is drawn directly under "You".
- `docs/program/monitor/build/snapshot.mjs:180-182`: the parent is `launchedBy` when the files give one; otherwise the LAST
  of a list of candidate sessions is taken as the parent (a guess, drawn as a certain line); with no candidate, no parent,
  so again under "You".
- SRS R-001 says "a line means started". So a line from "You" claims he started it, when the tool only means "parent not
  known" or "parent not on show". The Rust reader gives the same parent as today's reader (parity), so it copies the fault.
- Not checked: how many of today's sessions each of the three cases touches; whether the session files hold the starter
  of a session that another session started.

## How it is to be enforced (mechanism borrowed, not invented: provenance of data, and "missing is not a value")
- Every fact the reader gives (parent, status, times, counts) carries how it is known: recorded (read in a file, with the
  place), worked out (with the rule's name), or not known. In Rust that is a type, so code that treats "not known" as a
  value does not compile.
- The picture draws the three differently and never draws "not known" as a line from him; he gets a line only where a
  record shows he started the session.
- A check with planted cases (parent not known, parent hidden, parent guessed, status not known) fails if any is drawn as
  fact; and a list of every statement the page makes with the record under it, where a statement without one fails.
