//! The sentences of `specs/truth/features/cli/jobs/dsl.md`.

use std::fs;
use std::time::{Duration, Instant};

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

#[given(expr = "a failed start has left the mark that output of job {int} is missing")]
async fn mark_left(b: &mut Bench, number: u32) {
    b.choose_workspace("garden", true);
    let mark = b.output_file(number).with_extension("log.incomplete");
    fs::create_dir_all(mark.parent().unwrap()).unwrap();
    fs::write(mark, "No such file or directory (os error 2)\n").unwrap();
}

#[given(expr = "job {int} is running where no file can grow beyond {int} bytes")]
async fn job_running_limited(b: &mut Bench, number: u32, bytes: u64) {
    assert!(b.terms.is_empty(), "trellis runs already, without a limit");
    b.file_limit = Some(bytes);
    b.job_is_running(number).await;
    b.arranged();
}

#[given(expr = "no new file can be made beside the output file of job {int}")]
async fn nothing_beside(b: &mut Bench, number: u32) {
    b.outputs_take_new_files(false);
    let new = b.output_file(number).with_extension("new");
    assert!(
        fs::write(new, "").is_err(),
        "a new file can be made there all the same; are the tests run as root?"
    );
}

#[given(expr = "job {int} has printed {int} lines, and trellis was killed and is open again")]
async fn killed_after_printing(b: &mut Bench, number: u32, count: u32) {
    let goes_on = format!("{}; while :; do sleep 0.1; done", printing(count));
    b.job_does(number, &goes_on);
    let (file, limit) = (b.output_file(number), b.file_limit.expect("a limit"));
    wait(
        "the output file to be full",
        Duration::from_secs(10),
        || (fs::metadata(&file).ok()?.len() == limit).then_some(()),
    )
    .await;
    // Trellis hears of it a moment later. If it never does, that is for the end of the scenario to say.
    let end = Instant::now() + Duration::from_secs(5);
    while b.state()["jobs"][0]["incomplete"].is_null() && Instant::now() < end {
        tokio::time::sleep(Duration::from_millis(15)).await;
    }
    let trellis = Pid::from_raw(b.term().pid).unwrap();
    kill_process(trellis, Signal::KILL).unwrap();
    b.close_terminal().await;
    let job = Pid::from_raw(b.job_pid(number).await).unwrap();
    kill_process(job, Signal::KILL).unwrap();
    b.job_is_gone(number).await;
    b.start_trellis();
    b.status_shows("ready").await;
    b.arranged();
}

#[given(
    expr = "job {int} has printed {int} lines while trellis was ending it, and trellis is open again"
)]
async fn printed_while_ended(b: &mut Bench, number: u32, count: u32) {
    let last_words = format!(
        "last() {{ {}; exit 0; }}; trap last TERM; echo waiting; while :; do :; done",
        printing(count)
    );
    b.job_does(number, &last_words);
    let file = b.output_file(number);
    wait(
        "the job to wait for its end",
        Duration::from_secs(10),
        || (fs::read_to_string(&file).ok()? == "waiting\n").then_some(()),
    )
    .await;
    b.close_terminal().await;
    b.start_trellis();
    b.status_shows("ready").await;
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

/// Prints so many lines of 20 characters, by turns to the standard output and the standard error.
fn printing(count: u32) -> String {
    format!("for i in $(seq {count}); do printf 'line %015d\n' $i >&$((1 + i % 2)); done")
}

#[when(expr = "job {int} prints {int} lines and ends")]
async fn job_prints_lines(b: &mut Bench, number: u32, count: u32) {
    b.job_does(number, &printing(count));
    b.job_is_gone(number).await;
}

/// The one process that copies the output of a running job.
fn copying(b: &Bench, number: u32) -> Pid {
    match b.copying(number)[..] {
        [one] => one,
        ref all => panic!("one process was expected to copy the output, not {all:?}"),
    }
}

/// A process that stands still, and goes on when this goes away: also when the step fails.
struct Stopped(Pid);

impl Stopped {
    fn new(pid: Pid) -> Self {
        kill_process(pid, Signal::STOP).unwrap();
        Stopped(pid)
    }
}

impl Drop for Stopped {
    fn drop(&mut self) {
        let _ = kill_process(self.0, Signal::CONT);
    }
}

#[when(
    expr = "job {int} prints {int} lines, leaves a process behind and ends, while the copying of its output stands still"
)]
async fn job_ends_uncopied(b: &mut Bench, number: u32, count: u32) {
    let _standing_still = Stopped::new(copying(b, number));
    // `$j` is the folder of the stand-in job. What is noted in `left` there is ended with the scenario.
    let script = format!("{}; sleep 60 & echo $! >>\"$j/left\"", printing(count));
    b.job_does(number, &script);
    b.job_is_gone(number).await;
}

