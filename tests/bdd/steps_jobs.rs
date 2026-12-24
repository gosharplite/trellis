//! The sentences of `specs/truth/features/cli/jobs/dsl.md`.

use std::fs;
use std::time::Duration;

use cucumber::gherkin::Step;
use cucumber::{given, then, when};
use rustix::process::{Pid, Signal, kill_process};

use crate::harness::{Bench, Last, Output, alive, is_report, wait};
use crate::steps_shared::{column, field};

fn last_output(b: &Bench) -> Output {
    match &b.last {
        Some(Last::Command(output)) => output.clone(),
        _ => panic!("no command was run"),
    }
}

#[given("no trellis can be reached")]
async fn no_trellis(b: &mut Bench) {
    b.env.remove("TRELLIS_SOCKET");
}

#[given(expr = "the turn for the report of job {int} has failed")]
async fn report_turn_failed(b: &mut Bench, number: u32) {
    b.job_is_running(number).await;
    b.next_run_does("exit 3");
    let run = b.started() + 1;
    b.job_does(number, "exit 0");
    b.run_ends(run).await;
    b.status_shows("ready").await;
    assert!(is_report(&b.prompt(run), number));
    b.arranged();
}

#[when("the agent puts a long command in the background")]
async fn agent_starts_long(b: &mut Bench) {
    b.agent_starts_job(1).await;
}

#[when(
    expr = "the agent, in the folder {string} with {string} set to {string}, puts a command in the background that prints both"
)]
async fn agent_starts_in_folder(b: &mut Bench, folder: String, name: String, value: String) {
    let place = b.workspace().join(&folder);
    fs::create_dir_all(&place).unwrap();
    let script = format!(
        "cd '{}'; {name}='{value}' trellis bg 'pwd -P; echo \"${name}\"'",
        place.display()
    );
    let output = b.agent_runs(&script).await;
    b.last = Some(Last::Command(output));
}

#[when("the agent puts a program that does not exist in the background")]
async fn agent_starts_missing(b: &mut Bench) {
    let output = b.agent_runs("trellis bg no-such-program now").await;
    b.last = Some(Last::Command(output));
}

#[when("the agent puts a program that does not exist in the background, without arguments")]
async fn agent_starts_missing_alone(b: &mut Bench) {
    let output = b.agent_runs("trellis bg no-such-program").await;
    b.last = Some(Last::Command(output));
}

#[when("somebody puts a command in the background with trellis")]
async fn somebody_starts(b: &mut Bench) {
    let file = b.control("ran").display().to_string();
    b.run_outside(&["bg", "touch", &file]).await;
}

#[when(expr = "job {int} is ended by signal {int}")]
async fn job_signalled(b: &mut Bench, number: u32, signal: i32) {
    let pid = Pid::from_raw(b.job_pid(number).await).unwrap();
    kill_process(pid, Signal::from_named_raw(signal).unwrap()).unwrap();
    b.job_is_gone(number).await;
}

#[when(expr = "job {int} asks for a password on the terminal or gives up with exit code {int}")]
async fn job_asks(b: &mut Bench, number: u32, code: i32) {
    b.job_does(
        number,
        &format!("read -r -p 'Password: ' x </dev/tty || exit {code}"),
    );
}

#[when(expr = "job {int} prints {string} and ends")]
async fn job_prints(b: &mut Bench, number: u32, text: String) {
    b.job_does(number, &format!("echo '{text}'"));
    b.job_is_gone(number).await;
}

#[when(
    expr = "job {int} prints two lines, writes {string} with {string}, prints a last line and ends"
)]
async fn job_writes_by_name(b: &mut Bench, number: u32, text: String, how: String) {
    b.job_does(
        number,
        &format!("echo 'first line'; echo 'second line'; echo '{text}' {how}; echo 'last line'"),
    );
    b.job_is_gone(number).await;
}

#[when(
    expr = "job {int} prints two lines, cuts its standard output to nothing, prints a last line and ends"
)]
async fn job_empties_output(b: &mut Bench, number: u32) {
    b.job_does(
        number,
        "echo 'first line'; echo 'second line'; \"$STANDIN_HELPER\" standin empty-output; echo 'last line'",
    );
    b.job_is_gone(number).await;
}

#[when(
    expr = "trellis is killed, and after that job {int} prints {string}, waits a second, prints {string} and ends"
)]
async fn killed_then_job_writes(b: &mut Bench, number: u32, first: String, second: String) {
    let trellis = Pid::from_raw(b.term().pid).unwrap();
    kill_process(trellis, Signal::KILL).unwrap();
    b.close_terminal().await;
    b.job_does(number, &format!("echo '{first}'; sleep 1; echo '{second}'"));
    b.job_is_gone(number).await;
}

