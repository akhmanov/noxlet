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
}

#[derive(Serialize, Deserialize, PartialEq)]
pub struct Workflow {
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
                "Expected a named workflow with steps ['analyst','reviewer'] and max_rework 0 or 1",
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
            || declaration.steps != [Role::Analyst, Role::Reviewer]
            || declaration.max_rework > 1
        {
            return Err(invalid());
        }
        Ok(Self {
            name: name.into(),
            step: Role::Analyst,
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
            self.step = Role::Analyst;
            self.author = None;
            self.draft = None;
            self.feedback = None;
            self.review = None;
            self.revision = revision.to_owned();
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
                let remaining = if role == Role::Analyst { 2 } else { 1 };
                if generation + remaining > 4 {
                    Transition::Failed("attempt_limit")
                } else {
                    Transition::Waiting
                }
            }
            (Role::Analyst, Outcome::Completed(value)) => {
                if generation >= 4 {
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
            (Role::Reviewer, Outcome::Rework(feedback)) => {
                self.feedback = Some(feedback.clone());
                if self.reworks >= self.max_rework {
                    return Ok(Transition::Failed("rework_limit"));
                }
                if generation + 2 > 4 {
                    return Ok(Transition::Failed("attempt_limit"));
                }
                self.reworks += 1;
                self.step = Role::Analyst;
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