#[when(
    expr = "the copying of job {int}'s output is killed, and after that the job prints {int} lines and ends"
)]
async fn job_ends_after_copying(b: &mut Bench, number: u32, count: u32) {
    let copying = copying(b, number);
    kill_process(copying, Signal::KILL).unwrap();
    wait(
        "the copying process to be gone",
        Duration::from_secs(10),
        || (!alive(copying.as_raw_nonzero().get())).then_some(()),
    )
    .await;
    b.job_does(number, &printing(count));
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
    wait(
        "the process that copies the job's output to be gone",
        Duration::from_secs(5),
        || b.copying(number).is_empty().then_some(()),
    )
    .await;
}

#[when(
    expr = "the copying of job {int}'s output is asked to end, and after that the job prints {string} and ends"
)]
async fn copying_asked_to_end(b: &mut Bench, number: u32, text: String) {
    let copying = copying(b, number);
    for signal in [Signal::HUP, Signal::INT, Signal::TERM] {
        // It may be gone after the first one.
        let _ = kill_process(copying, signal);
    }
    tokio::time::sleep(Duration::from_millis(500)).await;
    b.job_does(number, &format!("echo '{text}'"));
    b.job_is_gone(number).await;
}

#[when(
    expr = "job {int} prints {string} and ends, and only a second later the copying of its output goes on"
)]
async fn job_ends_before_copying(b: &mut Bench, number: u32, text: String) {
    let _standing_still = Stopped::new(copying(b, number));
    b.job_does(number, &format!("echo '{text}'"));
    b.job_is_gone(number).await;
    tokio::time::sleep(Duration::from_secs(1)).await;
}

/// Where a report says that output is missing.
fn says_incomplete(line: &str) -> bool {
    line.starts_with("output incomplete")
}

#[then(expr = "the report says that output is missing, because {string}")]
async fn report_says_missing(b: &mut Bench, reason: String) {
    let report = only_report(b).await;
    let lines: Vec<&str> = report.lines().collect();
    let said: Vec<usize> = (0..lines.len())
        .filter(|at| says_incomplete(lines[*at]))
        .collect();
    assert_eq!(said.len(), 1, "it is not said once: {report}");
    assert!(lines[said[0]].contains(&reason), "{report}");
    let output = lines.iter().position(|line| line.starts_with("output:"));
    assert!(
        said[0] < output.expect("a line about the output"),
        "{report}"
    );
}

#[then("the report does not say that output is missing")]
async fn report_says_nothing(b: &mut Bench) {
    let report = only_report(b).await;
    assert!(!report.lines().any(says_incomplete), "{report}");
}

#[then(
    expr = "the report of job {int} comes within {int} seconds, while the process it left behind is still running"
)]
async fn report_comes_soon(b: &mut Bench, number: u32, seconds: u64) {
    b.report_within(number, Duration::from_secs(seconds)).await;
    let left = fs::read_to_string(b.job_file(number, "left")).unwrap();
    let last = left.split_whitespace().last().unwrap().parse().unwrap();
    assert!(alive(last), "the process the job left behind is gone");
}

#[then(expr = "the report leaves the output out, and its file holds all {int} lines")]
async fn report_leaves_out(b: &mut Bench, count: usize) {
    let report = only_report(b).await;
    assert!(!report.contains("line 0"), "{report}");
    let output = fs::read_to_string(field(&report, "output file")).unwrap();
    assert_eq!(output.lines().count(), count);
}
