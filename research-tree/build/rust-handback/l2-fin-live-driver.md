# l2-fin-live-driver hand-back
All three now hold at level 2 on lane 1. The program was not at fault; the checks and the page driver were. Commit d388fe1d.
- C-013 (check): its last read of page errors went to a window the frame measure had already closed and restarted. Held.
- C-043 (check): after stopping the program it sent "go to a blank page" to the program's window. Held: median 1107 ms, today's slowest 1434 ms.
- C-042 (check): the added line was a tool list that no reader uses. The check now adds a real helper start. Held: shown after 26 s (today's tool 27 s).
- Driver: a message sent on a closed connection now fails at once, not after 60 s.
The test that breaks each check still makes it fail, 3 of 3.
Screenshots: finish-shots/l2-fin-live-driver/c042-rust-before-new-helper.png, c042-rust-after-new-helper.png.
Tokens about 1.5 M (not counted), 45 calls.
