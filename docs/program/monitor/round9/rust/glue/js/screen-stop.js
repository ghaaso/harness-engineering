// The slot of the screen Stopping a session (picture 11): its renderer, given to the frame with Screens.slot("stop", fn(el, out, entry)).
// Empty until ts-S14 fills it: the frame then draws the screen with its plain renderer (every statement with its mark).
(function (S) { if (S) S.slot("stop", null); })(typeof window !== "undefined" ? window.Screens : globalThis.Screens);
