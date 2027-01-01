#![forbid(unsafe_code)]
//! A load between its document and its parts, while page scripts run.
use super::{Context, Load, Stage};
use crate::scripts::Step;
use crate::{Effect, Reason, Ticket};
use protocol::ScriptReply;

impl Load {
    pub(super) fn follow(
        &mut self,
        step: Step,
        context: &Context,
        out: &mut Vec<Effect>,
    ) -> Result<(), Reason> {
        match step {
            Step::Go(effect) => out.push(effect),
            Step::Done(page, sequence, sheets) => {
                self.gather_from(page, sequence, sheets, context, out)?;
            }
        }
        Ok(())
    }

    pub fn scripted(
        &mut self,
        ticket: Ticket,
        result: Result<ScriptReply, Reason>,
        context: &Context,
        out: &mut Vec<Effect>,
    ) -> Result<(), Reason> {
        match &mut self.stage {
            Stage::Scripting(scripts) if scripts.awaits(ticket) => {
                let step = scripts.ran(result);
                self.follow(step, context, out)
            }
            _ => Ok(()),
        }
    }
}
