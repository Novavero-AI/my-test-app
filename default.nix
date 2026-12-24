let
  nova-pkgs = builtins.fetchTarball {
    url = "https://github.com/Novavero-AI/nova-pkgs/archive/2d6517192bdfbc49eeda7af81ee29ed3982868c6.tar.gz";
    sha256 = "sha256-oNcIijlOTH2UYreAHQ6qZgLHqA2gJfUoSv8M+64ZgVs=";
  };
  pkgs = import nova-pkgs { };
in
pkgs.rustPlatform.buildRustPackage {
  pname = "hello-windows";
  version = "0.1.0";
  src = builtins.path {
    name = "hello-windows-source";
    path = ./.;
    filter = path: type: !(baseNameOf path == ".git" || builtins.elem (baseNameOf path) [ "target" "result" ] && builtins.pathExists (dirOf path + "/Cargo.lock"));
  };
  cargoLock.lockFile = ./Cargo.lock;
}
