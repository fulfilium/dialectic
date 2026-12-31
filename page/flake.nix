{
  description = "A dialectic store in a browser: what we believe, why, and what to test next";

  # Prosopon by commit: its source, its generated contract and its toolchain come from this input, and its crates from the
  # same commit in Cargo.toml. Bump the two together.
  inputs = {
    prosopon.url = "github:fulfilium/prosopon/2ccf1256b3aa1c1f587ab7a188291a0ccbf6233f";
    nixpkgs.follows = "prosopon/nixpkgs";
    flake-utils.follows = "prosopon/flake-utils";
    crane.follows = "prosopon/crane";
  };

  outputs = { self, prosopon, nixpkgs, flake-utils, crane }:
    flake-utils.lib.eachDefaultSystem (system:
      let
        pkgs = import nixpkgs { inherit system; };
        inherit (nixpkgs) lib;
        craneLib = crane.mkLib pkgs;

        # The page's crate reads the library beside it, whose manifest inherits from the workspace's.
        common = {
          pname = "dialectic-page";
          version = "0";
          src = lib.fileset.toSource {
            root = ../.;
            fileset = lib.fileset.unions [
              ../Cargo.toml
              ../core
              ../cli
              ../examples
              ./Cargo.toml
              ./Cargo.lock
              ./rustfmt.toml
              ./src
              ./tests
              ./web
              ./example
            ];
          };
          cargoVendorDir = craneLib.vendorCargoDeps { cargoLock = ./Cargo.lock; };
          cargoArtifacts = null;
          doInstallCargoArtifacts = false;
          strictDeps = true;
          preBuild = "cd page";
        };

        wasm = craneLib.mkCargoDerivation (common // {
          pname = "dialectic-page-wasm";
          nativeBuildInputs = [ pkgs.lld pkgs.wasm-bindgen-cli_0_2_127 pkgs.binaryen ];
          buildPhaseCargoCommand = "cargo build --locked --profile wasm-release --target wasm32-unknown-unknown --lib";
          installPhaseCommand = ''
            wasm-bindgen --target web --out-dir "$out/web" --out-name page target/wasm32-unknown-unknown/wasm-release/dialectic_page.wasm
            wasm-opt -Oz --enable-bulk-memory --enable-bulk-memory-opt --enable-sign-ext --enable-nontrapping-float-to-int \
              --enable-mutable-globals --enable-multivalue --enable-reference-types -o "$out/web/page_bg.wasm" "$out/web/page_bg.wasm"
          '';
        });

        # The page as Prosopon builds one, with the worked example as the store beside it.
        page = prosopon.lib.${system}.pageOf {
          name = "dialectic";
          src = ./web;
          module = "page";
          inherit wasm;
          assets = lib.fileset.toSource { root = ./example; fileset = ./example/store; };
        };
      in
      {
        packages.default = page;

        # `nix run ./page#carry -- STORE OUT` writes the page into OUT with the store STORE inside it.
        apps.carry = {
          type = "app";
          program = "${pkgs.writeShellScript "dialectic-page-carry" ''
            exec ${pkgs.nodejs_24}/bin/node ${./carry.mjs} ${page} "$@"
          ''}";
        };

        # `nix run ./page` serves the page with the example; `nix run ./page -- DIR` serves another built page.
        apps.default = {
          type = "app";
          program = "${pkgs.writeShellScript "dialectic-page-serve" ''
            exec ${pkgs.nodejs_24}/bin/node ${prosopon}/web/serve.mjs "''${1:-${page}}" "''${2:-8790}"
          ''}";
        };

        # Nixpkgs has Chromium for Linux alone, so the journey is checked there.
        checks = {
          inherit page;
          scene = craneLib.mkCargoDerivation (common // {
            pname = "dialectic-page-scene";
            nativeBuildInputs = [ pkgs.rustfmt pkgs.clippy ];
            buildPhaseCargoCommand = ''
              cargo fmt --check
              cargo clippy --locked --all-targets -- -D warnings
              cargo test --locked
            '';
            installPhaseCommand = "touch $out";
          });
        } // lib.optionalAttrs pkgs.stdenv.isLinux {
          journey = pkgs.runCommand "dialectic-page-journey"
            {
              nativeBuildInputs = [ pkgs.esbuild pkgs.typescript pkgs.nodejs_24 pkgs.chromium ];
              DIALECTIC_PAGE = page;
              FONTCONFIG_FILE = pkgs.makeFontsConf { fontDirectories = [ pkgs.dejavu_fonts.minimal ]; };
            } ''
            export HOME="$PWD" PROSOPON_E2E_SHOTS="$PWD/shots"
            mkdir -p e2e src/prosopon
            cp -r ${prosopon}/web/harness ${prosopon}/web/tsconfig.json .
            # What the harness takes from the framework: how long a thing stands before a press on it is taken.
            cp ${prosopon}/web/src/prosopon/{stay,control}.ts src/prosopon/
            cp ${./tests/journey.test.ts} e2e/journey.test.ts
            tsc -p .
            esbuild e2e/journey.test.ts --bundle --platform=node --format=esm --target=es2022 --outfile=journey.mjs
            node --test journey.mjs
            touch $out
          '';
        };
      }
    );
}
