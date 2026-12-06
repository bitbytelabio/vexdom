//! The `vexdom` CLI as an agent runs it, stdout piped, against an in-process Bridge and a Rust fake
//! extension: sealed and slimmed output, one delta per batch, cut answers spilled to a file, `act`,
//! `tools <action>`, and the CLI guide (`skills get`, `skills install`).
#![allow(clippy::unwrap_used)]

mod support;

use std::cell::RefCell;
use std::path::Path;
use std::process::{Output, Stdio};
use std::rc::Rc;

use serde_json::{Value, json};
use support::fake_extension::{self, Canned};
use support::{paired_bridge, scratch};
use vexdom_core::skills::CLI_STUB_MARKER;

const CHECKOUT: &str = include_str!("../../crates/vexdom-snapshot/tests/fixtures/checkout.json");
const KEY: &str = "abcdefghijklmnopqrstuvwxyz0123456789";

/// One CLI run with stdout and stderr piped, and `env` on top of the scratch home.
async fn run(home: &Path, args: &[&str], env: &[(&str, &str)]) -> Output {
    tokio::process::Command::new(env!("CARGO_BIN_EXE_vexdom"))
        .args(args)
        .env("VEXDOM_HOME", home)
        .env("HOME", home)
        .env_remove("VEXDOM_RAW")
        .envs(env.iter().copied())
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output()
        .await
        .expect("vexdom runs")
}

fn out(output: &Output) -> String {
    String::from_utf8_lossy(&output.stdout).into_owned()
}

