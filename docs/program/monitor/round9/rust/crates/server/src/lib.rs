//! The session tool's server, in Rust (steps 1.2 and 1.3 of the migration). The fences `GET /file`, `GET /fail`,
//! `GET /open` and `POST /outbox` are framework-neutral ([`guard::Fences::handle`]: a request in, a reply out); the
//! HTTP server around them (`app`, `http`), the live feed (`live`) and the hook-log tail (`tail`) are on the standard
//! library only. The live answer and stop ([`answer::Relay`]): the page's outbox entries, queued for the plug-in's mod
//! in each session (`plugin/hooks/relay.mjs`).

pub mod answer;
pub mod app;
pub mod error;
pub mod guard;
pub mod http;
pub mod js;
pub mod live;
pub mod outbox;
pub mod seen;
pub mod session_file;
pub mod settings;
pub mod tail;

pub use guard::{Config, Fences, Launcher, Reply, Request, VsCode, split_target};
