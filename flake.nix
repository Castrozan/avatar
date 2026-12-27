{
  description = "A local voice avatar for AI agents, as Home Manager, NixOS and nix-darwin modules";

  inputs = {
    nixpkgs.url = "github:nixos/nixpkgs/nixos-26.05";
    crane.url = "github:ipetkov/crane";
  };

  outputs =
    {
      self,
      nixpkgs,
      crane,
    }:
    let
      supportedSystems = [
        "x86_64-linux"
        "aarch64-darwin"
        "aarch64-linux"
        "x86_64-darwin"
      ];
      forAllSystems = nixpkgs.lib.genAttrs supportedSystems;
      packagesFor = system: nixpkgs.legacyPackages.${system};
      rustFor =
        system:
        import ./nix/rust.nix {
          pkgs = packagesFor system;
          inherit crane;
        };
    in
    {
      homeManagerModules.default =
        { lib, pkgs, ... }:
        {
          imports = [ ./nix/home-manager ];
          services.avatar.rustPackage = lib.mkDefault self.packages.${pkgs.stdenv.hostPlatform.system}.avatar;
        };
      nixosModules.default = ./nix/nixos.nix;
      darwinModules.default =
        { lib, pkgs, ... }:
        {
          imports = [ ./nix/nix-darwin.nix ];
          services.avatar.callDevices.package =
            lib.mkDefault
              self.packages.${pkgs.stdenv.hostPlatform.system}.avatar;
        };
      skillSourceDirectory = ./skills;
      lib = {
        browserWindowClass = "avatar-browser";
        prebuiltPackage =
          { pkgs, release }:
          import ./nix/prebuilt.nix {
            inherit pkgs release;
            revision = self.rev or null;
          };
      };

      packages = forAllSystems (
        system:
        import ./nix/packages { pkgs = packagesFor system; }
        // {
          avatar = (rustFor system).package;
          default = (rustFor system).package;
        }
      );

      devShells = forAllSystems (system: {
        default = import ./nix/development-shell.nix { pkgs = packagesFor system; };
      });

      formatter = forAllSystems (system: (packagesFor system).nixfmt-tree);
    };
}
