use std::sync::{Mutex, MutexGuard, OnceLock};

use git_iris::theme;
use opaline::{OpalineColor, Theme};

fn theme_lock() -> MutexGuard<'static, ()> {
    static LOCK: OnceLock<Mutex<()>> = OnceLock::new();
    LOCK.get_or_init(|| Mutex::new(())).lock().expect("lock")
}

fn base_theme() -> Theme {
    Theme::builder("Derived Test")
        .token("text.primary", OpalineColor::new(240, 240, 240))
        .token("text.muted", OpalineColor::new(120, 120, 120))
        .token("text.dim", OpalineColor::new(90, 90, 90))
        .token("accent.primary", OpalineColor::new(225, 53, 255))
        .token("accent.secondary", OpalineColor::new(128, 255, 234))
        .token("accent.tertiary", OpalineColor::new(255, 106, 193))
        .token("success", OpalineColor::new(80, 250, 123))
        .token("warning", OpalineColor::new(241, 250, 140))
        .token("error", OpalineColor::new(255, 99, 99))
        .token("info", OpalineColor::new(100, 200, 255))
        .build()
}

#[test]
fn theme_wrapper_derives_iris_specific_tokens_and_styles() {
    let _guard = theme_lock();
    let previous = theme::current();

    theme::set_theme(base_theme());
    let current = theme::current();

    assert_eq!(
        current.color("git.staged"),
        current.color(theme::names::tokens::SUCCESS)
    );
    assert_eq!(
        current.color("code.hash"),
        current.color(theme::names::tokens::ACCENT_TERTIARY)
    );
    assert_eq!(
        current.color("mode.inactive"),
        current.color(theme::names::tokens::TEXT_MUTED)
    );
    assert!(current.has_style("git_staged"));
    assert!(current.has_style("diff_removed"));
    assert!(current.has_style("commit_hash"));
    assert!(current.has_style("file_path"));
    assert!(current.has_style("mode_inactive"));

    theme::set_theme((*previous).clone());
}

/// Runs the real binary, because the config directory comes from the
/// environment. Only Linux reads it from `XDG_CONFIG_HOME`.
#[cfg(target_os = "linux")]
#[test]
fn user_themes_are_listed_once_and_load_by_their_listed_id() {
    let config = tempfile::tempdir().expect("temp dir");
    for (dir, stem, display) in [
        ("opaline", "shared_theme", "Shared Theme"),
        ("git-iris", "app_theme", "App Theme"),
    ] {
        let themes = config.path().join(dir).join("themes");
        std::fs::create_dir_all(&themes).expect("theme dir");
        std::fs::write(
            themes.join(format!("{stem}.toml")),
            format!("[meta]\nname = \"{display}\"\n"),
        )
        .expect("write theme");
    }
    let run = |args: &[&str]| {
        let output = std::process::Command::new(env!("CARGO_BIN_EXE_git-iris"))
            .args(args)
            .env("XDG_CONFIG_HOME", config.path())
            .env("NO_COLOR", "1")
            .output()
            .expect("run git-iris");
        String::from_utf8_lossy(&output.stdout).into_owned()
    };

    let listing = run(&["themes"]);
    for display in ["Shared Theme", "App Theme"] {
        let lines: Vec<&str> = listing.lines().filter(|l| l.contains(display)).collect();
        assert_eq!(lines.len(), 1, "{display} in:\n{listing}");

        let id = lines[0].split_whitespace().next().expect("id");
        let active = run(&["--theme", id, "themes"]);
        let line = active
            .lines()
            .find(|l| l.contains(display))
            .expect("still listed");
        assert!(line.contains("(active)"), "{id} did not load:\n{active}");
    }
}
