//! The sentences of `specs/truth/features/cli/dsl.md`.

use std::fs;
use std::path::Path;
use std::time::Duration;

use cucumber::gherkin::Step;
use cucumber::{given, then, when};

use crate::harness::{Bench, Last, alive, is_report, wait};

/// Long enough for a turn that should not start to be recorded, also on a busy machine.
pub const QUIET: Duration = Duration::from_millis(1500);

/// The cells below the header of a one-column table.
pub fn column(step: &Step) -> Vec<String> {
    let table = step.table.as_ref().expect("a table");
    table
        .rows
        .iter()
        .skip(1)
        .map(|row| row[0].clone())
        .collect()
}

/// The job a row such as `report of job 2` speaks of.
pub fn reported_job(row: &str) -> Option<u32> {
    row.strip_prefix("report of job ")?.parse().ok()
}

#[given(expr = "a conversation is open on the workspace {string}")]
async fn conversation_open(b: &mut Bench, workspace: String) {
    b.open_conversation(&workspace).await;
    b.arranged();
}

#[given(expr = "a turn is running for the prompt {string}")]
async fn turn_running(b: &mut Bench, prompt: String) {
    b.ensure_conversation().await;
    b.hold_turn(&prompt).await;
    b.arranged();
}

#[given(expr = "a turn is running for the report of job {int}")]
async fn report_turn_running(b: &mut Bench, number: u32) {
    b.job_is_running(number).await;
    b.report_turn_is_held(number).await;
    b.arranged();
}

#[given("a turn is running whose progress the terminal does not read")]
async fn turn_floods_deaf_terminal(b: &mut Bench) {
    b.ensure_conversation().await;
    b.hold_turn("print a lot").await;
    b.term().reads(false);
    // Written in the background of the agent's command: the command returns, the lines go on coming.
    b.agent_runs(
        "(i=1; while [ $i -le 3000 ]; do \
         printf 'progress line %05d - more than a terminal keeps when nobody reads it at all -\\n' $i >&3; \
         i=$((i + 1)); done) & echo $! >\"$run/left\"",
    )
    .await;
    // By now trellis has written what the terminal takes unread, and its writing stands still.
    tokio::time::sleep(Duration::from_secs(1)).await;
    b.arranged();
}

#[given(expr = "job {int} is running")]
async fn job_running(b: &mut Bench, number: u32) {
    b.job_is_running(number).await;
    b.arranged();
}

#[given(expr = "a turn is running while job {int} is running")]
async fn turn_and_job_running(b: &mut Bench, number: u32) {
    b.job_is_running(number).await;
    b.hold_turn("look after the garden").await;
    b.arranged();
}

#[when("the operator starts trellis")]
async fn operator_starts(b: &mut Bench) {
    b.start_trellis();
    let term = b.term();
    wait(
        "trellis to be open, or to end",
        Duration::from_secs(10),
        || (term.status_line().contains("ready") || term.ended().is_some()).then_some(()),
    )
    .await;
}

#[when(expr = "the operator sends the prompt {string}")]
async fn operator_sends(b: &mut Bench, prompt: String) {
    b.send(&prompt).await;
}

#[when("the running turn ends")]
async fn turn_ends(b: &mut Bench) {
    let run = b.release();
    b.run_ends(run).await;
}

#[when(expr = "job {int} ends with exit code {int}")]
async fn job_ends(b: &mut Bench, number: u32, code: i32) {
    b.job_does(number, &format!("exit {code}"));
    b.job_is_gone(number).await;
}

#[then(expr = "the screen shows {string}")]
async fn screen_shows(b: &mut Bench, text: String) {
    b.screen_shows(&text).await;
}

#[then(expr = "the command line of the running turn does not hold {string}")]
async fn command_line_without(b: &mut Bench, text: String) {
    let run = b.held.expect("a held run");
    // The prompt of this run does hold the text: it is not looked for in the wrong place.
    assert!(
        b.prompt(run).contains(&text),
        "the prompt holds no {text:?}"
    );
    let line = b.command_line(run);
    assert!(line.contains("tellme"), "not the turn's process: {line:?}");
    assert!(!line.contains(&text), "the command line is {line:?}");
}

