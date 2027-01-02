{
  description = "A dialectic store in a browser: what we found, what we believe, why, and what to test next";

  # Prosopon by commit: its source, its generated contract and its toolchain come from this input, and its crates from the
  # same commit in Cargo.toml. Bump the two together.
  inputs = {
    prosopon.url = "github:fulfilium/prosopon/49211497d54b98855e742aaf7243b2919a0adcdc";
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
              ./app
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

        # A program's module for the browser, of the crate `crate`, whose module is `module`.
        wasmOf = { crate, module }: craneLib.mkCargoDerivation (common // {
          pname = "${crate}-wasm";
          nativeBuildInputs = [ pkgs.lld pkgs.wasm-bindgen-cli_0_2_127 pkgs.binaryen ];
          buildPhaseCargoCommand = "cargo build --locked -p ${crate} --profile wasm-release --target wasm32-unknown-unknown --lib";
          installPhaseCommand = ''
            wasm-bindgen --target web --out-dir "$out/web" --out-name ${module} target/wasm32-unknown-unknown/wasm-release/${lib.replaceStrings [ "-" ] [ "_" ] crate}.wasm
            wasm-opt -Oz --enable-bulk-memory --enable-bulk-memory-opt --enable-sign-ext --enable-nontrapping-float-to-int \
              --enable-mutable-globals --enable-multivalue --enable-reference-types -o "$out/web/${module}_bg.wasm" "$out/web/${module}_bg.wasm"
          '';
        });

        # A program's page as Prosopon builds one: its own files from `web`, the fetching of a store from `app/web`, and the
        # worked example as the store beside it.
        pageOf = { name, web, wasm, module }: prosopon.lib.${system}.pageOf {
          inherit name module wasm;
          src = pkgs.runCommand "${name}-web" { } "mkdir $out; cp ${web}/* ${./app/web}/* $out/";
          assets = lib.fileset.toSource { root = ./example; fileset = lib.fileset.unions [ ./example/store ./example/things ]; };
        };

        page = pageOf {
          name = "dialectic";
          web = ./web;
          module = "page";
          wasm = wasmOf { crate = "dialectic-page"; module = "page"; };
        };

        # Another program, which puts the claims beside a text of its own (`tests/neighbour`).
        neighbour = pageOf {
          name = "neighbour";
          web = ./tests/neighbour/web;
          module = "notes";
          wasm = wasmOf { crate = "neighbour"; module = "notes"; };
        };

        # A journey through built pages in a browser of a phone's size and of a screen's.
        journeyOf = name: pages: test: pkgs.runCommand "dialectic-${name}"
          ({
            nativeBuildInputs = [ pkgs.esbuild pkgs.typescript pkgs.nodejs_24 pkgs.chromium ];
            FONTCONFIG_FILE = pkgs.makeFontsConf { fontDirectories = [ pkgs.dejavu_fonts.minimal ]; };
          } // pages)
          ''
            export HOME="$PWD" PROSOPON_E2E_SHOTS="$PWD/shots"
            mkdir e2e
            cp -r ${prosopon}/web/harness ${prosopon}/web/tsconfig.json .
            cp ${test} e2e/journey.test.ts
            tsc -p .
            esbuild e2e/journey.test.ts --bundle --platform=node --format=esm --target=es2022 --outfile=journey.mjs
            node --test journey.mjs
            mkdir -p $out && cp -r shots/. $out/ 2>/dev/null || true
          '';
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
              cargo fmt --check -p dialectic-page -p dialectic-app -p neighbour
              cargo clippy --locked --workspace --all-targets -- -D warnings
              RUSTDOCFLAGS="-D warnings" cargo doc --locked --workspace --no-deps
              cargo test --locked --workspace
            '';
            installPhaseCommand = "touch $out";
          });
        } // lib.optionalAttrs pkgs.stdenv.isLinux {
          journey = journeyOf "page-journey" { DIALECTIC_PAGE = page; } ./tests/journey.test.ts;
          neighbour = journeyOf "neighbour-journey" { NEIGHBOUR_PAGE = neighbour; } ./tests/neighbour/journey.test.ts;
        };
      }
    );
}
