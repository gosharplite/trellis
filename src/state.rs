//! The StateFolder: what trellis keeps in its workspace. The tables are those of `specs/truth/data/data-model.dbml`.

use std::fs::{self, DirBuilder, File, OpenOptions, TryLockError};
use std::io::{self, ErrorKind, Write};
use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt, PermissionsExt};
use std::path::{Path, PathBuf};
use std::process::ExitStatus;

use serde::{Deserialize, Serialize};

use crate::queue::Prompt;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum JobState {
    Running,
    Ended,
    CutOff,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Job {
    pub number: u32,
    pub command: String,
    pub state: JobState,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub exit_code: Option<i32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub signal: Option<i32>,
    /// Only when cut off: nobody has ended the job.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub trellis_killed: bool,
    /// Why not all of the output is in its file, when trellis was told so while it ran.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub incomplete: Option<String>,
}

impl Job {
    pub fn end(&mut self, status: ExitStatus) {
        use std::os::unix::process::ExitStatusExt;
        self.state = JobState::Ended;
        self.exit_code = status.code();
        self.signal = status.signal();
    }

    /// Notes why not all of the output is in its file, or that all of it is. Says whether that is news.
    pub fn output_became(&mut self, missing: Option<String>) -> bool {
        let news = self.incomplete != missing;
        self.incomplete = missing;
        news
    }

    /// How the job ended, in words.
    pub fn result(&self) -> String {
        match (self.state, self.exit_code, self.signal) {
            (JobState::Running, ..) => "still running".to_string(),
            (JobState::CutOff, ..) if self.trellis_killed => {
                "cut off when trellis was killed; it may still be running and was not started again"
                    .to_string()
            }
            (JobState::CutOff, ..) => {
                "cut off when trellis ended; it was not started again".to_string()
            }
            (JobState::Ended, _, Some(signal)) => format!("ended by signal {signal}"),
            (JobState::Ended, code, None) => format!("exit code {}", code.unwrap_or_default()),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Place {
    Waiting,
    Running,
    /// Its turn has been ended with its trellis.
    CutOff,
}

/// A prompt that has not had its whole turn yet.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Pending {
    pub position: usize,
    pub place: Place,
    #[serde(flatten)]
    pub prompt: Prompt,
}

#[derive(Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct State {
    pub jobs: Vec<Job>,
    pub prompts: Vec<Pending>,
}

impl State {
    /// A number no job of this workspace has had.
    pub fn next_job(&self) -> u32 {
        self.jobs.iter().map(|job| job.number).max().unwrap_or(0) + 1
    }

    /// A job that is known to be listed.
    pub fn job(&mut self, number: u32) -> &mut Job {
        self.jobs
            .iter_mut()
            .find(|job| job.number == number)
            .expect("a listed job")
    }
}

/// The folder, held by this trellis for as long as the value lives.
pub struct Folder {
    path: PathBuf,
    _lock: File,
}

impl Folder {
    /// Takes the workspace's folder and reads what was kept there.
    pub fn open(workspace: &Path) -> Result<(Self, State), String> {
        let path = workspace.join(".trellis");
        let failed = |error: io::Error| format!("{} cannot be used: {error}", path.display());
        private_folder(&path).map_err(failed)?;
        private_folder(&path.join("jobs")).map_err(failed)?;
        let lock = private_file(&path.join("lock")).map_err(failed)?;
        match lock.try_lock() {
            Ok(()) => {}
            Err(TryLockError::WouldBlock) => {
                return Err(format!(
                    "this workspace is already open in another trellis: {}",
                    workspace.display()
                ));
            }
            Err(TryLockError::Error(error)) => return Err(failed(error)),
        }
        let folder = Folder { path, _lock: lock };
        let state = folder.load()?;
        Ok((folder, state))
    }

    fn load(&self) -> Result<State, String> {
        let file = self.path.join("state.json");
        let unreadable = |error: String| {
            let error = error.replace('\n', " ");
            format!(
                "the kept state cannot be read, and was left as it is: {}: {error}",
                file.display()
            )
        };
        match fs::read(&file) {
            Ok(text) => {
                serde_json::from_slice(&text).map_err(|error| unreadable(error.to_string()))
            }
            Err(error) if error.kind() == ErrorKind::NotFound => Ok(State::default()),
            Err(error) => Err(unreadable(error.to_string())),
        }
    }

    /// Replaces the kept state as a whole.
    pub fn save(&self, state: &State) -> io::Result<()> {
        let new = self.path.join("state.json.new");
        let mut file = private_file(&new)?;
        file.set_len(0)?;
        serde_json::to_writer_pretty(&mut file, state)?;
        file.write_all(b"\n")?;
        file.sync_data()?;
        fs::rename(new, self.path.join("state.json"))
    }

    pub fn log_path(&self, number: u32) -> PathBuf {
        self.path.join(format!("jobs/{number}.log"))
    }

    /// Takes back the file of a job that could not be started.
    pub fn remove_log(&self, number: u32) {
        let log = self.log_path(number);
        let _ = fs::remove_file(crate::process::incomplete_mark(&log));
        let _ = fs::remove_file(log);
    }

    /// An empty file for the output of a job, without the mark of an earlier one: a start that failed gives its number
    /// back, and a mark that is still there would speak of the wrong job.
    pub fn create_log(&self, number: u32) -> io::Result<File> {
        let log = self.log_path(number);
        match fs::remove_file(crate::process::incomplete_mark(&log)) {
            Err(error) if error.kind() != ErrorKind::NotFound => return Err(error),
            _ => {}
        }
        let file = private_file(&log)?;
        file.set_len(0)?;
        Ok(file)
    }
}

fn private_folder(path: &Path) -> io::Result<()> {
    match DirBuilder::new().mode(0o700).create(path) {
        Err(error) if error.kind() == ErrorKind::AlreadyExists => {}
        result => return result,
    }
    fs::set_permissions(path, fs::Permissions::from_mode(0o700))
}

fn private_file(path: &Path) -> io::Result<File> {
    OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(false)
        .mode(0o600)
        .open(path)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn job(number: u32) -> Job {
        Job {
            number,
            command: "true".into(),
            state: JobState::Ended,
            exit_code: Some(0),
            signal: None,
            trellis_killed: false,
            incomplete: None,
        }
    }

    fn mode(path: &Path) -> u32 {
        fs::metadata(path).unwrap().permissions().mode() & 0o777
    }

    #[test]
    fn what_is_kept_is_closed_to_other_users() {
        let workspace = tempfile::tempdir().unwrap();
        let (folder, state) = Folder::open(workspace.path()).unwrap();
        folder.save(&state).unwrap();
        folder.create_log(1).unwrap();
        for name in [".trellis", ".trellis/jobs"] {
            assert_eq!(mode(&workspace.path().join(name)), 0o700, "{name}");
        }
        for name in ["lock", "state.json", "jobs/1.log"] {
            assert_eq!(
                mode(&workspace.path().join(".trellis").join(name)),
                0o600,
                "{name}"
            );
        }
    }

    #[test]
    fn a_new_log_starts_without_the_mark_of_an_earlier_one() {
        let workspace = tempfile::tempdir().unwrap();
        let (folder, _) = Folder::open(workspace.path()).unwrap();
        let mark = crate::process::incomplete_mark(&folder.log_path(1));
        fs::write(&mark, "No such file or directory\n").unwrap();
        folder.create_log(1).unwrap();
        assert!(!mark.exists());
        // One that cannot be taken away would speak of the new job: there is no log then, and so no job.
        fs::create_dir(&mark).unwrap();
        assert!(folder.create_log(1).is_err());
    }

    #[test]
    fn a_folder_that_was_open_to_others_is_closed() {
        let workspace = tempfile::tempdir().unwrap();
        let path = workspace.path().join(".trellis");
        fs::create_dir(&path).unwrap();
        fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
        Folder::open(workspace.path()).unwrap();
        assert_eq!(mode(&path), 0o700);
    }

    #[test]
    fn a_job_number_is_not_used_again_after_a_new_start() {
        let workspace = tempfile::tempdir().unwrap();
        let (folder, mut state) = Folder::open(workspace.path()).unwrap();
        assert_eq!(state.next_job(), 1);
        state.jobs = vec![job(1), job(2)];
        folder.save(&state).unwrap();
        drop(folder);
        let (_folder, state) = Folder::open(workspace.path()).unwrap();
        assert_eq!(state.next_job(), 3);
    }

    #[test]
    fn the_state_is_kept_as_the_data_model_names_it() {
        let state = State {
            jobs: vec![
                Job {
                    state: JobState::CutOff,
                    exit_code: None,
                    ..job(1)
                },
                Job {
                    state: JobState::CutOff,
                    exit_code: None,
                    trellis_killed: true,
                    ..job(2)
                },
                Job {
                    incomplete: Some("No space left on device".into()),
                    ..job(3)
                },
            ],
            prompts: vec![
                Pending {
                    position: 1,
                    place: Place::Running,
                    prompt: Prompt::Operator { text: "a".into() },
                },
                Pending {
                    position: 2,
                    place: Place::Waiting,
                    prompt: Prompt::Report { job_number: 1 },
                },
            ],
        };
        let kept = serde_json::to_value(&state).unwrap();
        let expected = serde_json::json!({
            "jobs": [
                {"number": 1, "command": "true", "state": "cut_off"},
                {"number": 2, "command": "true", "state": "cut_off", "trellis_killed": true},
                {"number": 3, "command": "true", "state": "ended", "exit_code": 0,
                 "incomplete": "No space left on device"},
            ],
            "prompts": [
                {"position": 1, "place": "running", "source": "operator", "text": "a"},
                {"position": 2, "place": "waiting", "source": "report", "job_number": 1},
            ],
        });
        assert_eq!(kept, expected);
        assert_eq!(serde_json::from_value::<State>(kept).unwrap(), state);
    }
}
