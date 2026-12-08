use laravel::console::{Console, command};

use crate::jobs::SyncPackages;

/// Index every crate on crates.io that depends on laravel-rust.
#[command("packages:sync")]
async fn sync_packages(
    /// Refetch every crate's metadata, not only new and updated crates.
    #[arg(long)]
    fresh: bool,
    console: &mut Console,
) -> laravel::Result<()> {
    SyncPackages { fresh }.dispatch_sync().await?;

    console.success("Packages synced.");

    Ok(())
}
