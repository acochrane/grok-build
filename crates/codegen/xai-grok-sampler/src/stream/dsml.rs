//! Recover DeepSeek DSML tool-call markup that leaked into assistant text.
//!
//! DeepSeek-V4.1 sometimes emits its tool calls as `<｜DSML｜ calls>` markup in the
//! message body instead of structured `tool_calls`. The provider returns that markup
//! as plain assistant content, so the turn ends with no tool call and the work chain
//! dies. This module parses the envelope back into [`ToolCall`]s and strips it from
//! the text so the caller can execute the recovered calls.
//!
//! The markup uses U+FF5C (FULLWIDTH VERTICAL LINE) as the tag-name separator:
//! ```text
//! <｜DSML｜ calls>
//!   <｜DSML｜ invoke name="run_terminal_command">
//!     <｜DSML｜ parameter name="command" string="true">…</｜DSML｜ parameter>
//!     <｜DSML｜ parameter name="description" string="true">…</｜DSML｜ parameter>
//!   </｜DSML｜ invoke>
//! </｜DSML｜ calls>
//! ```

use xai_grok_sampling_types::ToolCall;

const CALL_OPEN: &str = "<\u{FF5C}DSML\u{FF5C} calls>";
const CALL_CLOSE: &str = "</\u{FF5C}DSML\u{FF5C} calls>";
const INVOKE_OPEN: &str = "<\u{FF5C}DSML\u{FF5C} invoke";
const INVOKE_CLOSE: &str = "</\u{FF5C}DSML\u{FF5C} invoke>";
const PARAM_OPEN: &str = "<\u{FF5C}DSML\u{FF5C} parameter";
const PARAM_CLOSE: &str = "</\u{FF5C}DSML\u{FF5C} parameter>";

/// Parse every `<｜DSML｜ calls>` envelope in `text` into tool calls.
///
/// Returns the recovered calls plus the text with all envelopes removed. Returns
/// `None` when the text carries no recoverable envelope, leaving the caller's text
/// untouched. Surrounding prose is preserved; only the envelopes are stripped.
pub fn parse_dsml_tool_calls(text: &str) -> Option<(Vec<ToolCall>, String)> {
    let mut tool_calls: Vec<ToolCall> = Vec::new();
    let mut cleaned = String::with_capacity(text.len());
    let mut rest = text;

    while let Some(open_rel) = rest.find(CALL_OPEN) {
        cleaned.push_str(&rest[..open_rel]);
        let after_open = &rest[open_rel + CALL_OPEN.len()..];
        let Some(close_rel) = after_open.find(CALL_CLOSE) else {
            // Unterminated envelope: keep the remainder verbatim and stop.
            cleaned.push_str(&rest[open_rel..]);
            rest = "";
            break;
        };
        parse_invokes(&after_open[..close_rel], &mut tool_calls);
        rest = &after_open[close_rel + CALL_CLOSE.len()..];
    }
    cleaned.push_str(rest);

    if tool_calls.is_empty() {
        None
    } else {
        Some((tool_calls, cleaned))
    }
}

/// Parse each `<｜DSML｜ invoke …>…</｜DSML｜ invoke>` inside one envelope.
fn parse_invokes(inner: &str, out: &mut Vec<ToolCall>) {
    let mut pos = 0;
    while let Some(rel) = inner[pos..].find(INVOKE_OPEN) {
        let invoke_start = pos + rel;
        let Some(tag_rel) = inner[invoke_start..].find('>') else {
            break;
        };
        let tag_end = invoke_start + tag_rel;
        let Some(name) = extract_attr(&inner[invoke_start..=tag_end], "name") else {
            pos = tag_end + 1;
            continue;
        };
        let name = name.to_string();
        let body_start = tag_end + 1;
        let Some(close_rel) = inner[body_start..].find(INVOKE_CLOSE) else {
            break;
        };
        let body_end = body_start + close_rel;
        let args = parse_params(&inner[body_start..body_end]);
        out.push(make_tool_call(&name, args));
        pos = body_end + INVOKE_CLOSE.len();
    }
}

/// Parse the `<｜DSML｜ parameter …>value</｜DSML｜ parameter>` children of one invoke.
fn parse_params(body: &str) -> serde_json::Map<String, serde_json::Value> {
    let mut args = serde_json::Map::new();
    let mut pos = 0;
    while let Some(rel) = body[pos..].find(PARAM_OPEN) {
        let param_start = pos + rel;
        let Some(tag_rel) = body[param_start..].find('>') else {
            break;
        };
        let tag_end = param_start + tag_rel;
        let Some(name) = extract_attr(&body[param_start..=tag_end], "name") else {
            pos = tag_end + 1;
            continue;
        };
        let name = name.to_string();
        let value_start = tag_end + 1;
        let Some(close_rel) = body[value_start..].find(PARAM_CLOSE) else {
            break;
        };
        let value = &body[value_start..value_start + close_rel];
        args.insert(name, serde_json::Value::String(value.to_string()));
        pos = value_start + close_rel + PARAM_CLOSE.len();
    }
    args
}

/// Pull a double-quoted attribute value out of a tag, e.g. `name="run_terminal_command"`.
fn extract_attr<'a>(tag: &'a str, attr: &str) -> Option<&'a str> {
    let needle = format!("{attr}=\"");
    let start = tag.find(&needle)? + needle.len();
    let end = tag[start..].find('"')? + start;
    Some(&tag[start..end])
}

