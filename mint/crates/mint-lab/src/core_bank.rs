use std::collections::BTreeMap;
use std::sync::Mutex;

pub use mint_auditor::CoreTotals;
use mint_core::OperationId;
use serde::{Deserialize, Serialize};
use thiserror::Error;

/// A stand-in for the credit union's core banking system.
///
/// Members exist here only as masked ids such as `m-0001`. The core issues
/// operation ids, owns member balances, and is the only place a member's
/// money is recorded. The mint never sees which member an operation is for.
#[derive(Debug, Default)]
pub struct CoreBank {
    state: Mutex<CoreState>,
}

#[derive(Debug, Default)]
struct CoreState {
    members: BTreeMap<String, u64>,
    operations: BTreeMap<String, Operation>,
    next: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OperationKind {
    /// A member receives a Lightning payment.
    Receive,
    /// A member pays a Lightning invoice.
    Pay,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OperationState {
    /// Opened; the mint has not settled it.
    Pending,
    /// The member was credited after the desk issued notes.
    Credited,
    /// The member was debited and the payment went out.
    Settled,
    /// The payment failed and the member's debit was reversed.
    Reversed,
    /// The mint closed a paid quote that never issued; the core credited
    /// the member from suspense.
    Closed,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Operation {
    pub id: OperationId,
    pub member: String,
    pub kind: OperationKind,
    pub amount: u64,
    pub state: OperationState,
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum CoreError {
    #[error("member `{0}` is unknown")]
    UnknownMember(String),
    #[error("member ids must be masked, like m-0001")]
    UnmaskedMember,
    #[error("operation `{0}` is unknown")]
    UnknownOperation(String),
    #[error("operation `{id}` is {state:?}")]
    WrongState { id: String, state: OperationState },
    #[error("member `{member}` has {balance}; the payment needs {needed}")]
    Insufficient {
        member: String,
        balance: u64,
        needed: u64,
    },
}

impl CoreBank {
    pub fn new() -> Self {
        Self::default()
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, CoreState> {
        self.state
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    pub fn open_member(&self, masked_id: &str, balance: u64) -> Result<(), CoreError> {
        let masked = masked_id
            .strip_prefix("m-")
            .is_some_and(|rest| !rest.is_empty() && rest.chars().all(|ch| ch.is_ascii_digit()));
        if !masked {
            return Err(CoreError::UnmaskedMember);
        }
        self.lock().members.insert(masked_id.to_string(), balance);
        Ok(())
    }

    pub fn balance(&self, member: &str) -> Result<u64, CoreError> {
        self.lock()
            .members
            .get(member)
            .copied()
            .ok_or_else(|| CoreError::UnknownMember(member.to_string()))
    }

    fn open(
        &self,
        member: &str,
        kind: OperationKind,
        amount: u64,
    ) -> Result<OperationId, CoreError> {
        let mut state = self.lock();
        if !state.members.contains_key(member) {
            return Err(CoreError::UnknownMember(member.to_string()));
        }
        state.next += 1;
        let id: OperationId = format!("op-{:06}", state.next)
            .parse()
            .map_err(|_| CoreError::UnknownOperation(String::new()))?;
        state.operations.insert(
            id.to_string(),
            Operation {
                id: id.clone(),
                member: member.to_string(),
                kind,
                amount,
                state: OperationState::Pending,
            },
        );
        Ok(id)
    }

    pub fn begin_receive(&self, member: &str, amount: u64) -> Result<OperationId, CoreError> {
        self.open(member, OperationKind::Receive, amount)
    }

    /// Debits the member up front, the way a core places a hold.
    pub fn begin_pay(&self, member: &str, amount: u64) -> Result<OperationId, CoreError> {
        {
            let state = self.lock();
            let balance = state
                .members
                .get(member)
                .copied()
                .ok_or_else(|| CoreError::UnknownMember(member.to_string()))?;
            if balance < amount {
                return Err(CoreError::Insufficient {
                    member: member.to_string(),
                    balance,
                    needed: amount,
                });
            }
        }
        let id = self.open(member, OperationKind::Pay, amount)?;
        let mut state = self.lock();
        if let Some(balance) = state.members.get_mut(member) {
            *balance -= amount;
        }
        Ok(id)
    }

    fn transition(
        &self,
        id: &OperationId,
        from: OperationState,
        to: OperationState,
        credit: bool,
    ) -> Result<Operation, CoreError> {
        let mut state = self.lock();
        let operation = state
            .operations
            .get_mut(id.as_str())
            .ok_or_else(|| CoreError::UnknownOperation(id.to_string()))?;
        if operation.state != from {
            return Err(CoreError::WrongState {
                id: id.to_string(),
                state: operation.state,
            });
        }
        operation.state = to;
        let operation = operation.clone();
        if credit && let Some(balance) = state.members.get_mut(&operation.member) {
            *balance += operation.amount;
        }
        Ok(operation)
    }

    /// The desk issued notes for a receive: credit the member.
    pub fn credit(&self, id: &OperationId) -> Result<Operation, CoreError> {
        self.transition(id, OperationState::Pending, OperationState::Credited, true)
    }

    /// The melt paid: the debit stands.
    pub fn settle(&self, id: &OperationId) -> Result<Operation, CoreError> {
        self.transition(id, OperationState::Pending, OperationState::Settled, false)
    }

    /// The melt failed: return the debit.
    pub fn reverse(&self, id: &OperationId) -> Result<Operation, CoreError> {
        self.transition(id, OperationState::Pending, OperationState::Reversed, true)
    }

    /// The mint closed a paid receive that never issued. The payer's money
    /// arrived, so the core credits the member from suspense.
    pub fn close(&self, id: &OperationId) -> Result<Operation, CoreError> {
        self.transition(id, OperationState::Pending, OperationState::Closed, true)
    }

    pub fn operation(&self, id: &OperationId) -> Option<Operation> {
        self.lock().operations.get(id.as_str()).cloned()
    }

    pub fn totals(&self, unit: &str) -> CoreTotals {
        let state = self.lock();
        let mut totals = CoreTotals {
            unit: unit.to_string(),
            member_liabilities_minor: state.members.values().sum(),
            ..CoreTotals::default()
        };
        for operation in state.operations.values() {
            let amount = i64::try_from(operation.amount).unwrap_or(i64::MAX);
            match (operation.kind, operation.state) {
                (OperationKind::Receive, OperationState::Credited) => {
                    totals.net_settled_minor += amount
                }
                (OperationKind::Receive, OperationState::Closed) => {
                    totals.closed_minor += operation.amount
                }
                (OperationKind::Pay, OperationState::Settled) => totals.net_settled_minor -= amount,
                _ => {}
            }
        }
        totals
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn core_keeps_members_masked_and_balances_straight() {
        let core = CoreBank::new();
        assert_eq!(
            core.open_member("Alice Smith", 0),
            Err(CoreError::UnmaskedMember)
        );
        core.open_member("m-0001", 1_000).expect("member");
        let receive = core.begin_receive("m-0001", 500).expect("receive");
        core.credit(&receive).expect("credit");
        assert_eq!(core.balance("m-0001").expect("balance"), 1_500);
        let pay = core.begin_pay("m-0001", 700).expect("pay");
        assert_eq!(core.balance("m-0001").expect("balance"), 800);
        core.reverse(&pay).expect("reverse");
        assert_eq!(core.balance("m-0001").expect("balance"), 1_500);
        assert!(matches!(
            core.settle(&pay),
            Err(CoreError::WrongState { .. })
        ));
        assert!(matches!(
            core.begin_pay("m-0001", 9_999),
            Err(CoreError::Insufficient { .. })
        ));
        let totals = core.totals("sat");
        assert_eq!(totals.member_liabilities_minor, 1_500);
        assert_eq!(totals.net_settled_minor, 500);
    }
}
