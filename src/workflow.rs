use rusqlite::types::{FromSql, FromSqlResult, ToSql, ToSqlOutput, ValueRef};
use rusqlite::{Transaction, params};
use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::{
    Error, decisions, events::append, jobs::Claim, lead::Role, project::Project, worker::Outcome,
};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Declaration {
    steps: [Role; 2],
    max_rework: u8,
    checks: Option<Checks>,
}

#[derive(Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Checks {
    pub commands: Vec<String>,
}

#[derive(Serialize, Deserialize, PartialEq)]
pub struct Workflow {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub checks: Option<Checks>,
    pub name: String,
    pub step: Role,
    pub max_rework: u8,
    pub reworks: u8,
    pub started: bool,
    pub feedback: Option<String>,
    pub review: Option<String>,
    pub draft: Option<String>,
    revision: String,
    author: Option<i64>,
}

impl FromSql for Workflow {
    fn column_result(value: ValueRef<'_>) -> FromSqlResult<Self> {
        serde_json::from_str(value.as_str()?)
            .map_err(|e| rusqlite::types::FromSqlError::Other(Box::new(e)))
    }
}

impl ToSql for Workflow {
    fn to_sql(&self) -> rusqlite::Result<ToSqlOutput<'_>> {
        Ok(json!(self).to_string().into())
    }
}

impl Workflow {
    pub fn select(project: &Project, name: &str, title: &str) -> Result<Self, Error> {
        let invalid = || {
            Error::new(
                "invalid_workflow",
                "Expected analyst/reviewer (0–1 corrections) or developer/reviewer with mandatory checks (0–3 corrections)",
            )
        };
        let declaration: Declaration = project
            .config
            .get("workflows")
            .and_then(|v| v.get(name))
            .ok_or_else(invalid)?
            .clone()
            .try_into()
            .map_err(|_| invalid())?;
        if name.is_empty()
            || !name
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-'))
            || declaration.steps[1] != Role::Reviewer
            || match (&declaration.checks, declaration.steps[0]) {
                (None, Role::Analyst) => declaration.max_rework > 1,
                (Some(checks), Role::Developer) => {
                    declaration.max_rework > 3
                        || !(1..=8).contains(&checks.commands.len())
                        || checks.commands.iter().any(|cmd| {
                            cmd.trim().is_empty()
                                || cmd.len() > 1024
                                || cmd.contains(char::is_control)
                                || cmd.contains(['|', ';', '&', '>', '<', '`', '\'', '"'])
                        })
                }
                _ => true,
            }
        {
            return Err(invalid());
        }
        Ok(Self {
            name: name.into(),
            step: declaration.steps[0],
            checks: declaration.checks,
            max_rework: declaration.max_rework,
            reworks: 0,
            started: false,
            feedback: None,
            review: None,
            draft: None,
            revision: decisions::revision(title),
            author: None,
        })
    }

    pub fn refresh(&mut self, revision: &str) {
        if self.revision != revision {
            self.step = self.author_role();
            self.author = None;
            self.draft = None;
            self.feedback = None;
            self.review = None;
            self.revision = revision.to_owned();
        }
    }

    fn author_role(&self) -> Role {
        if self.checks.is_some() {
            Role::Developer
        } else {
            Role::Analyst
        }
    }

    pub fn attempts(&self) -> i64 {
        if self.checks.is_some() {
            4 + 2 * i64::from(self.max_rework)
        } else {
            4
        }
    }

    pub fn advance(
        &mut self,
        tx: &Transaction<'_>,
        claim: &Claim,
        outcome: &Outcome,
        session: Option<&str>,
    ) -> Result<Transition, Error> {
        let Some(session) = session else {
            return Ok(Transition::Failed("missing_session"));
        };
        let reused: bool = tx.query_row(
            "SELECT EXISTS(SELECT 1 FROM runs WHERE task=?1 AND session=?2)",
            params![claim.task, session],
            |r| r.get(0),
        )?;
        if reused {
            return Ok(Transition::Failed("reused_session"));
        }
        let task_id = format!("t{}", claim.task);
        let generation = claim.generation;
        let transition = match (self.step, outcome) {
            (role, Outcome::Question { .. }) => {
                let remaining = if role != Role::Reviewer { 2 } else { 1 };
                if generation + remaining > self.attempts() {
                    Transition::Failed("attempt_limit")
                } else {
                    Transition::Waiting
                }
            }
            (Role::Analyst | Role::Developer, Outcome::Completed(value)) => {
                if generation >= self.attempts() {
                    return Ok(Transition::Failed("attempt_limit"));
                }
                self.draft = Some(value.clone());
                self.author = Some(generation);
                self.step = Role::Reviewer;
                append(
                    tx,
                    "workflow.review_requested",
                    json!({"task_id":task_id,"draft_generation":generation}),
                )?;
                Transition::Queued
            }
            (Role::Reviewer, Outcome::Approved(review)) => {
                let Some(draft) = self.draft.clone() else {
                    return Ok(Transition::Failed("missing_draft"));
                };
                self.review = Some(review.clone());
                append(
                    tx,
                    "workflow.approved",
                    json!({"task_id":task_id,"draft_generation":self.author,"generation":generation}),
                )?;
                Transition::Done(draft)
            }
            (Role::Reviewer, Outcome::Rework(feedback))
            | (Role::Developer, Outcome::CheckFailed(feedback)) => {
                self.feedback = Some(feedback.clone());
                if self.reworks >= self.max_rework {
                    return Ok(Transition::Failed("rework_limit"));
                }
                if generation + 2 > self.attempts() {
                    return Ok(Transition::Failed("attempt_limit"));
                }
                self.reworks += 1;
                self.step = self.author_role();
                append(
                    tx,
                    "workflow.rework",
                    json!({"task_id":task_id,"draft_generation":self.author,"generation":generation,"reworks":self.reworks}),
                )?;
                Transition::Queued
            }
            _ => Transition::Failed("invalid_verdict"),
        };
        Ok(transition)
    }
}

pub enum Transition {
    Queued,
    Waiting,
    Done(String),
    Failed(&'static str),
}
