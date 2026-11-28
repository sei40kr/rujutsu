//! Revert action: apply the reverse of the picked revisions (default: the
//! revision at point) at the picked destination (default: onto `@`).

use crate::jj::op::{Revert, RevertDestination, Revset};
use crate::ui::transient::RevertChoices;

use super::super::App;

impl App {
    pub(super) fn revert_action(&mut self, c: RevertChoices) {
        let destination = match (c.onto, c.after, c.before) {
            (_, Some(after), Some(before)) => RevertDestination::Between { after, before },
            (_, Some(after), None) => RevertDestination::After(after),
            (_, None, Some(before)) => RevertDestination::Before(before),
            (onto, None, None) => {
                RevertDestination::Onto(onto.unwrap_or_else(Revset::working_copy))
            }
        };
        let op = Revert {
            revisions: c.revisions.unwrap_or_else(|| self.rev_at_point()),
            destination,
        };
        self.run_bg(format!("revert {}", op.revisions), move |jj| jj.revert(&op));
    }
}
