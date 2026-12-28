use crate::{Error, decisions, project::Project, team::Agent};
use rusqlite::types::{FromSql, FromSqlResult, ToSql, ToSqlOutput, ValueRef};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Serialize, Deserialize, PartialEq)]
pub struct Step {
    pub name: String,
    pub temporary: bool,
    #[serde(flatten)]
    pub agent: Agent,
}

#[derive(Clone, Serialize, Deserialize, PartialEq)]
pub struct Workflow {
    pub name: String,
    pub step: String,
    pub steps: Vec<Step>,
    pub outputs: BTreeMap<String, String>,
    pub started: bool,
    revision: String,
}

impl FromSql for Workflow {
    fn column_result(value: ValueRef<'_>) -> FromSqlResult<Self> {
        let flow: Self = serde_json::from_str(value.as_str()?)
            .map_err(|e| rusqlite::types::FromSqlError::Other(Box::new(e)))?;
        if flow.steps.is_empty()
            || flow.outputs.len() > flow.steps.len()
            || flow.current().name != flow.step
        {
            return Err(rusqlite::types::FromSqlError::InvalidType);
        }
        Ok(flow)
    }
}
impl ToSql for Workflow {
    fn to_sql(&self) -> rusqlite::Result<ToSqlOutput<'_>> {
        Ok(serde_json::json!(self).to_string().into())
    }
}
pub fn valid_role(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 64
        && s.bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'_' | b'-'))
}
impl Workflow {
    pub fn assigned(name: &str, title: &str, steps: Vec<Step>) -> Self {
        Self {
            name: name.into(),
            step: steps[0].name.clone(),
            steps,
            outputs: BTreeMap::new(),
            started: false,
            revision: decisions::revision(title),
        }
    }
    pub fn select(project: &Project, name: &str, title: &str) -> Result<Self, Error> {
        let ids = project
            .team
            .workflows
            .get(name)
            .ok_or_else(|| Error::new("invalid_workflow", "Unknown workflow"))?;
        let steps = ids
            .iter()
            .map(|id| project.team.step(id))
            .collect::<Result<Vec<_>, _>>()?;
        Ok(Self::assigned(name, title, steps))
    }
    pub fn current(&self) -> &Step {
        &self.steps[self.outputs.len().min(self.steps.len() - 1)]
    }
    pub fn refresh(&mut self, revision: &str) {
        if self.revision != revision {
            self.reset();
            self.revision = revision.into();
        }
    }
    pub fn reset(&mut self) {
        self.step = self.steps[0].name.clone();
        self.started = false;
        self.outputs.clear();
    }
    pub fn advance(&mut self, value: &str) -> bool {
        self.outputs.insert(self.step.clone(), value.into());
        if let Some(next) = self.steps.get(self.outputs.len()) {
            self.step = next.name.clone();
            false
        } else {
            true
        }
    }
}
