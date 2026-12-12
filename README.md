# yetiwelcome

The welcome screen of [Yeti Linux](https://luckytoshine.github.io/yetilinux/), a free NixOS-based system with KDE Plasma 6 for school computer labs. It is a Rust rewrite of Linux Mint's [mintwelcome](https://github.com/linuxmint/mintwelcome), built with [Slint](https://slint.dev). It opens in Spanish, like the Yeti Linux website, and also speaks English.

## Screenshots

All in Spanish, the default language, at 940×820 so every page fits in one shot.

**Bienvenida (Welcome).** Version badge from `/etc/os-release` (these shots were taken on a NixOS dev machine) and the "¡Empecemos!" button that opens First Steps.

![Bienvenida](screenshots/1-bienvenida.png)

**Primeros pasos (First Steps).** Save work before shutdown (the session lives in RAM), desktop theme, System Settings, class software, and how staff install software and roll back.

![Primeros pasos](screenshots/2-primeros-pasos.png)

**Documentación (Documentation).** How Yeti Linux works, the team blog, the KDE Plasma guide and the NixOS manual.

![Documentación](screenshots/3-documentacion.png)

**Ayuda (Help).** Contact the BETA team or the NixOS forum.

![Ayuda](screenshots/4-ayuda.png)

**Contribuir (Contribute).** The project on GitHub.

![Contribuir](screenshots/5-contribuir.png)

## Behavior

- Spanish by default, whatever the system locale. The ES / EN switch at the bottom left changes the language live; `yetiwelcome --lang en` starts in English. The Spanish text is written in `ui/yetiwelcome.slint` inside `@tr(...)`, and `lang/en/LC_MESSAGES/yetiwelcome.po` holds the English; both are compiled into the binary.
- The Theme and System Settings steps appear only when `XDG_CURRENT_DESKTOP` contains `KDE`.
- Buttons open links with `xdg-open` and start `dolphin`, `systemsettings kcm_lookandfeel` or `systemsettings`.
- Unchecking "Mostrar esta ventana al iniciar" creates `$XDG_CONFIG_HOME/yetiwelcome/norun.flag` (default `~/.config`). The autostart entry runs `yetiwelcome --autostart`, which exits at once when that file exists. Started by hand, the window always opens. On a Yeti Linux lab machine `/home` is `tmpfs`, so the file is gone after every shutdown and the window comes back on the next boot.

## Build

```sh
nix-shell --run 'cargo run'     # development
nix-build                       # package: bin, .desktop files, icon, autostart entry
```

To install on a Yeti Linux machine, add the package to `environment.systemPackages`. NixOS links its `etc/xdg/autostart` entry, so the window opens at login.

## License

GPL-3.0-or-later, as mintwelcome (© 2009-2014 Clement Lefebvre). Slint is used under its GPLv3 option.
