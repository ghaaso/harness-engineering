// The slot of the screen While you were away (picture 04): its renderer, given to the frame with Screens.slot("away", fn(el, out, entry)).
// Empty until ts-S11 fills it: the frame then draws the screen with its plain renderer (every statement with its mark).
(function (S) { if (S) S.slot("away", null); })(typeof window !== "undefined" ? window.Screens : globalThis.Screens);
