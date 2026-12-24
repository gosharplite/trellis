//! The order of prompts and reports.

use serde::{Deserialize, Serialize};

/// The input of a turn, by its source.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "source", rename_all = "snake_case")]
pub enum Prompt {
    Operator { text: String },
    Report { job_number: u32 },
}

/// What waits for a turn.
#[derive(Default)]
pub struct Queue {
    /// Reports from before the last start, and reports whose turn could not be started or failed. They wait until a prompt of the
    /// operator has been answered.
    held: Vec<u32>,
    /// Everything else, in the order it came.
    waiting: Vec<Prompt>,
}

impl Queue {
    pub fn holding(reports: Vec<u32>) -> Self {
        Queue {
            held: reports,
            waiting: Vec::new(),
        }
    }

    pub fn push(&mut self, prompt: Prompt) {
        self.waiting.push(prompt);
    }

    /// The next prompt to run: the operator's oldest, or else the oldest report.
    pub fn next(&mut self) -> Option<Prompt> {
        let operator = self
            .waiting
            .iter()
            .position(|prompt| matches!(prompt, Prompt::Operator { .. }));
        let next = operator.unwrap_or(0);
        (next < self.waiting.len()).then(|| self.waiting.remove(next))
    }

    /// Puts a report back whose turn could not be started or failed.
    pub fn hold(&mut self, job_number: u32) {
        self.held.push(job_number);
    }

    /// The operator is here and has been answered: the held reports may run, before the newer ones.
    pub fn release_held(&mut self) {
        let held = self
            .held
            .drain(..)
            .map(|job_number| Prompt::Report { job_number });
        self.waiting.splice(..0, held);
    }

    pub fn held(&self) -> usize {
        self.held.len()
    }

    /// The prompts and the reports that wait for the end of a turn.
    pub fn counts(&self) -> (usize, usize) {
        let prompts = self
            .waiting
            .iter()
            .filter(|prompt| matches!(prompt, Prompt::Operator { .. }))
            .count();
        (prompts, self.waiting.len() - prompts)
    }

    /// Everything that waits, in the order it came.
    pub fn all(&self) -> Vec<Prompt> {
        let held = self
            .held
            .iter()
            .map(|&job_number| Prompt::Report { job_number });
        held.chain(self.waiting.iter().cloned()).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn operator(text: &str) -> Prompt {
        Prompt::Operator {
            text: text.to_string(),
        }
    }

    fn report(job_number: u32) -> Prompt {
        Prompt::Report { job_number }
    }

    #[test]
    fn the_operator_goes_first_and_each_source_keeps_its_order() {
        let mut queue = Queue::default();
        for prompt in [report(1), operator("a"), report(2), operator("b")] {
            queue.push(prompt);
        }
        assert_eq!(queue.counts(), (2, 2));
        let order: Vec<Prompt> = std::iter::from_fn(|| queue.next()).collect();
        assert_eq!(order, [operator("a"), operator("b"), report(1), report(2)]);
    }

    #[test]
    fn held_reports_wait_for_their_release_and_then_go_before_newer_ones() {
        let mut queue = Queue::holding(vec![1, 2]);
        queue.push(report(3));
        assert_eq!(queue.all(), [report(1), report(2), report(3)]);
        assert_eq!(queue.next(), Some(report(3)));
        assert_eq!(queue.next(), None);
        queue.push(report(4));
        queue.hold(3);
        assert_eq!(queue.held(), 3);
        queue.release_held();
        let order: Vec<Prompt> = std::iter::from_fn(|| queue.next()).collect();
        assert_eq!(order, [report(1), report(2), report(3), report(4)]);
    }
}
