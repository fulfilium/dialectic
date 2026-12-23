{
  description = "A dialectic store in a browser: what we believe, why, and what to test next";

  # Prosopon by commit: its source, its generated contract and its toolchain come from this input, and its crates from the
  # same commit in Cargo.toml. Bump the two together.
  inputs = {
    prosopon.url = "github:fulfilium/prosopon/1ca8433c63720b6e67ade2d4eac8bbdfd872ca26";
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
            wasm-bindgen --target web --out-dir "$out" --out-name page target/wasm32-unknown-unknown/wasm-release/dialectic_page.wasm
            wasm-opt -Oz --enable-bulk-memory --enable-bulk-memory-opt --enable-sign-ext --enable-nontrapping-float-to-int \
              --enable-mutable-globals --enable-multivalue --enable-reference-types -o "$out/page_bg.wasm" "$out/page_bg.wasm"
          '';
        });

        # The page with the worked example as the store beside it: its TypeScript is checked with Prosopon's and bundled,
        # and the look of Prosopon's parts is put into the page.
        page = pkgs.runCommand "dialectic-page" { nativeBuildInputs = [ pkgs.esbuild pkgs.typescript ]; } ''
          mkdir -p tree/src/page tree/src/prosopon tree/src/wire/generated $out
          cp ${./web}/*.ts tree/src/page/
          cp ${prosopon}/web/src/prosopon/*.ts tree/src/prosopon/
          cp ${prosopon.packages.${system}.prosopon-ts}/*.ts tree/src/wire/generated/
          cp ${prosopon}/web/tsconfig.json tree/
          (cd tree && tsc -p .)
          esbuild tree/src/page/main.ts --bundle --minify --format=esm --target=es2022 --external:./page.js --outfile=$out/main.js
          look=${prosopon}/web/src/prosopon
          sed -e "/^\/\* prosopon \*\/$/{r $look/tokens.css" -e "r $look/components.css" -e 'd}' ${./web}/index.html > $out/index.html
          cp ${wasm}/page.js ${wasm}/page_bg.wasm $out/
          cp -r ${./example/store} $out/store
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
        };
      }
    );
}
