#![forbid(unsafe_code)]
use crate::{Result, valid};
use std::collections::BTreeMap;
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Scope {
    pub principal: String,
    pub tenant: String,
    pub session: String,
    pub view: String,
    pub object: String,
    pub permission: String,
    pub action: String,
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Event {
    pub scope: Scope,
    pub id: String,
    pub revision: i64,
    pub input: String,
}
pub struct Grant {
    pub scope: Scope,
    pub sensitive: bool,
    pub validate: fn(&str) -> bool,
}
#[derive(Default)]
pub struct Gate {
    used: BTreeMap<String, Event>,
}
impl Gate {
    /// The host supplies a freshly authorized grant and trusted confirmation.
    /// True consumes a new event before dispatch. False acknowledges a retry.
    /// # Errors
    /// Denies missing or mismatched grants, invalid input and stale writes.
    pub fn consume(
        &mut self,
        grant: Option<&Grant>,
        event: Event,
        current: i64,
        confirmed: bool,
    ) -> Result<bool> {
        let g = grant.ok_or("E_DENIED")?;
        let scope = &g.scope;
        if [
            &scope.principal,
            &scope.session,
            &scope.tenant,
            &scope.object,
            &scope.view,
            &scope.permission,
            &scope.action,
        ]
        .iter()
        .any(|v| v.is_empty())
            || g.scope != event.scope
            || !valid(&event.id)
            || event.input.len() > 1024
            || !(g.validate)(&event.input)
            || (g.sensitive && !confirmed)
        {
            return Err("E_DENIED");
        }
        if let Some(previous) = self.used.get(&event.id) {
            return if previous == &event {
                Ok(false)
            } else {
                Err("E_DENIED")
            };
        }
        if !(1..=crate::MAX).contains(&current) || event.revision != current {
            return Err("E_REV");
        }
        if self.used.len() >= 8192 {
            return Err("E_LIMIT");
        }
        self.used.insert(event.id.clone(), event);
        Ok(true)
    }
}
