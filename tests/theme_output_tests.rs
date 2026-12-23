//! `--theme` recolors what the commands print.

use std::collections::HashSet;
use std::process::Command;

const THEME: &str = "nord";

/// Run git-iris in an empty directory, with color on and no config of its own.
fn run(args: &[&str]) -> String {
    let home = tempfile::tempdir().expect("temp dir");
    let output = Command::new(env!("CARGO_BIN_EXE_git-iris"))
        .args(["--theme", THEME])
        .args(args)
        .current_dir(home.path())
        .env("HOME", home.path())
        .env("XDG_CONFIG_HOME", home.path())
        .env("CLICOLOR_FORCE", "1")
        .env("COLORTERM", "truecolor")
        .env("TERM", "xterm-256color")
        .env_remove("NO_COLOR")
        .output()
        .expect("git-iris should run");
    assert!(output.status.success(), "{output:?}");
    String::from_utf8(output.stdout).expect("UTF-8 output")
}

/// Every foreground color code in the output, such as `38;2;136;192;208`.
fn colors(output: &str) -> HashSet<String> {
    output
        .split("\u{1b}[")
        .skip(1)
        .filter_map(|chunk| chunk.split_once('m'))
        .map(|(codes, _)| codes.trim_start_matches("1;").trim_start_matches("3;"))
        .filter(|codes| !matches!(*codes, "0" | "1" | "3"))
        .map(ToOwned::to_owned)
        .collect()
}

fn assert_theme_colors(args: &[&str]) {
    let theme = opaline::load_by_name(THEME).expect("builtin theme");
    let allowed: HashSet<String> = opaline::names::tokens::ALL
        .iter()
        .map(|token| {
            let color = theme.color(token);
            format!("38;2;{};{};{}", color.r, color.g, color.b)
        })
        .collect();

    let output = run(args);
    let used = colors(&output);
    assert!(!used.is_empty(), "no color in {output}");
    let foreign: Vec<_> = used.difference(&allowed).collect();
    assert!(foreign.is_empty(), "{foreign:?} in {output:?}");
}

#[test]
fn preset_list_uses_only_theme_colors() {
    assert_theme_colors(&["list-presets"]);
}

#[test]
fn project_config_uses_only_theme_colors() {
    assert_theme_colors(&["project-config", "--print"]);
}
