# l1-fix-window-net hand-back
Not fixed; nothing committed. C-046 d still finds off-machine connections (now 4).
Cause found at build's tip: the connection is a single TCP 443 from the WebView2 browser process itself (no --type; not a child) to a Microsoft 40.x address; a fresh profile and other hosts' WebView2 do the same, so it is runtime behaviour.
Tried in main.rs (uncommitted in the copy; BROWSER_ARGS + browser_args(), env args merged so the debug port survives): background-networking/sync/component-update off, host-resolver-rules, proxy to a dead port with loopback bypass, ~25 disable-features, field trials off. The browser process args show them; the connection stays, so it is not Chromium's stack (likely WinHTTP/identity path).
Next: Opus to find the path (ETW/Procmon stack) or a WebView2 environment option (SSO off); fmt not run. Tokens: ~0.6 M, 24 calls.
