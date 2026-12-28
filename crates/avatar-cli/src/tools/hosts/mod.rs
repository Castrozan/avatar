use std::io;
use std::process::ExitCode;

use clap::Subcommand;

mod camera;
pub(crate) mod claim_floor;
mod window_reveal;

use crate::support::configuration::Configuration;
use crate::tools::succeed;

#[derive(Subcommand)]
pub(crate) enum HostCommand {
    #[command(about = "Stream the renderer output to the virtual video device until interrupted")]
    Camera(camera::CameraOptions),
    #[command(
        name = "window-reveal",
        about = "Show the avatar window once the renderer is ready"
    )]
    WindowReveal,
    #[command(name = "claim-floor", about = "Claim the avatar's floor for this pane")]
    ClaimFloor,
}

impl HostCommand {
    pub(crate) fn run(self, configuration: &Configuration) -> io::Result<ExitCode> {
        match self {
            Self::Camera(options) => succeed(camera::run(&options, configuration)),
            Self::WindowReveal => window_reveal::run(configuration),
            Self::ClaimFloor => claim_floor::run(configuration),
        }
    }
}
