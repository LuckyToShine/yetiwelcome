# nix-build      -> ./result/bin/yetiwelcome
# nix-shell      -> cargo build / cargo run
{ pkgs ? import <nixpkgs> { } }:

let
  inherit (pkgs) lib;
  # winit and the GPU renderer load these with dlopen at runtime.
  runtimeLibs = with pkgs; [ libxkbcommon wayland libGL libx11 libxcursor libxi libxrandr ];
in
pkgs.rustPlatform.buildRustPackage {
  pname = "yetiwelcome";
  version = "3.0.0";

  src = lib.fileset.toSource {
    root = ./.;
    fileset = lib.fileset.unions [ ./Cargo.toml ./Cargo.lock ./build.rs ./src ./ui ./lang ./usr ./etc ];
  };
  cargoLock.lockFile = ./Cargo.lock;

  nativeBuildInputs = with pkgs; [ pkg-config makeWrapper ];
  buildInputs = with pkgs; [ fontconfig ];

  postInstall = ''
    cp -r usr/share $out/
    mkdir -p $out/etc && cp -r etc/xdg $out/etc/
    wrapProgram $out/bin/yetiwelcome \
      --prefix LD_LIBRARY_PATH : ${lib.makeLibraryPath runtimeLibs} \
      --prefix PATH : ${lib.makeBinPath [ pkgs.xdg-utils ]}
  '';

  shellHook = ''
    export LD_LIBRARY_PATH=${lib.makeLibraryPath runtimeLibs}''${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}
  '';

  meta = {
    description = "Pantalla de bienvenida de Yeti Linux";
    homepage = "https://github.com/LuckyToShine/yetiwelcome";
    license = lib.licenses.gpl3Plus;
    mainProgram = "yetiwelcome";
    platforms = lib.platforms.linux;
  };
}