#[then(expr = "the output file of job {int} holds exactly these lines:")]
async fn file_holds_exactly(b: &mut Bench, number: u32, step: &Step) {
    let wanted: String = column(step)
        .iter()
        .map(|line| format!("{line}\n"))
        .collect();
    let file = b.workspace().join(format!(".trellis/jobs/{number}.log"));
    let read = || String::from_utf8_lossy(&fs::read(&file).unwrap_or_default()).into_owned();
    // What a job wrote last is still on its way into the file for a moment.
    let end = std::time::Instant::now() + Duration::from_secs(5);
    while read() != wanted && std::time::Instant::now() < end {
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    assert_eq!(read(), wanted);
}

#[then("turns run for these prompts, in this order:")]
async fn turns_run(b: &mut Bench, step: &Step) {
    let rows = column(step);
    let last = b.before + rows.len();
    b.run_ends(last).await;
    tokio::time::sleep(QUIET).await;
    let ran: Vec<String> = (b.before + 1..=b.started())
        .map(|run| b.prompt(run))
        .collect();
    assert_eq!(ran.len(), rows.len(), "the further turns were {ran:#?}");
    for (row, prompt) in rows.iter().zip(&ran) {
        match reported_job(row) {
            Some(number) => assert!(
                is_report(prompt, number),
                "expected the {row}, got {prompt:?}"
            ),
            None => assert_eq!(prompt, row),
        }
    }
    b.assert_no_overlap();
    b.assert_calls();
}

#[then("no further turn runs")]
async fn no_further_turn(b: &mut Bench) {
    let term = b.term();
    let shown = || {
        let status = term.status_line();
        (status.contains("ready") || status.contains("turn running")).then_some(())
    };
    wait("the status line", Duration::from_secs(10), shown).await;
    tokio::time::sleep(QUIET).await;
    assert_eq!(b.started(), b.before, "a further turn has run");
    b.assert_calls();
    let status = b.term().status_line();
    assert!(
        status.contains("ready") || status.contains("turn running"),
        "the status line is gone: {status:?}"
    );
}

#[then("the turn is still running")]
async fn turn_still_running(b: &mut Bench) {
    tokio::time::sleep(QUIET).await;
    let run = b.held.expect("a held run");
    assert!(!b.has_ended(run), "run {run} has ended");
    let pid = std::fs::read_to_string(b.run_file(run, "pid")).unwrap();
    assert!(
        alive(pid.trim().parse().unwrap()),
        "the process of run {run} is gone"
    );
}

#[then(expr = "the reply to {string} appears after the prompt")]
async fn reply_after_prompt(b: &mut Bench, prompt: String) {
    let term = b.term();
    let (asked, replied) = (format!("› {prompt}"), format!("\nreply to: {prompt}"));
    wait(
        "the reply below its prompt",
        Duration::from_secs(10),
        || {
            let text = term.text();
            let (_, below) = text.split_once(&asked)?;
            below.contains(&replied).then_some(())
        },
    )
    .await;
}

#[then(expr = "the command is refused with a line that names {string}")]
async fn refused(b: &mut Bench, text: String) {
    let (code, said) = match b.last.clone().expect("a command that was run") {
        Last::Command(output) => (output.code, output.stderr),
        Last::Terminal => {
            let code = b.terminal_ends(Duration::from_secs(10)).await;
            let term = b.term();
            wait("a message", Duration::from_secs(2), || {
                (!term.text().is_empty()).then_some(())
            })
            .await;
            tokio::time::sleep(Duration::from_millis(100)).await;
            (code as i32, b.term().text())
        }
    };
    assert_ne!(code, 0, "it was not refused; it said {said:?}");
    let lines: Vec<&str> = said
        .lines()
        .filter(|line| !line.trim().is_empty())
        .collect();
    assert_eq!(lines.len(), 1, "one line was expected: {said:?}");
    assert!(
        lines[0].starts_with("trellis: ") && lines[0].contains(&text),
        "{:?} does not name {text:?}",
        lines[0]
    );
    tokio::time::sleep(QUIET).await;
    assert_eq!(b.started(), b.before, "a turn has run");
}

/// The value of a line `name: value` of a wake prompt.
pub fn field<'a>(report: &'a str, name: &str) -> &'a str {
    let start = format!("{name}: ");
    report
        .lines()
        .find_map(|line| line.strip_prefix(start.as_str()))
        .unwrap_or_else(|| panic!("the report has no line {name:?}: {report}"))
}

#[then(
    expr = "the report gives the command of job {int}, the result {string} and the file with its output"
)]
async fn report_content(b: &mut Bench, number: u32, result: String) {
    let report = b.report(number).await;
    assert_eq!(field(&report, "job"), number.to_string());
    assert_eq!(field(&report, "command"), b.job_command(number));
    assert!(field(&report, "result").starts_with(&result), "{report}");
    assert!(
        Path::new(field(&report, "output file")).is_file(),
        "{report}"
    );
}
