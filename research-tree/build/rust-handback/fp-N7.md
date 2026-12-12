# fp-N7: hand-back
Cause (confirmed): History had no trunk. Each line from him went round the box above and into the top centre of its own box. Its turn and arrow sat in the 26 px gap under the box above.
Change (commit ff3cc2fe in the copy, tree/mod.rs and lines.rs): History gets his trunk 26 px right of the column. A box the trunk feeds has 36 px above it: a 16 px band under the box above, plus the arrow's reach. This holds under a folded stretch and between the first page's hung rows. The router prefers routes that stay out of that band.
Tests: new fp_history_lines (geometry, 1870 and 600 px), 2 of 2. It fails on build. Picture all pass, fp_lines_from_him passes, glue ok, clippy -D warnings clean.
Shots: shots/fp-N7/ before and after: History 1870x1050 and 600x900, first page 600x900.
Open: lines to children inside an opened History box are unchanged. Check ids not run.
Tokens 8.9 M.
