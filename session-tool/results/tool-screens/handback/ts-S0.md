# ts-S0 hand-back: the screens' data contract

**Done and landed** (commit 3e0e0bd3 on u/ts-S0, landed 07:50 UTC).

- **truth:** the seven words, as `said::Word` ("not known" is `Known::NotKnown`); six new rules; `Why::SourceAbsent` with `Source`; and `said::{SessionSaid, DaySaid}`. These are one wire type for the reader and the picture. A field that is not sent is left out of the JSON and reads back as not known.
- **reader:** the new fields are flattened at the ends of `Session` and `ToolData`, filled as not sent. Today's data.json is unchanged.
- **picture:** `ScreensInput` in input.rs; 11 screen files under `screens/`, each returning statements with marks and stating not known only; `screens::planted` with one constructor per screen.

**Tests:** the new contract tests in truth, reader and picture would not compile on the old code because the types did not exist; they pass now. fmt, clippy, and the tests of reader, picture and glue all pass.

**Note:** the seven words live in truth, not status.rs, because the picture does not depend on the reader.

**Not done:** no refusals met. Nothing rests on his set-up.

**Tokens:** 12.74 M, over the 5.5 M limit.
