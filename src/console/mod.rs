mod inspire;
mod sync_packages;

use laravel::prelude::*;
use laravel::schedule::{self, Schedule};

#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    schedule
        .command("packages:sync")
        .every_two_hours()
        .without_overlapping_for(1.hours());
}
