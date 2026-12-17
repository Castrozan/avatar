{ pkgs }:
let
  assets = import ../../../assets { inherit pkgs; };
in
[
  (assets.fetch "words-en")
  (assets.fetch "words-pt_br")
]
