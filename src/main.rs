//! Pantalla de bienvenida de Yeti Linux.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::{env, fs, io};

slint::include_modules!();

fn main() -> Result<(), slint::PlatformError> {
    let flag = norun_flag();
    // The autostart entry passes --autostart; opening the app by hand always shows it.
    if env::args().any(|a| a == "--autostart") && flag.exists() {
        return Ok(());
    }

    let ui = MainWindow::new()?;
    // Spanish unless --lang en, whatever the system locale says.
    let lang = lang_arg(env::args());
    select_language(lang);
    ui.set_lang(lang.into());
    ui.on_language_selected(|lang| select_language(&lang));

    let (name, version) = os_release(&fs::read_to_string("/etc/os-release").unwrap_or_default());
    ui.set_version(format!("{name} {version}").trim().into());
    ui.set_bits(arch_bits(env::consts::ARCH));
    ui.set_plasma(env::var("XDG_CURRENT_DESKTOP").is_ok_and(|d| d.split(':').any(|d| d == "KDE")));
    ui.set_show_at_startup(!flag.exists());

    let actions = ui.global::<Actions>();
    actions.on_open_url(|url| spawn("xdg-open", &[url.as_str()]));
    actions.on_launch(|command| {
        let mut parts = command.split_whitespace();
        if let Some(program) = parts.next() {
            spawn(program, &parts.collect::<Vec<_>>());
        }
    });
    ui.on_show_at_startup_toggled(move |show| {
        if let Err(e) = set_show_at_startup(&flag, show) {
            eprintln!("yetiwelcome: {}: {e}", flag.display());
        }
    });

    ui.run()
}

/// The value after `--lang`: "en", or "es" (the default) for anything else.
fn lang_arg(args: impl IntoIterator<Item = String>) -> &'static str {
    let mut args = args.into_iter();
    while let Some(arg) = args.next() {
        if arg == "--lang" {
            return if args.next().as_deref() == Some("en") {
                "en"
            } else {
                "es"
            };
        }
    }
    "es"
}

/// Spanish is the source language of the .slint file, which Slint selects as "".
fn select_language(lang: &str) {
    let bundled = if lang == "en" { "en" } else { "" };
    if let Err(e) = slint::select_bundled_translation(bundled) {
        eprintln!("yetiwelcome: {lang}: {e}");
    }
}

fn spawn(program: &str, args: &[&str]) {
    if let Err(e) = Command::new(program).args(args).spawn() {
        eprintln!("yetiwelcome: {program}: {e}");
    }
}

/// `$XDG_CONFIG_HOME/yetiwelcome/norun.flag`, falling back to `~/.config`.
fn norun_flag() -> PathBuf {
    let config = env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .unwrap_or_else(|| PathBuf::from(env::var_os("HOME").unwrap_or_default()).join(".config"));
    config.join("yetiwelcome/norun.flag")
}

fn set_show_at_startup(flag: &Path, show: bool) -> io::Result<()> {
    if show {
        match fs::remove_file(flag) {
            Err(e) if e.kind() != io::ErrorKind::NotFound => Err(e),
            _ => Ok(()),
        }
    } else {
        if let Some(dir) = flag.parent() {
            fs::create_dir_all(dir)?;
        }
        fs::File::create(flag).map(drop)
    }
}

/// `NAME` and `VERSION_ID` from os-release(5) text; `NAME` defaults to "Yeti Linux".
fn os_release(text: &str) -> (String, String) {
    let field = |key: &str| {
        text.lines()
            .find_map(|l| l.strip_prefix(key)?.strip_prefix('='))
            .map(|v| v.trim().trim_matches(|c| c == '"' || c == '\'').to_owned())
            .unwrap_or_default()
    };
    let name = field("NAME");
    let name = if name.is_empty() {
        "Yeti Linux".to_owned()
    } else {
        name
    };
    (name, field("VERSION_ID"))
}

fn arch_bits(arch: &str) -> i32 {
    match arch {
        "x86_64" | "aarch64" => 64,
        _ => 32,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    #[test]
    fn reads_os_release() {
        let text =
            "PRETTY_NAME=\"Yeti Linux 25.11\"\nNAME=\"Yeti Linux\"\nVERSION_ID='25.11'\nID=nixos\n";
        assert_eq!(os_release(text), ("Yeti Linux".into(), "25.11".into()));
        assert_eq!(os_release(""), ("Yeti Linux".into(), String::new()));
    }

    #[test]
    fn counts_architecture_bits() {
        assert_eq!(arch_bits("x86_64"), 64);
        assert_eq!(arch_bits("aarch64"), 64);
        assert_eq!(arch_bits("x86"), 32);
    }

    #[test]
    fn lang_defaults_to_spanish() {
        let args = |a: &[&str]| lang_arg(a.iter().map(|s| s.to_string()));
        assert_eq!(args(&["yetiwelcome"]), "es");
        assert_eq!(args(&["yetiwelcome", "--lang", "en"]), "en");
        assert_eq!(args(&["yetiwelcome", "--autostart", "--lang", "es"]), "es");
        assert_eq!(args(&["yetiwelcome", "--lang", "fr"]), "es");
        assert_eq!(args(&["yetiwelcome", "--lang"]), "es");
    }

    /// Every `@tr` string in the UI (the Spanish text) has a non-empty English entry, and the
    /// .po file holds no entry the UI no longer uses.
    #[test]
    fn every_string_has_spanish_and_english() {
        let unquote = |s: &str| s.trim().trim_matches('"').to_owned();
        let mut english = HashMap::new();
        let mut msgid = None;
        for line in include_str!("../lang/en/LC_MESSAGES/yetiwelcome.po").lines() {
            if let Some(s) = line.strip_prefix("msgid ") {
                msgid = Some(unquote(s));
            } else if let Some(s) = line.strip_prefix("msgstr ") {
                english.insert(msgid.take().unwrap(), unquote(s));
            }
        }
        english.remove(""); // the header

        let ui = include_str!("../ui/yetiwelcome.slint");
        let spanish: Vec<&str> = ui
            .split("@tr(\"")
            .skip(1)
            .map(|s| &s[..s.find('"').unwrap()])
            .collect();
        assert!(
            spanish.len() >= 50,
            "found only {} @tr strings",
            spanish.len()
        );
        for es in &spanish {
            assert!(!es.trim().is_empty(), "empty Spanish string");
            let en = english
                .get(*es)
                .unwrap_or_else(|| panic!("no English for {es:?}"));
            assert!(!en.trim().is_empty(), "empty English for {es:?}");
        }
        for es in english.keys() {
            assert!(
                spanish.contains(&es.as_str()),
                "unused English entry {es:?}"
            );
        }
    }

    #[test]
    fn toggles_norun_flag() {
        let flag = env::temp_dir().join(format!(
            "yetiwelcome-test-{}/norun.flag",
            std::process::id()
        ));
        set_show_at_startup(&flag, false).unwrap();
        assert!(flag.exists());
        set_show_at_startup(&flag, true).unwrap();
        assert!(!flag.exists());
        set_show_at_startup(&flag, true).unwrap(); // already gone: still fine
        fs::remove_dir(flag.parent().unwrap()).unwrap();
    }
}
