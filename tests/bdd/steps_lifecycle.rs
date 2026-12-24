//! The sentences of `specs/truth/features/cli/lifecycle/dsl.md`.

use std::fs;
use std::time::Duration;

use cucumber::{given, then, when};
use rustix::process::{Pid, Signal, kill_process};

use crate::harness::{Bench, alive, wait};

const LEAVE: &str = "\x04";

#[given("the operator has asked to leave once")]
async fn asked_once(b: &mut Bench) {
    b.term().type_keys(LEAVE);
    b.screen_shows("again").await;
}

#[given(expr = "job {int} has ended and left a process behind")]
async fn job_left_process(b: &mut Bench, number: u32) {
    b.ensure_conversation().await;
    b.hold_turn("start the server").await;
    let left = b.run_file(1, "left");
    let output = b
        .agent_runs(&format!(
            "trellis bg 'sleep 60 & echo $! >{}'",
            left.display()
        ))
        .await;
    assert_eq!(
        output.stdout.trim(),
        format!("job {number} started"),
        "{}",
        output.stderr
    );
    b.status_shows("1 report waiting").await;
    b.release();
    b.run_ends(2).await;
    b.status_shows("ready").await;
    let pid = fs::read_to_string(left).unwrap().trim().parse().unwrap();
    assert!(alive(pid), "the process left behind is gone");
    b.arranged();
}

#[given("a turn is running that prints without end")]
async fn turn_prints_without_end(b: &mut Bench) {
    b.ensure_conversation().await;
    b.next_run_does("yes 'more and more' >&2 & echo $! >\"$run/left\"; wait");
    b.send("print it").await;
    b.screen_shows("more and more").await;
    b.arranged();
}

#[given(expr = "the terminal closed while job {int} was running")]
async fn closed_with_job(b: &mut Bench, number: u32) {
    b.job_is_running(number).await;
    b.close_terminal().await;
    b.arranged();
}

#[given(expr = "trellis was killed while job {int} was running")]
async fn killed_with_job(b: &mut Bench, number: u32) {
    b.job_is_running(number).await;
    let trellis = Pid::from_raw(b.term().pid).unwrap();
    kill_process(trellis, Signal::KILL).unwrap();
    b.close_terminal().await;
    let job = Pid::from_raw(b.job_pid(number).await).unwrap();
    let _ = kill_process(job, Signal::KILL);
    b.job_is_gone(number).await;
    b.arranged();
}

#[given(expr = "trellis is open again after job {int} was cut off")]
async fn open_after_cut(b: &mut Bench, number: u32) {
    closed_with_job(b, number).await;
    b.start_trellis();
    b.status_shows("ready").await;
    b.arranged();
}

#[given(
    expr = "trellis is open again after the terminal closed on the waiting report of job {int}"
)]
async fn open_after_waiting_report(b: &mut Bench, number: u32) {
    b.job_is_running(number).await;
    b.hold_turn("look after the garden").await;
    b.job_does(number, "exit 0");
    b.status_shows("1 report waiting").await;
    b.close_terminal().await;
    b.start_trellis();
    b.status_shows("ready").await;
    b.arranged();
}

#[given(expr = "the terminal closed while the prompt {string} was waiting")]
async fn closed_with_waiting_prompt(b: &mut Bench, prompt: String) {
    b.ensure_conversation().await;
    b.hold_turn("look after the garden").await;
    b.send(&prompt).await;
    b.status_shows("1 prompt waiting").await;
    b.close_terminal().await;
    b.arranged();
}

#[given(expr = "the terminal closed while the prompt {string} was running")]
async fn closed_with_running_prompt(b: &mut Bench, prompt: String) {
    b.ensure_conversation().await;
    b.hold_turn(&prompt).await;
    b.close_terminal().await;
    b.arranged();
}

#[given("the kept state of the chosen workspace is damaged")]
async fn damaged_state(b: &mut Bench) {
    b.choose_workspace("garden", true);
    fs::create_dir_all(b.state_file().parent().unwrap()).unwrap();
    b.kept = b"{\"jobs\": [{\"number\": 1,".to_vec();
    fs::write(b.state_file(), &b.kept).unwrap();
}

#[given("a second trellis has been refused on the workspace of the open conversation")]
async fn second_refused(b: &mut Bench) {
    b.ensure_conversation().await;
    b.start_trellis();
    let code = b.terminal_ends(Duration::from_secs(10)).await;
    assert_ne!(code, 0, "the second trellis was not refused");
    b.terms.pop().unwrap().close();
    b.arranged();
}

#[when("the terminal closes")]
async fn terminal_closes(b: &mut Bench) {
    b.term().close();
}

#[when("the operator asks to leave")]
async fn asks_to_leave(b: &mut Bench) {
    b.term().type_keys(LEAVE);
}

#[when("the operator starts a second trellis on the same workspace")]
async fn starts_second(b: &mut Bench) {
    b.start_trellis();
}

#[then(expr = "within {int} seconds nothing that trellis started is still running")]
async fn nothing_running(b: &mut Bench, seconds: u64) {
    let pids = b.recorded_pids();
    assert!(pids.len() >= 3, "too few processes were recorded: {pids:?}");
    wait(
        "every process to be gone",
        Duration::from_secs(seconds),
        || pids.iter().all(|pid| !alive(*pid)).then_some(()),
    )
    .await;
}

#[then(expr = "the kept state lists job {int} as {string}")]
async fn kept_state_lists(b: &mut Bench, number: u32, state: String) {
    b.terminal_ends(Duration::from_secs(5)).await;
    assert_eq!(b.job_state(number).as_deref(), Some(state.as_str()));
}

#[then(expr = "trellis has ended with exit code {int}")]
async fn ended_with(b: &mut Bench, code: u32) {
    assert_eq!(b.terminal_ends(Duration::from_secs(5)).await, code);
    tokio::time::sleep(Duration::from_millis(100)).await;
    let term = b.term();
    assert!(term.is_ordinary(), "the terminal is still in raw mode");
    assert!(!term.bracketed_paste(), "the terminal still marks pastes");
    let (line, column) = term.cursor_line();
    assert_eq!(
        (line.trim(), column),
        ("", 0),
        "the cursor is not on a line of its own"
    );
}

#[then("trellis is still open")]
async fn still_open(b: &mut Bench) {
    tokio::time::sleep(Duration::from_millis(500)).await;
    assert_eq!(b.term().ended(), None);
    b.status_shows("ready").await;
}

#[then(expr = "job {int} has not been started again")]
async fn not_started_again(b: &mut Bench, number: u32) {
    let starts = fs::read_to_string(b.job_file(number, "starts")).unwrap();
    assert_eq!(starts.lines().count(), 1, "the job was started again");
    let state = b.state();
    let jobs = state["jobs"].as_array().unwrap();
    assert!(!jobs.iter().any(|job| job["state"] == "running"), "{state}");
}

#[then("the kept state is unchanged")]
async fn state_unchanged(b: &mut Bench) {
    assert_eq!(fs::read(b.state_file()).unwrap(), b.kept);
}
