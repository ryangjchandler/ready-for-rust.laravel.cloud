mod inspire;
mod sync_packages;

use laravel::schedule::{self, Schedule};

use crate::jobs::SyncPackages;

#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    schedule.job(SyncPackages { fresh: false }).every_two_hours();
}
