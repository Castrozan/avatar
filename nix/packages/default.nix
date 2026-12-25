{ pkgs }:
{
  deslop-please = import ./deslop-please.nix { inherit pkgs; };
  renderer = import ./renderer.nix { inherit pkgs; };
}
