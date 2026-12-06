//! The CLI guide for coding agents, version-matched to this binary: `vexdom skills get` prints the
//! core guide and its references, and `vexdom skills install` writes the stub `SKILL.md` that points
//! an agent at it.

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use vexdom_core::paths;
use vexdom_core::skills::{CLI_STUB_MARKER, SKILL_FILE};

use super::Args;
use crate::mcp::host;

const STUB: &str = include_str!("../../assets/cli-skill/STUB.md");
const CORE: &str = include_str!("../../assets/cli-skill/core.md");

/// Name, what it covers (the `skills get` index and Tab completion), body.
const REFERENCES: &[(&str, &str, &str)] = &[
    (
        "snapshot-refs",
        "refs, deltas, frames, locators, picking an element",
        include_str!("../../assets/cli-skill/references/snapshot-refs.md"),
    ),
    (
        "read",
        "page text, outlines, URLs without a tab, screenshots",
        include_str!("../../assets/cli-skill/references/read.md"),
    ),
    (
        "batch",
        "several steps in one call",
        include_str!("../../assets/cli-skill/references/batch.md"),
    ),
    (
        "webmcp",
        "a site's own tools",
        include_str!("../../assets/cli-skill/references/webmcp.md"),
    ),
    (
        "navigation",
        "tabs, windows, frames, waits, SPA routes",
        include_str!("../../assets/cli-skill/references/navigation.md"),
    ),
    (
        "storage",
        "cookies, local/session storage, clipboard",
        include_str!("../../assets/cli-skill/references/storage.md"),
    ),
    (
        "input",
        "raw keys, mouse, trusted input, text selection",
        include_str!("../../assets/cli-skill/references/input.md"),
    ),
    (
        "code",
        "run JavaScript, init scripts",
        include_str!("../../assets/cli-skill/references/code.md"),
    ),
    (
        "downloads",
        "capture and list downloads",
        include_str!("../../assets/cli-skill/references/downloads.md"),
    ),
    (
        "drag",
        "drag and drop, sliders, canvas strokes",
        include_str!("../../assets/cli-skill/references/drag.md"),
    ),
    (
        "network",
        "mock/block requests, HAR, request bodies",
        include_str!("../../assets/cli-skill/references/network.md"),
    ),
    (
        "emulation",
        "viewport, device, geo, offline, headers, media",
        include_str!("../../assets/cli-skill/references/emulation.md"),
    ),
    (
        "dialogs",
        "alert, confirm, prompt, leave-page",
        include_str!("../../assets/cli-skill/references/dialogs.md"),
    ),
    (
        "capture",
        "PDF, video of the tab",
        include_str!("../../assets/cli-skill/references/capture.md"),
    ),
    (
        "devtools",
        "trace, profile, vitals, React, accessibility audit",
        include_str!("../../assets/cli-skill/references/devtools.md"),
    ),
    (
        "diagnostics",
        "console errors, exceptions, failed requests",
        include_str!("../../assets/cli-skill/references/diagnostics.md"),
    ),
    (
        "flows",
        "record a task once, rerun it as requests",
        include_str!("../../assets/cli-skill/references/flows.md"),
    ),
    (
        "auth",
        "saved logins",
        include_str!("../../assets/cli-skill/references/auth.md"),
    ),
    (
        "state",
        "save/restore cookies+storage, compare pages",
        include_str!("../../assets/cli-skill/references/state.md"),
    ),
    (
        "captcha",
        "human checks: reCAPTCHA, hCaptcha, Turnstile",
        include_str!("../../assets/cli-skill/references/captcha.md"),
    ),
    (
        "theming",
        "colours, contrast, dark mode",
        include_str!("../../assets/cli-skill/references/theming.md"),
    ),
    (
        "monitoring",
        "watch long uploads/builds, timers",
        include_str!("../../assets/cli-skill/references/monitoring.md"),
    ),
];

const CORE_SUMMARY: &str = "start here: the loop, targets, waits, output, safety";

/// The agents `skills install` knows: id, and its folder under the home directory.
const AGENTS: [(&str, &str); 3] = [
    ("claude", ".claude"),
    ("codex", ".codex"),
    ("omp", ".omp/agent"),
];

