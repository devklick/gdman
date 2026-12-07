use std::str::FromStr;

use crate::common::{Architecture, Flavour, FromOS, Platform};
use crate::gd_semver::{flatten_version, MaybeVersionOrVersionReq};
use crate::gdman::{self, activate_closest_match_if_installed};

use crate::clap_enum_variants;
use clap::{Args, Parser};

use super::common::RunCommand;

#[derive(Args)]
#[group(required = true, multiple = false)]
struct VersionOrLatest {
    #[arg(
        short,
        long,
        help = "Enables the latest currently-installed version",
        group = "version_or_latest"
    )]
    latest: bool,

    #[arg(short, long, help = "Specifies the version to install", value_parser=MaybeVersionOrVersionReq::from_str, group="version_or_latest")]
    version: Option<MaybeVersionOrVersionReq>,
}

#[derive(Parser)]
pub struct SetCurrentVersionCommand {
    #[command(flatten)]
    version_or_latest: VersionOrLatest,

    #[arg(short, long, help = "Specifies the target architecture", value_enum, default_value_t=Architecture::from_os().unwrap(), value_parser=clap_enum_variants!(Architecture))]
    architecture: Architecture,

    #[arg(short, long, help = "The \"flavour\" (for lack of a better name) of version to install", value_enum, default_value_t=Flavour::Standard, value_parser=clap_enum_variants!(Flavour))]
    flavour: Flavour,
}

impl RunCommand for SetCurrentVersionCommand {
    async fn run(self) -> Result<(), String> {
        let platform = Platform::from_os()?;

        let (version_input, version_like, version_exact) =
            flatten_version(&self.version_or_latest.version);

        if let Some(v) = version_exact {
            if gdman::activate_by_parts_if_installed(
                &version_input,
                &platform,
                &self.architecture,
                &self.flavour,
            )? {
                return Ok(());
            } else {
                return Err(format!(
                    "Version not installed. Install with gdman --install {v}"
                ));
            }
        }

        match activate_closest_match_if_installed(
            &version_like,
            &platform,
            &self.architecture,
            &self.flavour,
        ) {
            Ok(_) => Ok(()),
            Err(e) => Err(e),
        }
    }
}
