// The slot of the screen Now (pictures 01, 10, 12, 13): its renderer, given to the frame with Screens.slot("now", fn(el, out, entry)).
// Empty until ts-S8 fills it: the frame then draws the screen with its plain renderer (every statement with its mark).
(function (S) { if (S) S.slot("now", null); })(typeof window !== "undefined" ? window.Screens : globalThis.Screens);
