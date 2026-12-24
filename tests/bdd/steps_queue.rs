//! The sentences of `specs/truth/features/cli/queue/dsl.md`.

use cucumber::gherkin::Step;
use cucumber::given;

use crate::harness::Bench;
use crate::steps_shared::{column, reported_job};

fn waiting(prompts: usize, reports: usize) -> String {
    let count = |n: usize, name: &str| match n {
        0 => None,
        1 => Some(format!("1 {name}")),
        n => Some(format!("{n} {name}s")),
    };
    let parts: Vec<String> = [count(prompts, "prompt"), count(reports, "report")]
        .into_iter()
        .flatten()
        .collect();
    format!("{} waiting", parts.join(" and "))
}

#[given("these are waiting, in the order they came:")]
async fn these_wait(b: &mut Bench, step: &Step) {
    let (mut prompts, mut reports) = (0, 0);
    for row in column(step) {
        match reported_job(&row) {
            Some(number) => {
                let output = b.agent_runs("trellis bg true").await;
                assert_eq!(
                    output.stdout.trim(),
                    format!("job {number} started"),
                    "{}",
                    output.stderr
                );
                reports += 1;
            }
            None => {
                b.send(&row).await;
                prompts += 1;
            }
        }
        b.status_shows(&waiting(prompts, reports)).await;
    }
    b.arranged();
}

#[given(expr = "a turn is running for the report of job {int}")]
async fn report_turn_running(b: &mut Bench, number: u32) {
    b.job_is_running(number).await;
    b.hold_next_run();
    let run = b.started() + 1;
    b.job_does(number, "exit 0");
    b.run_is_held(run).await;
    b.arranged();
}
