//! The plan gate's matchers and JSON against the JavaScript: every expected value below is what Node gave for the
//! hook's own pattern or `JSON.stringify` on the same input (2026-12-01). The gate as a whole is judged by its own
//! test file through `oracle/run.mjs plan-gate`.

use super::json::{self, J};
use super::text;

mod agent_id_in {
    use super::text::agent_id_in;

    #[test]
    fn finds_a_quoted_id_in_any_case() {
        assert_eq!(
            agent_id_in(r#"{"x":"Agent ID: 'abcdef12'"}"#).as_deref(),
            Some("abcdef12")
        );
    }

    #[test]
    fn needs_six_characters() {
        assert_eq!(agent_id_in("agent_id=abc12"), None);
    }

    #[test]
    fn takes_the_first_match() {
        assert_eq!(
            agent_id_in(r#"AGENTID"  =  "a-b_c9Z rest agentId:zzzzzzzz"#).as_deref(),
            Some("a-b_c9Z")
        );
    }

    #[test]
    fn reads_a_text_block_result() {
        let text = r#"[{"type":"text","text":"agentId: a1b2c3d4 (x)"}]"#;
        assert_eq!(agent_id_in(text).as_deref(), Some("a1b2c3d4"));
    }
}

mod revived_id_in {
    use super::text::revived_id_in;

    #[test]
    fn reads_escaped_quotes() {
        let text = r#""{\"success\":true,\"resumedAgentId\":\"aStringShape99\"}""#;
        assert_eq!(revived_id_in(text).as_deref(), Some("aStringShape99"));
    }

    #[test]
    fn reads_an_equals_sign() {
        assert_eq!(
            revived_id_in("revivedAgentId = abcdef").as_deref(),
            Some("abcdef")
        );
    }

    #[test]
    fn is_case_sensitive() {
        assert_eq!(revived_id_in("RevivedAgentId: abcdefg"), None);
    }

    #[test]
    fn reads_a_backslash_before_each_quote() {
        assert_eq!(
            revived_id_in(r#"resumedAgentId\":\"a12345"#).as_deref(),
            Some("a12345")
        );
    }

    #[test]
    fn needs_six_characters() {
        assert_eq!(revived_id_in("resumedAgentId: abcde"), None);
    }
}

mod target {
    use super::text::target;

    #[test]
    fn drops_the_ref_and_the_agent_prefix() {
        assert_eq!(target("  agent-a6s01 [3fa9c1] ").as_deref(), Some("a6s01"));
    }

    #[test]
    fn drops_from_the_first_bracket_after_the_last_inner_close() {
        assert_eq!(target("x ][y]").as_deref(), Some("x ]"));
    }

    #[test]
    fn drops_nested_open_brackets_whole() {
        assert_eq!(target("name [a [b]").as_deref(), Some("name"));
    }

    #[test]
    fn is_none_when_nothing_is_left() {
        assert_eq!(target("[only]"), None);
    }

    #[test]
    fn keeps_a_bracket_not_at_the_end() {
        assert_eq!(target("a]b").as_deref(), Some("a]b"));
    }
}

mod split_desc {
    use super::text::split_desc;

    fn pair(a: &str, b: &str) -> Option<(String, String)> {
        Some((a.to_owned(), b.to_owned()))
    }

    #[test]
    fn takes_the_kind_and_the_first_word() {
        assert_eq!(
            split_desc("build-invariant: W1+OUT, more"),
            pair("build-invariant", "W1+OUT,")
        );
    }

    #[test]
    fn lowers_the_kind_and_allows_space_round_the_colon() {
        assert_eq!(split_desc("Refute :  S0.3, x"), pair("refute", "S0.3,"));
    }

    #[test]
    fn needs_a_colon() {
        assert_eq!(split_desc("no kind at all"), None);
    }

    #[test]
    fn needs_a_letter_first() {
        assert_eq!(split_desc("9x: y"), None);
    }

    #[test]
    fn needs_a_token() {
        assert_eq!(split_desc("x:"), None);
    }

    #[test]
    fn keeps_a_trailing_hyphen_in_the_kind() {
        assert_eq!(split_desc("kind-: tok"), pair("kind-", "tok"));
    }
}

mod width_lines {
    use super::text::{WidthLine, width_lines};

    fn line(batch: &str, digits: &str, rest: &str) -> WidthLine {
        WidthLine {
            batch: batch.to_owned(),
            digits: digits.to_owned(),
            rest: rest.to_owned(),
        }
    }

    #[test]
    fn match_as_javascript_does_across_lines_and_carriage_returns() {
        let text = "# S\nwidth B1-1 4: because\n- width B1-1 9: u_b 0.31 from log  \n\n  >* Width X 2:\n  next line 12345678\r\nwidth Y 3 : z";
        assert_eq!(
            width_lines(text),
            vec![
                line("B1-1", "4", "because"),
                line("B1-1", "9", "u_b 0.31 from log"),
                line("X", "2", "next line 12345678"),
                line("Y", "3", "z"),
            ]
        );
    }
}

mod ids_from_text {
    use super::text::ids_from_text;

    #[test]
    fn takes_short_ids_and_quoted_runs_inside_alias_lists() {
        let text = r#"{"units":[{"id": "W1","aliases":["FX-OUT", "", "B"]},{"id":"thirteen-chars"},{"id":"ok"}],"aliases" : [ "C" ]}"#;
        let mut got: Vec<String> = ids_from_text(text)
            .unwrap_or_default()
            .into_iter()
            .collect();
        got.sort();
        assert_eq!(got, vec![", ", "C", "FX-OUT", "W1", "ok"]);
    }

    #[test]
    fn is_none_without_ids() {
        assert_eq!(ids_from_text("{ \"units\": ["), None);
    }
}

mod is_id_form {
    use super::text::is_id_form;

    #[test]
    fn knows_the_plan_version_1_forms() {
        let yes = ["S0.1a", "S2.2", "W6", "FX-OUT", "0b", "CGATE"];
        assert!(yes.iter().all(|p| is_id_form(p)), "{yes:?}");
    }

    #[test]
    fn refuses_other_words() {
        let no = ["S0.1ab", "W12", "FX-", "fx-OUT", "plan", "0B"];
        assert!(!no.iter().any(|p| is_id_form(p)), "{no:?}");
    }
}

mod stringify {
    use super::json;

    #[test]
    fn keeps_text_order_with_index_keys_first_and_the_last_repeated_value() {
        let v = json::parse(r#"{"b":1,"2":true,"a":[1.50,-0,1e21],"b":"x","1":null}"#);
        assert_eq!(
            v.map(|v| json::stringify(&v)).as_deref(),
            Ok(r#"{"1":null,"2":true,"b":"x","a":[1.5,0,1e+21]}"#)
        );
    }

    #[test]
    fn parse_refuses_a_byte_order_mark_and_trailing_text() {
        assert!(json::parse("\u{feff}{}").is_err() && json::parse("{} x").is_err());
    }
}

mod number {
    use super::{J, json};

    #[test]
    fn reads_strings_as_javascript_number_does() {
        let got: Vec<f64> = [" 0x1A ", "1e3", "", "-2.5"]
            .iter()
            .map(|s| json::number(Some(&J::Str((*s).to_owned()))))
            .collect();
        assert_eq!(got, vec![26.0, 1000.0, 0.0, -2.5]);
    }

    #[test]
    fn is_nan_for_words() {
        assert!(json::number(Some(&J::Str("inf".to_owned()))).is_nan());
    }
}