#[given("the file of the program was replaced by a new one while the conversation is open")]
async fn program_replaced(b: &mut Bench) {
    let program = b.own_program();
    fs::create_dir_all(program.parent().unwrap()).unwrap();
    fs::copy(crate::harness::TRELLIS, &program).unwrap();
    b.program = Some(program.clone());
    b.ensure_conversation().await;
    // As a program is installed: a new file is put beside the old one and renamed over it.
    let new = program.with_extension("new");
    fs::copy(crate::harness::TRELLIS, &new).unwrap();
    fs::rename(&new, &program).unwrap();
    b.hold_turn("check the pump").await;
    b.arranged();
}

#[when(expr = "job {int} prints {int} lines and ends")]
async fn job_prints_lines(b: &mut Bench, number: u32, count: u32) {
    b.job_does(
        number,
        &format!("for i in $(seq {count}); do printf 'line %015d\n' $i >&$((1 + i % 2)); done"),
    );
    b.job_is_gone(number).await;
}

#[then(
    expr = "the agent gets the number {int} within {int} second, while the job is still running"
)]
async fn number_at_once(b: &mut Bench, number: u32, seconds: u64) {
    let output = last_output(b);
    assert_eq!(
        (output.code, output.stdout.as_str()),
        (0, format!("job {number} started\n").as_str()),
        "{output:?}"
    );
    assert!(
        b.took < Duration::from_secs(seconds),
        "it took {:?}",
        b.took
    );
    assert!(b.took > Duration::ZERO, "the time was not measured");
    let pid = b.job_pid(number).await;
    assert!(alive(pid), "the job is not running");
}

#[then(expr = "the output of job {int} names the folder {string} and {string}")]
async fn output_names(b: &mut Bench, number: u32, folder: String, value: String) {
    let output = last_output(b);
    assert_eq!(output.code, 0, "{output:?}");
    let place = fs::canonicalize(b.workspace().join(folder)).unwrap();
    let expected = format!("{}\n{value}\n", place.display());
    let file = b.workspace().join(format!(".trellis/jobs/{number}.log"));
    wait(
        &format!("{expected:?} in the output file"),
        Duration::from_secs(10),
        || (fs::read_to_string(&file).ok()? == expected).then_some(()),
    )
    .await;
}

#[then("no job has been started")]
async fn no_job(b: &mut Bench) {
    let output = last_output(b);
    assert!(!output.stdout.contains("started"), "{output:?}");
    if b.state_file().exists() {
        let state = b.state();
        assert!(state["jobs"].as_array().unwrap().is_empty(), "{state}");
    }
    assert!(!b.term().text().contains("job 1 started"));
}

#[then("the command has not run")]
async fn command_not_run(b: &mut Bench) {
    tokio::time::sleep(Duration::from_millis(500)).await;
    assert!(!b.control("ran").exists(), "the command has run");
}

#[then(expr = "the first line of the report names job {int} and says that it is not user input")]
async fn first_line(b: &mut Bench, number: u32) {
    let report = b.report(number).await;
    let first = report.lines().next().unwrap();
    assert!(
        first.contains(&format!("job {number} ")) && first.contains("not user input"),
        "{first:?}"
    );
}

/// Trellis keeps one job in these scenarios.
async fn only_report(b: &Bench) -> String {
    b.report(1).await
}

#[then(expr = "the report holds the output {string}")]
async fn report_holds(b: &mut Bench, text: String) {
    let report = only_report(b).await;
    assert!(
        report.lines().any(|line| line == format!("| {text}")),
        "{report}"
    );
}

#[then("the report holds exactly these lines of output, and so does its file:")]
async fn report_holds_exactly(b: &mut Bench, step: &Step) {
    let wanted = column(step);
    let report = only_report(b).await;
    let output: Vec<&str> = report
        .lines()
        .filter_map(|line| line.strip_prefix("| "))
        .collect();
    assert_eq!(output, wanted, "{report}");
    let file = fs::read(field(&report, "output file")).unwrap();
    assert_eq!(
        String::from_utf8_lossy(&file),
        wanted
            .iter()
            .map(|line| format!("{line}\n"))
            .collect::<String>()
    );
}

#[then(expr = "nothing is left that copies the output of job {int}")]
async fn no_copier_left(b: &mut Bench, number: u32) {
    let file = b.workspace().join(format!(".trellis/jobs/{number}.log"));
    let copiers = || {
        let listing = std::process::Command::new("ps")
            .args(["-ww", "-A", "-o", "args="])
            .output()
            .expect("ps");
        String::from_utf8_lossy(&listing.stdout)
            .lines()
            .filter(|line| line.contains("copy-output") && line.contains(&*file.to_string_lossy()))
            .count()
    };
    wait(
        "the process that copies the job's output to be gone",
        Duration::from_secs(5),
        || (copiers() == 0).then_some(()),
    )
    .await;
}

#[then(expr = "the report leaves the output out, and its file holds all {int} lines")]
async fn report_leaves_out(b: &mut Bench, count: usize) {
    let report = only_report(b).await;
    assert!(!report.contains("line 0"), "{report}");
    let output = fs::read_to_string(field(&report, "output file")).unwrap();
    assert_eq!(output.lines().count(), count);
}
