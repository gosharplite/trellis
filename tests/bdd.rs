//! Runs the interface features of the `cli` against the built program.

#[path = "bdd/harness.rs"]
mod harness;
#[path = "bdd/steps_conversation.rs"]
mod steps_conversation;
#[path = "bdd/steps_jobs.rs"]
mod steps_jobs;
#[path = "bdd/steps_lifecycle.rs"]
mod steps_lifecycle;
#[path = "bdd/steps_queue.rs"]
mod steps_queue;
#[path = "bdd/steps_shared.rs"]
mod steps_shared;

use cucumber::World as _;

fn main() {
    harness::helper();
    features();
}

#[tokio::main]
async fn features() {
    harness::Bench::cucumber()
        .max_concurrent_scenarios(8)
        .fail_on_skipped()
        .run_and_exit("specs/truth/features/cli")
        .await;
}