/// Every topic `skills get` serves, `core` first, with what it covers.
pub(super) fn topics() -> Vec<(&'static str, &'static str)> {
    std::iter::once(("core", CORE_SUMMARY))
        .chain(
            REFERENCES
                .iter()
                .map(|(name, summary, _)| (*name, *summary)),
        )
        .collect()
}

fn body(name: &str) -> Option<&'static str> {
    if name == "core" {
        return Some(CORE);
    }
    REFERENCES
        .iter()
        .find(|(topic, _, _)| *topic == name)
        .map(|(_, _, body)| *body)
}

/// `skills get [name…] [--full]`.
pub(super) fn get(args: &Args) -> ExitCode {
    let positional = args.positional();
    let named = positional.get(1..).unwrap_or_default();
    if args.flag("--full") {
        let bodies: Vec<&str> = std::iter::once(CORE)
            .chain(REFERENCES.iter().map(|(_, _, body)| *body))
            .collect();
        print_bodies(&bodies);
        return ExitCode::SUCCESS;
    }
    if named.is_empty() {
        for (name, summary) in topics() {
            println!("{name} — {summary}");
        }
        println!(
            "Load one: vexdom skills get <name> (several: vexdom skills get network storage; everything: vexdom skills get --full)"
        );
        return ExitCode::SUCCESS;
    }
    let mut bodies = Vec::with_capacity(named.len());
    for name in named {
        match body(name) {
            Some(body) => bodies.push(body),
            None => {
                let near = host::closest(name, topics().into_iter().map(|(topic, _)| topic), 3);
                eprintln!(
                    "Unknown topic \"{name}\". Closest: {}. vexdom skills get lists them.",
                    near.join(", ")
                );
                return ExitCode::FAILURE;
            }
        }
    }
    print_bodies(&bodies);
    ExitCode::SUCCESS
}

fn print_bodies(bodies: &[&str]) {
    let joined: Vec<&str> = bodies.iter().map(|body| body.trim_end()).collect();
    println!("{}", joined.join("\n\n---\n\n"));
}

/// The skills folder of one agent.
fn agent_dir(home: &Path, root: &str) -> PathBuf {
    home.join(root).join("skills")
}

/// Where `skills install` writes: the `--agent`s and `--dir`, or every agent found.
fn targets(args: &Args) -> Result<Vec<PathBuf>, String> {
    let home = paths::home_dir();
    let mut targets = Vec::new();
    for id in args.values("--agent") {
        let (_, root) = AGENTS
            .iter()
            .find(|(agent, _)| *agent == id)
            .ok_or_else(|| format!("Unknown agent \"{id}\": use claude, codex or omp"))?;
        targets.push(agent_dir(&home, root));
    }
    if let Some(dir) = args.value("--dir") {
        targets.push(PathBuf::from(dir));
    }
    if targets.is_empty() && !args.flag("--agent") && !args.flag("--dir") {
        targets = AGENTS
            .iter()
            .filter(|(_, root)| home.join(root).is_dir())
            .map(|(_, root)| agent_dir(&home, root))
            .collect();
    }
    if targets.is_empty() {
        return Err("No agent folder found (~/.claude, ~/.codex, ~/.omp/agent). Pass --agent claude|codex|omp or --dir <path>.".into());
    }
    Ok(targets)
}

/// What became of one target.
enum Installed {
    Wrote,
    Unchanged,
    Skipped,
}

fn install_one(file: &Path, force: bool) -> std::io::Result<Installed> {
    // A link or a device is never written through or read, even with --force.
    if let Ok(meta) = std::fs::symlink_metadata(file)
        && !meta.is_file()
    {
        return Err(std::io::Error::other("not a regular file"));
    }
    match std::fs::read_to_string(file) {
        Ok(existing) if existing == STUB => return Ok(Installed::Unchanged),
        Ok(existing) if !existing.contains(CLI_STUB_MARKER) && !force => {
            return Ok(Installed::Skipped);
        }
        // Not valid UTF-8 is not ours either.
        Err(error) if error.kind() == std::io::ErrorKind::InvalidData && !force => {
            return Ok(Installed::Skipped);
        }
        _ => {}
    }
    if let Some(parent) = file.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(file, STUB)?;
    Ok(Installed::Wrote)
}

