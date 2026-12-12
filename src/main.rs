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
    let (name, version) = os_release(&fs::read_to_string("/etc/os-release").unwrap_or_default());
    ui.set_version(format!("{name} {version}").trim().into());
    ui.set_edition(format!("KDE Plasma 6 · {}", arch_label(env::consts::ARCH)).into());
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

fn arch_label(arch: &str) -> &'static str {
    match arch {
        "x86_64" | "aarch64" => "64 bits",
        _ => "32 bits",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_os_release() {
        let text =
            "PRETTY_NAME=\"Yeti Linux 25.11\"\nNAME=\"Yeti Linux\"\nVERSION_ID='25.11'\nID=nixos\n";
        assert_eq!(os_release(text), ("Yeti Linux".into(), "25.11".into()));
        assert_eq!(os_release(""), ("Yeti Linux".into(), String::new()));
    }

    #[test]
    fn labels_architecture() {
        assert_eq!(arch_label("x86_64"), "64 bits");
        assert_eq!(arch_label("aarch64"), "64 bits");
        assert_eq!(arch_label("x86"), "32 bits");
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
