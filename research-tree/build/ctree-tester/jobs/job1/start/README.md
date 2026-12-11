# evlog

A small library and command line tool for reading and summarising event logs.

An event log is a text file with one JSON object per line. Each event has an id, a time, a kind and some counts.

Layout:

- `src/` the library
- `bin/evlog.js` the command line tool
- `test/` the tests
- `fixtures/` sample logs
- `CHANGELOG.md` one line per step of work
