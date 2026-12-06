//! `vexdom act <action> [json|@file|-]`: any offered action by name with its JSON input, and
//! `vexdom tools <action>`: one action's description and input.

use std::io::Read as _;
use std::process::ExitCode;

use serde_json::Value;
use vexdom_core::tools;

use super::fail;
use super::page::{Step, invoke, need};
use crate::mcp::host;

/// Actions with a command of their own, and why `act` sends the caller there.
const REDIRECTED: [(&str, &str); 3] = [
    (
        "bridge.diff",
        "INVALID_INPUT: diff runs as its own command: vexdom diff snapshot|screenshot|url …",
    ),
    (
        "bridge.state",
        "INVALID_INPUT: state runs as its own command: vexdom state save|load|show|list …",
    ),
    (
        "bridge.authSave",
        "INVALID_INPUT: save a login with vexdom auth save <name> --url <u> --username <u> --password-stdin, so the password stays off the command line",
    ),
];

/// What `act` offers: the extension's actions but those the Bridge keeps to itself or refuses a
/// control client, then the Bridge's own.
pub(super) fn offered() -> impl Iterator<Item = &'static Value> {
    tools::chromium()
        .tools
        .iter()
        .filter(|tool| {
            let name = tool.get("name").and_then(Value::as_str).unwrap_or("");
            !tools::DAEMON_INTERNAL_ACTIONS.contains(&name) && name != "page.checkSites"
        })
        .chain(tools::bridge().tools.iter())
}

fn offered_tool(action: &str) -> Option<&'static Value> {
    offered().find(|tool| tool.get("name").and_then(Value::as_str) == Some(action))
}

/// The offered action `name` stands for, or what to tell the caller.
pub(super) fn resolve(name: &str) -> Result<String, String> {
    let action = tools::resolve_action(name);
    if let Some((_, message)) = REDIRECTED
        .iter()
        .find(|(redirected, _)| action.as_deref() == Some(*redirected))
    {
        return Err((*message).to_owned());
    }
    if let Some(action) = action.filter(|action| offered_tool(action).is_some()) {
        return Ok(action);
    }
    let shorts: Vec<&str> = offered()
        .filter_map(|tool| tool.get("name").and_then(Value::as_str))
        .map(tools::short_name)
        .collect();
    Err(format!(
        "UNKNOWN_ACTION: There is no action \"{name}\". Closest: {}. vexdom tools <action> shows one's input.",
        host::closest(name, shorts, 3).join(", ")
    ))
}

/// `act <action> [json|@file|-]` as one call.
pub(super) fn act_step(words: &[&str]) -> Result<Step, String> {
    need(words, 1, "act <action> [json|@file|-]")?;
    let action = resolve(words[0])?;
    let text = match words.get(1) {
        None => "{}".to_owned(),
        Some(&"-") => {
            let mut text = String::new();
            std::io::stdin()
                .read_to_string(&mut text)
                .map_err(|error| format!("Could not read stdin: {error}"))?;
            text
        }
        Some(word) => match word.strip_prefix('@') {
            Some(path) => {
                std::fs::read_to_string(path).map_err(|_| format!("FILE_NOT_FOUND: {path}"))?
            }
            None => (*word).to_owned(),
        },
    };
    let input: Value =
        serde_json::from_str(&text).map_err(|error| format!("INVALID_INPUT: not JSON: {error}"))?;
    if !input.is_object() {
        return Err("INVALID_INPUT: the input must be a JSON object".into());
    }
    Ok(invoke(&action, input))
}

/// `tools <action>`: its description, whether it only reads, and its input. Needs no Bridge.
/// An action `act` sends elsewhere is described too, with where it runs.
pub(super) fn describe(name: &str) -> ExitCode {
    let redirected = tools::resolve_action(name).and_then(|action| {
        let (_, message) = REDIRECTED.iter().find(|(named, _)| *named == action)?;
        Some((offered_tool(&action)?, *message))
    });
    if let Some((tool, message)) = redirected {
        println!("{}\n{message}", host::describe_action(tool));
        return ExitCode::SUCCESS;
    }
    match resolve(name) {
        Ok(action) => {
            let tool = offered_tool(&action).expect("resolve returns an offered action");
            println!("{}", host::describe_action(tool));
            ExitCode::SUCCESS
        }
        Err(message) => fail(&message),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn act_resolves_offered_actions_and_redirects_own_commands() {
        assert_eq!(resolve("clickElement"), Ok("page.clickElement".to_owned()));
        assert_eq!(
            resolve("page_clickElement"),
            Ok("page.clickElement".to_owned())
        );
        assert!(resolve("flowList").is_ok_and(|action| action == "bridge.flowList"));
        assert!(resolve("diff").unwrap_err().contains("vexdom diff"));
        assert!(
            resolve("authSave")
                .unwrap_err()
                .contains("--password-stdin")
        );
        for hidden in ["snapshot", "readHtml", "checkSites", "handOff"] {
            assert!(
                resolve(hidden).unwrap_err().starts_with("UNKNOWN_ACTION"),
                "{hidden}"
            );
        }
        assert!(resolve("clikElement").unwrap_err().contains("clickElement"));
    }

    #[test]
    fn act_input_is_a_json_object() {
        assert_eq!(
            act_step(&["clickElement", r#"{"target":"e1"}"#]),
            Ok(invoke(
                "page.clickElement",
                serde_json::json!({"target": "e1"})
            ))
        );
        assert_eq!(
            act_step(&["findCaptcha"]),
            Ok(invoke("page.findCaptcha", serde_json::json!({})))
        );
        assert_eq!(
            act_step(&["clickElement", "[1]"]).unwrap_err(),
            "INVALID_INPUT: the input must be a JSON object"
        );
        assert!(
            act_step(&["clickElement", "{"])
                .unwrap_err()
                .starts_with("INVALID_INPUT: not JSON")
        );
        assert_eq!(
            act_step(&["clickElement", "@/definitely/not/here.json"]).unwrap_err(),
            "FILE_NOT_FOUND: /definitely/not/here.json"
        );
    }
}
