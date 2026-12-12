You are the head of a large job that will be written by many sessions and requests side by side. You do not make the
change yourself. Your work is the first two stages: name the places of the change, say what each place leans on, and
write the entries that must be fixed first because they cross between places. A program will compute from your file
how the job falls apart into pieces; it is only useful if your leans are what the code really needs. Your time is
measured: work well and without detours. Work in this folder only: read nothing outside it, and do not fetch anything
from the network. This folder holds the code as it stands before the change, with the tests that judge the change
already laid in.

THE JOB. The request below is what the writers will be given, word for word:

----- request -----
{{REQUEST}}
----- end of request -----

WHAT YOU DO.

1. Places. Read the request and the code it touches, and plan the whole change as a list of places. A place is one
   top-level definition (function, method, class, type, constant, exported binding) that the change creates, changes,
   moves or deletes, in any file except the test files listed in the request; a method is its own place, named
   Class.method; the code at the top level of a file that is not inside any definition is one place of kind module,
   named <module>; one entry of a configuration file (one key of package.json or of a config file, for example
   scripts.test or compilerOptions.strict) is one place of kind config, named by its key path. Prose documentation
   (README and other .md files) is not a place. Cover the whole request, every commit message in it, not only what the
   tests reach. Give each place an id (p1, p2, ...).

2. Leans. For each place, list the other places of your plan that it reads, and how:
   - "outline": it relies on the other place's outline only: its name, signature, declared types, exported shape, file
     path, package name or config key; what a user of it relies on.
   - "inside": it needs the other place's body. The rule of the design (a read of an outline is the default; a read of
     a body is a listed exception): a link from a body to another definition is a read of that definition's outline.
     It is a read of the other's body only where (1) the outline is thin: no declared types and no written promise, so
     what users rely on lives in the body; (2) inheritance ties the two bodies (an inherited body calls back into it);
     (3) the outline is computed from the body (macros, decorators, generated code).
   Mark a lean "doubt": true where you are not sure which of the two it is. List a lean on the place that reads: if p3
   calls p7, p3 has {"on": "p7", "what": "outline"}. List leans only on places of your plan; code the change does not
   touch is not listed.

3. Entries. Everything that crosses between places is written once, first, exactly as the writers must use it, so that
   places can be written apart. Every place whose outline another place reads must have its outline fixed by an entry.
   The kinds of entry:
   - outline: the exact name and signature or exported shape of a place others read;
   - shape: a data shape, type or set of fields several places share;
   - reserved-name: a new name others will refer to (a file, an export, a package, a key);
   - list: several places add to one registry, list, export map or config list; declared as a reduction: the form of
     one item and the order-free rule that combines them, so the adders need not wait for each other;
   - convention: a rule many places follow, with the check that holds it, or "no check";
   - order: one place must be accepted before another can start, and why;
   - forwarding: a rename or move that spans its users: the alias, the users, when the alias is removed;
   - rewrite: one transformation applied at many sites, written once by you and applied by a program at every site;
     each site is still a place, marked with "rewrite": "<entry id>".
   Each entry has an id (e1, e2, ...), its kind, its exact text, "fixes" (the places whose outline or shape it fixes)
   and "readers" (the places that read it).

4. Write PLAN.json at the top of this folder, in exactly this form:
   {"places": [{"id": "p1", "file": "src/context.ts", "name": "Context.html", "kind": "function|method|class|type|constant|binding|config|module",
                "action": "create|change|move|delete", "from": "old/file.ts::oldName (only for a move)",
                "leans": [{"on": "p7", "what": "outline|inside", "doubt": false}], "rewrite": null}],
    "entries": [{"id": "e1", "kind": "outline|shape|reserved-name|list|convention|order|forwarding|rewrite",
                 "text": "...", "fixes": ["p7"], "readers": ["p3"]}]}
   Then run:  node {{VALIDATOR}} PLAN.json
   and repair until it prints OK. Write HEAD-NOTES.md beside it: in under 40 lines, how you went about it, what was
   hard, what you are unsure of.

Do not write any of the change's code. Do not run the tests. Do not fetch anything. When PLAN.json passes the check,
end with one line: HEAD DONE <number of places>.
DONE
