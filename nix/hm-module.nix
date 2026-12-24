# Home-manager module for Voicy speech-to-text
#
# Provides a systemd user service for autostart.
# Usage: imports = [ voicy.homeManagerModules.default ];
#        services.voicy.enable = true;
{
  config,
  lib,
  pkgs,
  ...
}:
let
  cfg = config.services.voicy;
in
{
  options.services.voicy = {
    enable = lib.mkEnableOption "Voicy speech-to-text user service";

    package = lib.mkOption {
      type = lib.types.package;
      defaultText = lib.literalExpression "voicy.packages.\${system}.voicy";
      description = "The Voicy package to use.";
    };
  };

  config = lib.mkIf cfg.enable {
    systemd.user.services.voicy = {
      Unit = {
        Description = "Voicy speech-to-text";
        After = [ "graphical-session.target" ];
        PartOf = [ "graphical-session.target" ];
      };
      Service = {
        ExecStart = "${cfg.package}/bin/voicy";
        Restart = "on-failure";
        RestartSec = 5;
      };
      Install.WantedBy = [ "graphical-session.target" ];
    };
  };
}
