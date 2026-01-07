use std::io::Error;
use tracing::{error, level_filters::LevelFilter};
use tracing_subscriber::EnvFilter;

pub fn initialize() -> Result<(), Error> {
    let log_level = LevelFilter::TRACE;
    let filter = EnvFilter::from_default_env()
        .add_directive(
            format!("{}={}", module_path!(), log_level)
                .parse()
                .map_err(|e| {
                    error!("initialize => error parsing trace env-filter expression; source: {e}");
                    Error::other("Error parsing trace env-filter expression")
                })?,
        )
        .add_directive(format!("cache_sim={}", log_level).parse().map_err(|e| {
            error!("initialize => error parsing trace env-filter expression; source: {e}");
            Error::other("Error parsing trace env-filter expression")
        })?);

    tracing_subscriber::fmt()
        .with_env_filter(filter)
        .with_max_level(LevelFilter::TRACE)
        .with_level(true)
        .with_target(true)
        .with_file(true)
        .with_line_number(true)
        .with_ansi(true)
        .pretty()
        .init();

    Ok(())
}
