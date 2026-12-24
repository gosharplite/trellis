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

#[given("the agent has put a long command in the background since then")]
async fn job_started_since(b: &mut Bench) {
    let output = b.agent_starts_job(1).await;
    assert_eq!(output.code, 0, "{output:?}");
    b.job_pid(1).await;
    b.arranged();
}

#[given(expr = "since then job {int} has ended and the turn for its report is running")]
async fn report_turn_since(b: &mut Bench, number: u32) {
    b.report_turn_is_held(number).await;
    b.arranged();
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

#[given("a turn has ended and left a process behind in a process group of its own")]
async fn turn_left_process(b: &mut Bench) {
    b.ensure_conversation().await;
    b.next_run_does("set -m; sleep 60 >/dev/null 2>&1 3>&- & echo $! >\"$run/left\"; set +m");
    b.send("start the server").await;
    b.run_ends(1).await;
    b.status_shows("ready").await;
    let pid = fs::read_to_string(b.run_file(1, "left")).unwrap();
    assert!(
        alive(pid.trim().parse().unwrap()),
        "the process left behind is gone"
    );
    b.arranged();
}

#[given("a turn is running that prints without end")]
async fn turn_prints_without_end(b: &mut Bench) {
    b.ensure_conversation().await;
    b.next_run_does("yes 'more and more' >&2 & echo $! >\"$run/left\"; wait");
    b.send("print it").await;
    b.screen_shows("more and more").await;
    // The process can be on the screen before the stand-in has written its number down, and the terminal may be closed
    // next: what the scenario counts later has to be there first.
    let left = b.run_file(1, "left");
    wait(
        "the number of the process that prints",
        Duration::from_secs(10),
        || fs::read_to_string(&left).ok()?.trim().parse::<i32>().ok(),
    )
    .await;
    b.arranged();
}

#[given(expr = "job {int} is running and will print {string} when it is asked to end")]
async fn job_with_last_words(b: &mut Bench, number: u32, words: String) {
    b.job_is_running(number).await;
    // The stand-in goes on in its script: it waits there, and says its words when the signal comes. It waits without
    // a process of its own: the shell would write a line of its own about a `sleep` that the signal ended too.
    b.job_does(
        number,
        &format!("trap \"echo '{words}'; exit 0\" TERM; echo waiting; while :; do :; done"),
    );
    let file = b.workspace().join(format!(".trellis/jobs/{number}.log"));
    wait(
        "the job to wait for its end",
        Duration::from_secs(10),
        || (fs::read_to_string(&file).ok()? == "waiting\n").then_some(()),
    )
    .await;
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

/// The parent of a turn's or a job's first process is trellis.
const KILL_TRELLIS: &str = "kill -9 $PPID";

#[given(expr = "trellis was killed by the first act of job {int}")]
async fn killed_by_job(b: &mut Bench, _number: u32) {
    b.ensure_conversation().await;
    b.hold_turn("start the job").await;
    // The answer may or may not come before the end of trellis.
    b.agent_runs(&format!("trellis bg '{KILL_TRELLIS}'")).await;
    b.terminal_ends(Duration::from_secs(5)).await;
    b.close_terminal().await;
    fs::write(b.run_file(1, "release"), "").unwrap();
    b.run_ends(1).await;
    b.arranged();
}

#[given(expr = "trellis was killed by the first act of the turn for {string}")]
async fn killed_by_turn(b: &mut Bench, prompt: String) {
    b.ensure_conversation().await;
    b.next_run_does(&format!("{KILL_TRELLIS}; exit 0"));
    b.term().type_keys(&format!("{prompt}\r"));
    b.run_ends(1).await;
    b.terminal_ends(Duration::from_secs(5)).await;
    b.close_terminal().await;
    b.arranged();
}

#[given(expr = "trellis is open again after it was killed while job {int} was running")]
async fn open_after_kill(b: &mut Bench, number: u32) {
    killed_with_job(b, number).await;
    b.start_trellis();
    b.status_shows("ready").await;
    b.arranged();
}

#[given(
    expr = "trellis is open again after it was killed by the first act of the turn for the report of job {int}"
)]
async fn open_after_kill_by_report(b: &mut Bench, number: u32) {
    b.job_is_running(number).await;
    b.next_run_does(&format!("{KILL_TRELLIS}; exit 0"));
    let run = b.started() + 1;
    b.job_does(number, "exit 0");
    b.run_ends(run).await;
    b.terminal_ends(Duration::from_secs(5)).await;
    b.close_terminal().await;
    b.start_trellis();
    b.status_shows("ready").await;
    b.arranged();
}

#[given(expr = "trellis has been closed again after it was killed while job {int} was running")]
async fn closed_after_kill(b: &mut Bench, number: u32) {
    open_after_kill(b, number).await;
    b.close_terminal().await;
    b.arranged();
}

#[given(
    expr = "trellis is open again after the terminal closed during the turn for the report of job {int}"
)]
async fn open_after_cut_report(b: &mut Bench, number: u32) {
    b.job_is_running(number).await;
    b.report_turn_is_held(number).await;
    b.close_terminal().await;
    b.start_trellis();
    b.status_shows("ready").await;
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

#[when("trellis is told to end")]
async fn told_to_end(b: &mut Bench) {
    let trellis = Pid::from_raw(b.term().pid).unwrap();
    kill_process(trellis, Signal::TERM).unwrap();
}

#[then(expr = "trellis ends within {int} seconds")]
async fn ends_within(b: &mut Bench, seconds: u64) {
    b.terminal_ends(Duration::from_secs(seconds)).await;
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

#[then(expr = "the kept state lists the prompt {string} as {string}")]
async fn kept_state_lists_prompt(b: &mut Bench, prompt: String, place: String) {
    b.terminal_ends(Duration::from_secs(5)).await;
    let state = b.state();
    let prompts = state["prompts"].as_array().unwrap();
    let kept = prompts.iter().find(|kept| kept["text"] == prompt);
    assert_eq!(kept.expect("a kept prompt")["place"], place, "{state}");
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
    let status = b.term().status_line();
    assert!(
        status.contains("ready") || status.contains("turn running"),
        "the status line is gone: {status:?}"
    );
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
