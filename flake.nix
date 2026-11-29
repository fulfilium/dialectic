{
  description = "Dialectic: claims, predictions and evidence weighed into beliefs, with usefulness and prices in FPL";

  inputs = {
    nixpkgs.url = "github:nixos/nixpkgs/nixos-unstable";
    flake-utils.url = "github:numtide/flake-utils";
    crane.url = "github:ipetkov/crane";
  };

  outputs = { self, nixpkgs, flake-utils, crane }:
    flake-utils.lib.eachDefaultSystem (system:
      let
        inherit (nixpkgs) lib;
        pkgs = import nixpkgs { inherit system; };
        craneLib = crane.mkLib pkgs;

        # The version is read from the workspace manifest, so that it is written in one place.
        version =
          let
            line = lib.findFirst (lib.hasPrefix "version = ")
              (throw "flake.nix: no version line in Cargo.toml")
              (lib.splitString "\n" (builtins.readFile ./Cargo.toml));
          in
          lib.removeSuffix "\"" (lib.removePrefix "version = \"" line);

        # What a Rust build may see: the manifests, the sources and the examples the golden test reads. A change to
        # the README or the design note does not rebuild the crates.
        src = lib.fileset.toSource {
          root = ./.;
          fileset = lib.fileset.unions [
            ./Cargo.toml
            ./Cargo.lock
            ./rustfmt.toml
            ./core
            ./cli
            ./examples
          ];
        };

        common = {
          inherit src version;
          pname = "dialectic";
          strictDeps = true;
          cargoVendorDir = craneLib.vendorCargoDeps { cargoLock = ./Cargo.lock; };
        };

        # The dependency tree, built once from the manifests; every derivation below starts from it.
        cargoArtifacts = craneLib.buildDepsOnly (common // {
          buildPhaseCargoCommand = ''
            cargo check --locked --workspace --all-targets
            cargo test --locked --workspace --no-run
            cargo build --release --locked -p dialectic-cli
          '';
        });

        # The command line (`nix build`). Its tests ran in `checks.workspace`.
        dialectic = craneLib.buildPackage (common // {
          pname = "dialectic-cli";
          inherit cargoArtifacts;
          cargoExtraArgs = "--locked -p dialectic-cli";
          doCheck = false;
          meta = {
            description = "Read a dialectic tree and print its beliefs, open tests and forecast scores";
            license = lib.licenses.mit;
            mainProgram = "dialectic";
          };
        });
      in
      {
        packages.default = dialectic;

        checks = {
          # A check is a verdict, so it installs nothing. The same commands as `nix develop -c cargo ...` by hand:
          # the format, clippy with warnings denied over every target, the documentation with warnings denied, and
          # the tests.
          workspace = craneLib.mkCargoDerivation (common // {
            pname = "dialectic-workspace";
            inherit cargoArtifacts;
            nativeBuildInputs = [ pkgs.rustfmt pkgs.clippy ];
            buildPhaseCargoCommand = ''
              cargo fmt --all --check
              cargo clippy --locked --workspace --all-targets -- -D warnings
              RUSTDOCFLAGS="-D warnings" cargo doc --locked --workspace --no-deps
              cargo test --locked --workspace
            '';
            doInstallCargoArtifacts = false;
            installPhaseCommand = "touch $out";
          });

          # The design note compiles.
          design = pkgs.runCommand "dialectic-design" { nativeBuildInputs = [ pkgs.typst ]; } ''
            mkdir $out
            typst compile ${./docs/design.typ} $out/design.pdf
          '';

          # The flake itself is formatted.
          nix-format = pkgs.runCommand "dialectic-nix-format" { nativeBuildInputs = [ pkgs.nixpkgs-fmt ]; } ''
            nixpkgs-fmt --check ${./flake.nix}
            touch $out
          '';

          inherit dialectic;
        };

        # `nix develop`: the toolchain the checks use, Typst for the note, and the editor's server.
        devShells.default = pkgs.mkShell {
          packages = with pkgs; [ cargo rustc rustfmt clippy rust-analyzer typst nixpkgs-fmt ];
          RUST_BACKTRACE = "1";
        };
      });
}
