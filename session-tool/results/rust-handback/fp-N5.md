# fp-N5: hand-back
Cause (confirmed): `lay_normal` wrapped the top boxes in start order, so RMTA and FPCA filled row 1 and the router ran his trunk between them and his branch under them.
Change (commit fcc47d19, tree/mod.rs and lines.rs): boxes with no line from him are kept out of his line's span. If everything fits one row they stand to the left of his boxes. Otherwise they go in rows below his. His boxes that need more than one row hang on both sides of a trunk under him. Each line comes down the trunk into its box's top, 14 px from the trunk.
Tests: new fp_lines_from_him (geometry), 3/3; it fails on build. Picture 21 targets ok, glue ok, clippy -D warnings clean.
Shots: shots/before-, after-first-page-{600x900,1870x1050}.png.
Open: History unchanged (a line still drops under a box there). For his own boxes in lower rows, arrows into box tops (the layout_lines floor) cannot avoid passing the row above.
Tokens 11.5 M.
