inputs:
inputs.flake-parts.lib.mkFlake { inherit inputs; } (
  {
    withSystem,
    flake-parts-lib,
    lib,
    config,
    ...
  }:
  {
    systems = import inputs.systems.outPath;

    imports = [
      inputs.flake-file.flakeModules.default
    ];

    flake-file = {
      nixConfig = {
        commit-lockfile-summary = "chore(flake): update `flake.lock`";
        extra-experimental-features = [
          "pipe-operators"
        ];
      };

      inputs = {
        systems = {
          url = "github:nix-systems/default";
        };

        nixpkgs = {
          url = "github:nixos/nixpkgs/nixos-unstable";
        };

        flake-file = {
          url = "github:denful/flake-file";
        };

        flake-parts = {
          url = "github:hercules-ci/flake-parts";
          inputs.nixpkgs-lib.follows = "nixpkgs";
        };

        rust-overlay = {
          url = "github:oxalica/rust-overlay";
          inputs.nixpkgs.follows = "nixpkgs";
        };
      };
    };

    perSystem =
      {
        pkgs,
        system,
        inputs',
        self',
        ...
      }:
      let
        inherit (pkgs) lib;

        pkgsWithRust = import inputs.nixpkgs {
          inherit system;
          overlays = [ inputs.rust-overlay.overlays.default ];
        };

        rustToolchain = pkgsWithRust.rust-bin.nightly.latest.default;

        rustPlatform = pkgsWithRust.makeRustPlatform {
          rustc = rustToolchain;
          cargo = rustToolchain;
        };

        cargoToml = lib.importTOML ./Cargo.toml;
        version = cargoToml.package.version;

        src =
          let
            fs = lib.fileset;
            s = ./.;
          in
          fs.toSource {
            root = s;
            fileset = fs.unions [
              (s + /src)
              (s + /tests)
              (s + /Cargo.toml)
              (s + /Cargo.lock)
              (s + /.rustfmt.toml)
            ];
          };

        hast = rustPlatform.buildRustPackage {
          pname = cargoToml.package.name;
          inherit version src;
          cargoLock.lockFile = ./Cargo.lock;
          enableParallelBuildingByDefault = true;

          meta = {
            description = cargoToml.package.description;
            license = lib.licenses.eupl12;
            maintainers = [ "reo101" ];
          };
        };
      in
      {
        formatter = pkgs.nixfmt;

        packages = {
          hast = hast;
          default = hast;
        };
        checks = {
          hast = hast;

          format =
            pkgs.runCommand "check-format"
              {
                nativeBuildInputs = [
                  rustToolchain
                  pkgs.nixfmt-rfc-style
                ];
              }
              ''
                cargo fmt --manifest-path ${src}/Cargo.toml -- --check
                ${lib.getExe pkgs.nixfmt-rfc-style} --check ${./flake.nix} ${./outputs.nix}
                touch $out
              '';
        };

        devShells.default = pkgsWithRust.mkShell {
          inputsFrom = [ hast ];
          packages = [
            rustToolchain
            pkgsWithRust.nil
            pkgsWithRust.nixfmt-rfc-style
          ];
        };
      };
  }
)
