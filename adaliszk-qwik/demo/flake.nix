{
  # Bootstrap scaffold: names the "qwik" binary for `nix develop` before the
  # real Runtime CLI exists (see ../source/bin/qwik.rs). Points at the
  # toolbox's own nix lib by relative path since this demo lives inside the
  # same repo, not a separate consumer.
  inputs = {
    nixpkgs.url = "github:nixos/nixpkgs?ref=nixos-unstable";
    toolbox.url = "path:../../nix";
    utils.url = "github:numtide/flake-utils";
  };
  outputs =
    { utils, toolbox, ... }:
    utils.lib.eachDefaultSystem (
      system:
      {
        devShells.default = toolbox.lib.mkDevShell {
          inherit system;
          binaries = [ "qwik" ];
        };
      }
    );
}
