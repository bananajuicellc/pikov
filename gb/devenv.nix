{
  pkgs,
  lib,
  config,
  inputs,
  ...
}:

{
  # https://devenv.sh/basics/
  env.GREET = "devenv";
  env.DISPLAY = ":0";

  # https://devenv.sh/packages/
  packages = [
    pkgs.jdk21
    pkgs.git
    pkgs.gnumake
    pkgs.rgbds
  ];

  # https://devenv.sh/tests/
  enterTest = ''
    echo "Running tests"
    git --version | grep --color=auto "${pkgs.git.version}"
  '';

  # https://devenv.sh/git-hooks/
  # git-hooks.hooks.shellcheck.enable = true;

  scripts.emulicious.exec = ''
    java -jar emulicious/Emulicious.jar
  '';

  # See full reference at https://devenv.sh/reference/options/
}
