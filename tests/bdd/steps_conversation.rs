//! The sentences of `specs/truth/features/cli/conversation/dsl.md`.

use std::time::Duration;

use cucumber::gherkin::Step;
use cucumber::{given, then, when};

use crate::harness::{Bench, alive, assert_same_text, long_text, wait};
use crate::steps_shared::{QUIET, column};

#[given(expr = "the operator has chosen the workspace {string}")]
async fn workspace_chosen(b: &mut Bench, workspace: String) {
    b.choose_workspace(&workspace, true);
}

#[given("no workspace is chosen")]
async fn no_workspace(b: &mut Bench) {
    b.env.remove("TELL_ME_HOME");
}

#[given("the chosen workspace is not a folder")]
async fn workspace_missing(b: &mut Bench) {
    b.choose_workspace("missing", false);
}

#[given(expr = "the operator has typed {string} without sending it")]
async fn typed(b: &mut Bench, text: String) {
    b.term().type_keys(&text);
    b.input_holds(&text).await;
}

#[given(expr = "a reply has appeared after the operator typed {string}")]
async fn reply_while_typing(b: &mut Bench, text: String) {
    b.ensure_conversation().await;
    b.hold_turn("which trees do we have?").await;
    b.term().type_keys(&text);
    b.input_holds(&text).await;
    let run = b.release();
    b.run_ends(run).await;
    b.screen_shows("reply to: which trees do we have?").await;
    b.status_shows("ready").await;
    b.arranged();
}

#[given(expr = "the turn for {string} will fail with exit code {int}, saying {string}")]
async fn turn_will_fail(b: &mut Bench, _prompt: String, code: i32, reason: String) {
    b.ensure_conversation().await;
    b.next_run_does(&format!("echo '{reason}' >&2; exit {code}"));
    b.arranged();
}

#[given("a turn has failed in the open conversation")]
async fn turn_has_failed(b: &mut Bench) {
    b.ensure_conversation().await;
    b.next_run_does("echo 'out of order' >&2; exit 3");
    b.send("hello").await;
    b.run_ends(b.before + 1).await;
    b.status_shows("ready").await;
    b.arranged();
}

#[given(
    expr = "the reply to {string} will hold sequences that clear the screen and rename the window"
)]
async fn reply_with_sequences(b: &mut Bench, _prompt: String) {
    b.ensure_conversation().await;
    b.next_run_does(r"printf 'before the sequence\n\033[2J\033[3J\033[H\033]0;taken\007after the sequence\n'; exit 0");
    b.arranged();
}

#[given(expr = "the turn for {string} will leave a process behind that keeps its output open")]
async fn process_left_behind(b: &mut Bench, _prompt: String) {
    b.ensure_conversation().await;
    b.next_run_does("\"$STANDIN_HELPER\" standin detach sleep 60 & echo $! >\"$run/left\"; exit 0");
    b.arranged();
}

#[when("trellis is started without a terminal")]
async fn started_without_terminal(b: &mut Bench) {
    b.run_outside(&[]).await;
}

#[when("the operator sends an empty line")]
async fn sends_empty_line(b: &mut Bench) {
    b.term().type_keys("\r");
}

#[when("the operator pastes these lines and sends them:")]
async fn pastes(b: &mut Bench, step: &Step) {
    let lines = column(step);
    assert!(
        b.term().bracketed_paste(),
        "trellis has not asked the terminal to mark a paste"
    );
    // A terminal sends the line breaks of a paste as carriage returns.
    b.term()
        .type_keys(&format!("\x1b[200~{}\x1b[201~", lines.join("\r")));
    let (term, end) = (b.term(), lines.last().unwrap());
    wait(
        "the pasted text on the input line",
        Duration::from_secs(10),
        || {
            term.cursor_line()
                .0
                .trim_end()
                .ends_with(end.as_str())
                .then_some(())
        },
    )
    .await;
    b.term().type_keys("\r");
    b.input_holds("").await;
}

#[when(expr = "the operator adds {string} and sends the line")]
async fn adds_and_sends(b: &mut Bench, text: String) {
    b.term().type_keys(&format!("{text}\r"));
    b.input_holds("").await;
}