fn err(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

#[test]
fn agent_mode_cli_is_sealed_slim_and_spills_what_it_cuts() {
    let home = scratch("cli");
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap();
    tokio::task::LocalSet::new().block_on(&runtime, async move {
        let canned: fake_extension::Shared = Rc::new(RefCell::new(Canned::default()));
        let long = format!("{} TAILMARK", "x".repeat(25_000));
        {
            let mut page: Value = serde_json::from_str(CHECKOUT).unwrap();
            page["tabId"] = json!(7);
            let mut canned = canned.borrow_mut();
            canned.answers.insert("page.snapshot".into(), page);
            canned.answers.insert(
                "page.clickElement".into(),
                json!({"tag": "button", "role": "button", "selector": "#a > b", "text": "Pay",
                    "bounds": {"x": 1, "y": 2, "width": 3, "height": 4}, "submits": false}),
            );
            canned.answers.insert(
                "page.evaluate".into(),
                json!({"value": format!("token=sk-ant-api03-{KEY}")}),
            );
            canned
                .answers
                .insert("page.query".into(), json!({"value": long}));
        }
        let _daemon = paired_bridge(&canned).await;
        let snapshots = |canned: &fake_extension::Shared| {
            canned
                .borrow()
                .calls
                .iter()
                .filter(|(action, _)| action == "page.snapshot")
                .count()
        };

        let snapshot = run(&home, &["snapshot"], &[]).await;
        assert!(out(&snapshot).contains("[ref=e1]"), "{snapshot:?}");

        let click = run(&home, &["click", "@e1"], &[]).await;
        let text = out(&click);
        assert!(
            text.contains("\"text\":\"Pay\"") && text.contains("unchanged"),
            "{text}"
        );
        for echo in ["selector", "bounds", "\"tag\""] {
            assert!(
                !text.contains(echo),
                "agent mode drops the {echo} echo: {text}"
            );
        }

        let sealed = out(&run(&home, &["eval", "document.cookie"], &[]).await);
        assert!(!sealed.contains(KEY) && sealed.contains('⟦'), "{sealed}");
        let raw = out(&run(&home, &["eval", "document.cookie"], &[("VEXDOM_RAW", "1")]).await);
        assert!(raw.contains(KEY), "VEXDOM_RAW keeps the raw value: {raw}");

        let acted = run(&home, &["act", "clickElement", r#"{"target":"e1"}"#], &[]).await;
        assert!(acted.status.success(), "{acted:?}");
        assert!(out(&acted).contains("\"text\":\"Pay\""), "{acted:?}");
        let unknown = run(&home, &["act", "nope"], &[]).await;
        assert_eq!(unknown.status.code(), Some(1));
        assert!(
            err(&unknown).contains("UNKNOWN_ACTION") && err(&unknown).contains("Closest:"),
            "{unknown:?}"
        );
        let diff = run(&home, &["act", "diff"], &[]).await;
        assert_eq!(diff.status.code(), Some(1));
        assert!(err(&diff).contains("vexdom diff"), "{diff:?}");

        let before = snapshots(&canned);
        let batch = out(&run(&home, &["batch", "click @e1", "click @e1"], &[]).await);
        assert_eq!(
            snapshots(&canned),
            before + 1,
            "one delta per batch: {batch}"
        );
        assert_eq!(batch.matches("unchanged").count(), 1, "{batch}");

        let cut = out(&run(&home, &["snapshot", "--full", "--max-output", "40"], &[]).await);
        assert!(cut.contains("Read on with snapshot offset:"), "{cut}");

        // A cut answer names a file holding all of it.
        let got = out(&run(&home, &["get", "text", "@e1"], &[]).await);
        assert!(!got.contains("TAILMARK"), "cut at 20,000 chars");
        let spilled = got
            .lines()
            .find_map(|line| {
                let rest = line.strip_prefix("[full output (")?;
                let (_, path) = rest.split_once("): ")?;
                path.split_once("; grep it")
                    .map(|(path, _)| path.to_owned())
            })
            .unwrap_or_else(|| panic!("no spill note: {}", &got[got.len() - 300..]));
        assert!(
            std::fs::read_to_string(&spilled)
                .unwrap()
                .contains("TAILMARK"),
            "{spilled} holds the whole answer"
        );
        // Redirected to a file, the answer is not cut.
        let saved = home.join("got.txt");
        let to_file = tokio::process::Command::new(env!("CARGO_BIN_EXE_vexdom"))
            .args(["get", "text", "@e1"])
            .env("VEXDOM_HOME", &home)
            .env("HOME", &home)
            .env_remove("VEXDOM_RAW")
            .stdout(std::fs::File::create(&saved).unwrap())
            .status()
            .await
            .unwrap();
        assert!(to_file.success());
        let saved = std::fs::read_to_string(&saved).unwrap();
        assert!(
            saved.contains("TAILMARK") && !saved.contains("[truncated"),
            "a redirect keeps everything"
        );

        let described = out(&run(&home, &["tools", "clickElement"], &[]).await);
        assert!(
            described.starts_with("clickElement: ") && described.contains("read-only: no"),
            "{described}"
        );
        let manifest: Value =
            serde_json::from_str(&out(&run(&home, &["tools"], &[]).await)).unwrap();
        assert!(manifest.is_array());

        assert!(
            out(&run(&home, &["skills", "get", "core"], &[]).await).contains("vexdom snapshot")
        );
        assert!(
            out(&run(&home, &["skills", "get"], &[]).await)
                .contains("network — mock/block requests")
        );
        assert_eq!(
            run(&home, &["skills", "get", "nope"], &[])
                .await
                .status
                .code(),
            Some(1)
        );

        let sk = home.join("sk");
        let sk_arg = sk.to_str().unwrap();
        let wrote = out(&run(&home, &["skills", "install", "--dir", sk_arg], &[]).await);
        assert!(wrote.starts_with("wrote "), "{wrote}");
        let stub = std::fs::read_to_string(sk.join("vexdom/SKILL.md")).unwrap();
        assert!(stub.contains(CLI_STUB_MARKER));
        let again = out(&run(&home, &["skills", "install", "--dir", sk_arg], &[]).await);
        assert!(again.starts_with("unchanged "), "{again}");

        let sk2 = home.join("sk2");
        std::fs::create_dir_all(sk2.join("vexdom")).unwrap();
        std::fs::write(sk2.join("vexdom/SKILL.md"), "mine").unwrap();
        let sk2_arg = sk2.to_str().unwrap();
        let skipped = run(&home, &["skills", "install", "--dir", sk2_arg], &[]).await;
        assert_eq!(skipped.status.code(), Some(1));
        assert!(out(&skipped).starts_with("skipped "), "{skipped:?}");
        let forced = run(
            &home,
            &["skills", "install", "--dir", sk2_arg, "--force"],
            &[],
        )
        .await;
        assert!(out(&forced).starts_with("wrote "), "{forced:?}");

        std::fs::create_dir_all(home.join(".claude")).unwrap();
        let found = run(&home, &["skills", "install"], &[]).await;
        let claude = home.join(".claude/skills/vexdom/SKILL.md");
        assert!(found.status.success() && claude.is_file(), "{found:?}");
        let plan = out(&run(&home, &["uninstall", "--dry-run"], &[]).await);
        assert!(
            plan.contains("agent skill")
                && plan.contains(&home.join(".claude/skills/vexdom").display().to_string()),
            "{plan}"
        );
    });
}
