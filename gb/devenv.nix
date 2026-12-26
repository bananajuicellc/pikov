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

  # https://devenv.sh/packages/
  packages = [
    pkgs.git
    pkgs.rgbds
    pkgs.sameboy
  ];

  # https://devenv.sh/languages/
  # languages.rust.enable = true;

  # https://devenv.sh/processes/
  # processes.dev.exec = "${lib.getExe pkgs.watchexec} -n -- ls -la";

  # https://devenv.sh/services/
  # services.postgres.enable = true;

  # https://devenv.sh/scripts/
  scripts.hello.exec = ''
    echo hello from $GREET
  '';

  # https://devenv.sh/basics/
  enterShell = ''
    hello         # Run scripts directly
    git --version # Use packages
  '';

  # https://devenv.sh/tasks/
  # tasks = {
  #   "myproj:setup".exec = "mytool build";
  #   "devenv:enterShell".after = [ "myproj:setup" ];
  # };

  # https://devenv.sh/tests/
  enterTest = ''
    echo "Running tests"
    git --version | grep --color=auto "${pkgs.git.version}"
  '';

  # https://devenv.sh/git-hooks/
  # git-hooks.hooks.shellcheck.enable = true;

  scripts.sameboy.exec = ''
    if [ -n "$WSL_DISTRO_NAME" ] && [ -x /mnt/c/Tools/SameBoy/sameboy.exe ]; then
      if [ -n "$1" ]; then
        exec /mnt/c/Tools/SameBoy/sameboy.exe "$(wslpath -w "$1")" "''${@:2}"
      else
        exec /mnt/c/Tools/SameBoy/sameboy.exe
      fi
    else
      exec ${pkgs.sameboy}/bin/sameboy "$@"
    fi
  '';

  # See full reference at https://devenv.sh/reference/options/
}