#[when(expr = "the agent reports the progress {string}")]
async fn agent_reports(b: &mut Bench, text: String) {
    b.agent_runs(&format!("echo '{text}' >&3")).await;
}

/// Pastes a text of `length` characters as a terminal does and waits until its end is on the input line.
async fn paste_long(b: &mut Bench, length: usize) {
    assert!(
        b.term().bracketed_paste(),
        "trellis has not asked the terminal to mark a paste"
    );
    b.pasted = long_text(length);
    let keys = format!("\x1b[200~{}\x1b[201~", b.pasted);
    b.term().type_keys(&keys);
    let end = b.pasted[length - 40..].to_string();
    let term = b.term();
    wait(
        "the end of the pasted text on the input line",
        Duration::from_secs(60),
        || term.cursor_line().0.contains(&end).then_some(()),
    )
    .await;
}

#[when(expr = "the operator pastes a text of {int} characters and sends it")]
async fn pastes_long(b: &mut Bench, length: usize) {
    paste_long(b, length).await;
    b.term().type_keys("\r");
}

#[given(expr = "a pasted text of {int} characters was not sent because it is too long")]
async fn long_text_refused(b: &mut Bench, length: usize) {
    b.ensure_conversation().await;
    paste_long(b, length).await;
    b.term().type_keys("\r");
    b.screen_shows("the prompt is too long").await;
    b.arranged();
}

#[when("the operator deletes the last character and sends the line")]
async fn deletes_one_and_sends(b: &mut Bench) {
    // Backspace, then Enter.
    b.term().type_keys("\x7f\r");
}

#[then("one turn runs with exactly the pasted text")]
async fn one_turn_with_pasted(b: &mut Bench) {
    b.run_ends(b.before + 1).await;
    tokio::time::sleep(QUIET).await;
    assert_eq!(b.started(), b.before + 1, "more than one turn has run");
    assert_same_text(&b.prompt(b.before + 1), &b.pasted);
}

#[then(expr = "one turn runs with exactly the first {int} characters of the pasted text")]
async fn one_turn_with_first(b: &mut Bench, length: usize) {
    b.run_ends(b.before + 1).await;
    tokio::time::sleep(QUIET).await;
    assert_eq!(b.started(), b.before + 1, "more than one turn has run");
    assert_same_text(&b.prompt(b.before + 1), &b.pasted[..length]);
}

#[then("the input line still holds the end of the pasted text")]
async fn input_holds_pasted_end(b: &mut Bench) {
    tokio::time::sleep(Duration::from_millis(200)).await;
    let end = b.pasted[b.pasted.len() - 40..].to_string();
    let line = b.term().cursor_line().0;
    assert!(line.contains(&end), "the input line holds {line:?}");
}

#[then("one turn runs with exactly these lines:")]
async fn one_turn_with_lines(b: &mut Bench, step: &Step) {
    b.run_ends(b.before + 1).await;
    tokio::time::sleep(QUIET).await;
    assert_eq!(b.started(), b.before + 1, "more than one turn has run");
    assert_eq!(b.prompt(b.before + 1), column(step).join("\n"));
}

#[then(expr = "the input line still holds {string}")]
async fn input_still_holds(b: &mut Bench, text: String) {
    // Not before the turn is over: its end must not touch the line either.
    b.status_shows("ready").await;
    tokio::time::sleep(Duration::from_millis(200)).await;
    assert!(
        b.term().cursor_line().0.contains(&text),
        "the input line is {:?}",
        b.term().cursor_line()
    );
    assert!(
        b.term().cursor_line_is_last(),
        "something is below the input line"
    );
    b.input_holds(&text).await;
}

#[then("the control sequences have had no effect")]
async fn sequences_without_effect(b: &mut Bench) {
    b.status_shows("ready").await;
    let text = b.term().text();
    let place = |part: &str| {
        text.find(part)
            .unwrap_or_else(|| panic!("{part:?} is not on the screen:\n{text}"))
    };
    let places = [
        "trellis · ",
        "› show it",
        "before the sequence",
        "after the sequence",
    ]
    .map(place);
    assert!(
        places.is_sorted(),
        "the order is wrong:
{text}"
    );
    let titles = b.term().titles();
    assert!(
        !titles.iter().any(|title| title.contains("taken")),
        "the window was renamed: {titles:?}"
    );
}

