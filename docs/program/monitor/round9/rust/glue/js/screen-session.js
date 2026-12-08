// The slot of the screen One session (picture 05): its renderer, given to the frame with Screens.slot("session", fn(el, out, entry)).
// Empty until ts-S10 fills it: the frame then draws the screen with its plain renderer (every statement with its mark).
(function (S) { if (S) S.slot("session", null); })(typeof window !== "undefined" ? window.Screens : globalThis.Screens);
