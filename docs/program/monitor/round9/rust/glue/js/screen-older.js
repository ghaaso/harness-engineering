// The slot of the screen Older sessions (picture 14): its renderer, given to the frame with Screens.slot("older", fn(el, out, entry)).
// Empty until ts-S15 fills it: the frame then draws the screen with its plain renderer (every statement with its mark).
(function (S) { if (S) S.slot("older", null); })(typeof window !== "undefined" ? window.Screens : globalThis.Screens);