/// `skills install [--agent id]… [--dir DIR] [--force]`.
pub(super) fn install(args: &Args) -> ExitCode {
    let targets = match targets(args) {
        Ok(targets) => targets,
        Err(message) => return super::fail(&message),
    };
    let force = args.flag("--force");
    let (mut landed, mut failed) = (false, false);
    for target in targets {
        let file = target.join("vexdom").join(SKILL_FILE);
        let path = file.display();
        match install_one(&file, force) {
            Ok(Installed::Unchanged) => {
                landed = true;
                println!("unchanged {path}");
            }
            Ok(Installed::Wrote) => {
                landed = true;
                println!("wrote {path}");
            }
            Ok(Installed::Skipped) => {
                failed = true;
                println!("skipped {path}: vexdom did not write it; --force replaces it");
            }
            Err(error) => {
                failed = true;
                println!("failed {path}: {error}");
            }
        }
    }
    if landed {
        println!(
            "Agents load it from their next session. The vexdom MCP server is now optional for them; removing it (claude mcp remove vexdom) saves its tool catalog in every session."
        );
    }
    if failed {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    }
}

/// The agents' `skills/vexdom` folders holding a stub `skills install` wrote; `--dir` ones are
/// not tracked.
pub(super) fn installed_stubs() -> Vec<PathBuf> {
    let home = paths::home_dir();
    AGENTS
        .iter()
        .map(|(_, root)| agent_dir(&home, root).join("vexdom"))
        .filter(|dir| {
            std::fs::read_to_string(dir.join(SKILL_FILE))
                .is_ok_and(|text| text.contains(CLI_STUB_MARKER))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use regex::Regex;

    /// Every guide file with its name.
    fn corpus() -> Vec<(&'static str, &'static str)> {
        [("STUB", STUB), ("core", CORE)]
            .into_iter()
            .chain(REFERENCES.iter().map(|(name, _, body)| (*name, *body)))
            .collect()
    }

    #[test]
    fn the_guide_stays_small() {
        assert!(STUB.len() <= 1_200, "STUB is {} bytes", STUB.len());
        assert!(CORE.len() <= 6_000, "core is {} bytes", CORE.len());
        for (name, _, body) in REFERENCES {
            assert!(body.len() <= 4_000, "{name} is {} bytes", body.len());
        }
    }

    #[test]
    fn the_guide_speaks_cli_only() {
        for (name, text) in corpus() {
            for banned in [
                "{\"do\"",
                "act {",
                "guide {",
                "snapshot {",
                "mcp__",
                "VEXDOM_RAW",
            ] {
                assert!(!text.contains(banned), "{name} contains {banned}");
            }
        }
        assert!(STUB.contains(CLI_STUB_MARKER));
        assert!(STUB.contains("vexdom skills get core"));
    }

    #[test]
    fn every_reference_is_unique_and_listed_in_core() {
        let mut names: Vec<&str> = REFERENCES.iter().map(|(name, _, _)| *name).collect();
        for name in &names {
            assert!(CORE.contains(name), "core does not list {name}");
        }
        assert!(!names.contains(&"core"), "core is not a reference");
        names.sort_unstable();
        let count = names.len();
        names.dedup();
        assert_eq!(names.len(), count, "reference names repeat");
    }

    #[test]
    fn every_command_and_action_the_guide_names_is_real() {
        let inline = Regex::new(r"`vexdom ([a-z][a-z0-9-]*)").unwrap();
        let fenced = Regex::new(r"^\s*vexdom ([a-z][a-z0-9-]*)").unwrap();
        let acted = Regex::new(r"vexdom act ([A-Za-z]+)").unwrap();
        let commands = super::super::completions::command_names();
        for (name, text) in corpus() {
            let mut words: Vec<&str> = inline
                .captures_iter(text)
                .map(|caps| caps.get(1).unwrap().as_str())
                .collect();
            let mut in_fence = false;
            for line in text.lines() {
                if line.trim_start().starts_with("```") {
                    in_fence = !in_fence;
                } else if in_fence && let Some(caps) = fenced.captures(line) {
                    words.push(caps.get(1).unwrap().as_str());
                }
            }
            for word in words {
                assert!(
                    commands.contains(&word) || word == "skills",
                    "{name} names the command \"vexdom {word}\", which does not exist"
                );
            }
            for caps in acted.captures_iter(text) {
                let action = caps.get(1).unwrap().as_str();
                assert!(
                    super::super::act::resolve(action).is_ok(),
                    "{name} names the action \"vexdom act {action}\", which act does not offer"
                );
            }
        }
    }
}
