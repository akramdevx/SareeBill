mod inspire;
mod load_sample;
pub mod owner;
pub mod shield;

use laravel::schedule::{self, Schedule};

#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    schedule.command("inspire").hourly();
}