/// A line of a long reply, long enough that a few hundred of them are more than a terminal keeps unread.
fn reply_line(n: usize) -> String {
    format!(
        "reply line {n:05} - what a terminal has to take in, also after it has not read for a while -"
    )
}

#[given(expr = "the reply to {string} will have {int} lines")]
async fn long_reply(b: &mut Bench, _prompt: String, lines: usize) {
    b.ensure_conversation().await;
    let line = reply_line(0).replace("00000", "%05d");
    b.next_run_does(&format!(
        "i=1; while [ $i -le {lines} ]; do printf '{line}\\n' $i; i=$((i + 1)); done; exit 0"
    ));
    b.arranged();
}

#[when(
    expr = "the operator sends the prompt {string} to a terminal that does not read for {int} seconds"
)]
async fn sends_to_deaf(b: &mut Bench, prompt: String, seconds: u64) {
    b.term().type_keys(&prompt);
    b.input_holds(&prompt).await;
    b.term().reads(false);
    b.term().type_keys("\r");
    tokio::time::sleep(Duration::from_secs(seconds)).await;
    b.term().reads(true);
}

#[when(
    expr = "the operator sends the prompt {string} to a terminal that reads {int} bytes a second"
)]
async fn sends_to_slow(b: &mut Bench, prompt: String, pace: usize) {
    b.term().type_keys(&prompt);
    b.input_holds(&prompt).await;
    b.term().reads_at(pace);
    b.term().type_keys("\r");
}

#[then(expr = "the screen shows all {int} lines of the reply, in their order")]
async fn all_lines_shown(b: &mut Bench, lines: usize) {
    b.run_ends(b.before + 1).await;
    // The terminal has a lot to catch up with, and may be slow. The screen is judged when it has come to rest: the
    // status line says `ready`, and nothing on it has changed for a second and a half. A minute is the most that is
    // waited for that; a `ready` alone is not enough, there was one before the prompt.
    let term = b.term();
    let end = std::time::Instant::now() + Duration::from_secs(60);
    let (mut before, mut since) = (String::new(), std::time::Instant::now());
    while std::time::Instant::now() < end {
        let now = term.text();
        if now != before {
            (before, since) = (now, std::time::Instant::now());
        } else if since.elapsed() > Duration::from_millis(1500)
            && term.status_line().contains("ready")
        {
            break;
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    let text = b.term().text();
    let shown: Vec<&str> = text
        .lines()
        .filter(|l| l.starts_with("reply line "))
        .collect();
    let wanted: Vec<String> = (1..=lines).map(reply_line).collect();
    let first_wrong = shown
        .iter()
        .zip(&wanted)
        .position(|(a, b)| a.trim_end() != b)
        .unwrap_or(shown.len().min(wanted.len()));
    assert!(
        shown.len() == lines && first_wrong == lines,
        "{} of {lines} lines are on the screen; the first that is missing or wrong is line {}",
        shown.len(),
        first_wrong + 1
    );
}

#[then("the turn ends although the process is still there")]
async fn turn_ends_without_the_process(b: &mut Bench) {
    let run = b.before + 1;
    b.run_ends(run).await;
    let term = b.term();
    wait("the turn to end", Duration::from_secs(5), || {
        term.status_line().contains("ready").then_some(())
    })
    .await;
    let pid: i32 = std::fs::read_to_string(b.run_file(run, "left"))
        .unwrap()
        .trim()
        .parse()
        .unwrap();
    assert!(alive(pid), "the process left behind is gone");
    // The shell wrote the number down before the process had moved into its session.
    let own = rustix::process::Pid::from_raw(pid).unwrap();
    wait("a session of its own", Duration::from_secs(5), || {
        (rustix::process::getsid(Some(own)).ok()? == own).then_some(())
    })
    .await;
}