/// Synthesize a [`ToolCall`] with a fresh id and JSON-encoded arguments.
fn make_tool_call(name: &str, args: serde_json::Map<String, serde_json::Value>) -> ToolCall {
    ToolCall {
        id: std::sync::Arc::<str>::from(format!(
            "call_dsml_{}",
            uuid::Uuid::new_v4().simple()
        )),
        name: name.to_string(),
        arguments: std::sync::Arc::<str>::from(serde_json::Value::Object(args).to_string()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(text: &str) -> (Vec<ToolCall>, String) {
        parse_dsml_tool_calls(text).expect("expected a DSML envelope")
    }

    #[test]
    fn recovers_a_single_run_terminal_command() {
        let text = "<\u{FF5C}DSML\u{FF5C} calls>\n\
            <\u{FF5C}DSML\u{FF5C} invoke name=\"run_terminal_command\">\n\
            <\u{FF5C}DSML\u{FF5C} parameter name=\"command\" string=\"true\">echo hi</\u{FF5C}DSML\u{FF5C} parameter>\n\
            <\u{FF5C}DSML\u{FF5C} parameter name=\"description\" string=\"true\">Say hi</\u{FF5C}DSML\u{FF5C} parameter>\n\
            </\u{FF5C}DSML\u{FF5C} invoke>\n\
            </\u{FF5C}DSML\u{FF5C} calls>";
        let (calls, cleaned) = parse(text);
        assert_eq!(calls.len(), 1);
        assert_eq!(calls[0].name, "run_terminal_command");
        let args: serde_json::Value = serde_json::from_str(&calls[0].arguments).unwrap();
        assert_eq!(args["command"], "echo hi");
        assert_eq!(args["description"], "Say hi");
        assert!(calls[0].id.starts_with("call_dsml_"));
        assert_eq!(cleaned.trim(), "");
    }

    #[test]
    fn recovers_multiple_invokes() {
        let text = "<\u{FF5C}DSML\u{FF5C} calls>\n\
            <\u{FF5C}DSML\u{FF5C} invoke name=\"grep\">\n\
            <\u{FF5C}DSML\u{FF5C} parameter name=\"pattern\" string=\"true\">foo</\u{FF5C}DSML\u{FF5C} parameter>\n\
            </\u{FF5C}DSML\u{FF5C} invoke>\n\
            <\u{FF5C}DSML\u{FF5C} invoke name=\"read_file\">\n\
            <\u{FF5C}DSML\u{FF5C} parameter name=\"target_file\" string=\"true\">a.rs</\u{FF5C}DSML\u{FF5C} parameter>\n\
            </\u{FF5C}DSML\u{FF5C} invoke>\n\
            </\u{FF5C}DSML\u{FF5C} calls>";
        let (calls, _) = parse(text);
        assert_eq!(calls.len(), 2);
        assert_eq!(calls[0].name, "grep");
        assert_eq!(calls[1].name, "read_file");
        assert_ne!(calls[0].id, calls[1].id);
    }

    #[test]
    fn preserves_surrounding_prose() {
        let text = "Let me run that.\n\
            <\u{FF5C}DSML\u{FF5C} calls><\u{FF5C}DSML\u{FF5C} invoke name=\"grep\">\
            <\u{FF5C}DSML\u{FF5C} parameter name=\"pattern\" string=\"true\">x</\u{FF5C}DSML\u{FF5C} parameter>\
            </\u{FF5C}DSML\u{FF5C} invoke></\u{FF5C}DSML\u{FF5C} calls>\nDone.";
        let (calls, cleaned) = parse(text);
        assert_eq!(calls.len(), 1);
        assert!(cleaned.contains("Let me run that."));
        assert!(cleaned.contains("Done."));
        assert!(!cleaned.contains("DSML"));
    }

    #[test]
    fn returns_none_when_no_envelope() {
        assert!(parse_dsml_tool_calls("Just plain text, no tools here.").is_none());
    }

    #[test]
    fn returns_none_when_envelope_has_no_recognizable_invoke() {
        let text = "<\u{FF5C}DSML\u{FF5C} calls></\u{FF5C}DSML\u{FF5C} calls>";
        assert!(parse_dsml_tool_calls(text).is_none());
    }

    #[test]
    fn handles_command_containing_angle_brackets_and_pipes() {
        let cmd = "grep -rn \"int8\\|uchar\" zig/ | head -100 && find . -name '*.zig'";
        let text = format!(
            "<\u{FF5C}DSML\u{FF5C} calls><\u{FF5C}DSML\u{FF5C} invoke name=\"run_terminal_command\">\
             <\u{FF5C}DSML\u{FF5C} parameter name=\"command\" string=\"true\">{cmd}</\u{FF5C}DSML\u{FF5C} parameter>\
             </\u{FF5C}DSML\u{FF5C} invoke></\u{FF5C}DSML\u{FF5C} calls>"
        );
        let (calls, _) = parse(&text);
        assert_eq!(calls.len(), 1);
        let args: serde_json::Value = serde_json::from_str(&calls[0].arguments).unwrap();
        assert_eq!(args["command"], cmd);
    }

    #[test]
    fn unterminated_envelope_leaves_text_untouched() {
        let text = "prefix <\u{FF5C}DSML\u{FF5C} calls>incomplete";
        assert!(parse_dsml_tool_calls(text).is_none());
    }
}