use quay::{ActionKind, Intent, Ledger};

/// What the threshold rule says about one operation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Admission {
    /// No threshold applies, or the amount is within it.
    Allowed,
    /// Over the threshold, released by this approved intent.
    Released { intent_id: String },
    /// Over the threshold with no matching release. The operation waits.
    Held { threshold: u64 },
}

/// Applies the profile threshold for `unit` to one core operation.
///
/// A release matches only the operation it names, in the same unit, for at
/// least the amount being moved.
pub fn admit(ledger: &Ledger, unit: &str, amount: u64, operation_id: &str) -> Admission {
    let Some(threshold) = ledger.threshold_for(unit) else {
        return Admission::Allowed;
    };
    if amount <= threshold {
        return Admission::Allowed;
    }
    match find_release(ledger, unit, amount, operation_id) {
        Some(intent) => Admission::Released {
            intent_id: intent.id.clone(),
        },
        None => Admission::Held { threshold },
    }
}

pub fn find_release<'a>(
    ledger: &'a Ledger,
    unit: &str,
    amount: u64,
    operation_id: &str,
) -> Option<&'a Intent> {
    ledger.approvals().into_iter().find(|intent| {
        intent.kind == ActionKind::ThresholdRelease
            && intent.subject.as_deref() == Some(operation_id)
            && intent.unit.as_deref() == Some(unit)
            && intent
                .amount_minor
                .is_some_and(|released| released >= amount)
    })
}

/// A mint-control intent that is approved and waiting for the mint to act.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MintControl {
    Halt { unit: String, intent_id: String },
    Resume { unit: String, intent_id: String },
    RotateKeyset { unit: String, intent_id: String },
}

impl MintControl {
    pub fn intent_id(&self) -> &str {
        match self {
            MintControl::Halt { intent_id, .. }
            | MintControl::Resume { intent_id, .. }
            | MintControl::RotateKeyset { intent_id, .. } => intent_id,
        }
    }
}

/// Approved halts, resumes, and keyset rotations, oldest first.
pub fn pending_mint_controls(ledger: &Ledger) -> Vec<MintControl> {
    ledger
        .approvals()
        .into_iter()
        .filter_map(|intent| {
            let unit = intent.unit.clone()?;
            let intent_id = intent.id.clone();
            match intent.kind {
                ActionKind::IssuanceHalt => Some(MintControl::Halt { unit, intent_id }),
                ActionKind::IssuanceResume => Some(MintControl::Resume { unit, intent_id }),
                ActionKind::KeysetRotation => Some(MintControl::RotateKeyset { unit, intent_id }),
                _ => None,
            }
        })
        .collect()
}

/// An approved, not-yet-executed vault rebalance or till sweep.
pub fn approved_movement<'a>(
    ledger: &'a Ledger,
    intent_id: &str,
    kind: ActionKind,
) -> Option<&'a Intent> {
    ledger
        .approvals()
        .into_iter()
        .find(|intent| intent.id == intent_id && intent.kind == kind)
}

#[cfg(test)]
mod tests {
    use super::*;
    use quay::{Decision, GovernedRequest, Profile, Role, actor};

    fn ledger() -> Ledger {
        Ledger::from_profile(
            Profile::from_toml_str(
                r#"
name = "controls"
mask_member_data = true
require_vendor_decision_id = true
allowed_kinds = ["threshold_release", "issuance_halt", "keyset_rotation", "till_sweep"]
connectors = ["cdk-mint", "bdk-onchain"]
destinations = ["vault-reserve"]
units = ["sat"]
[[thresholds]]
unit = "sat"
amount_minor = 1000
"#,
            )
            .expect("profile"),
        )
    }

    fn approve(ledger: &mut Ledger, request: GovernedRequest, decider: Role) -> String {
        let id = ledger
            .create_governed_intent(&actor("maker", Role::Maker), request, "t0")
            .expect("create");
        ledger
            .decide(&actor("decider", decider), &id, Decision::Approve, "t1")
            .expect("decide");
        id
    }

    #[test]
    fn threshold_holds_until_a_matching_release() {
        let mut ledger = ledger();
        assert_eq!(admit(&ledger, "sat", 1000, "op-1"), Admission::Allowed);
        assert_eq!(
            admit(&ledger, "sat", 1001, "op-1"),
            Admission::Held { threshold: 1000 }
        );
        approve(
            &mut ledger,
            GovernedRequest::threshold_release("cdk-mint", "sat", 1500, "op-1", "case"),
            Role::Compliance,
        );
        assert!(matches!(
            admit(&ledger, "sat", 1400, "op-1"),
            Admission::Released { .. }
        ));
        assert_eq!(
            admit(&ledger, "sat", 1600, "op-1"),
            Admission::Held { threshold: 1000 }
        );
        assert_eq!(
            admit(&ledger, "sat", 1400, "op-2"),
            Admission::Held { threshold: 1000 }
        );
    }

    #[test]
    fn controls_and_movements_come_from_approvals() {
        let mut ledger = ledger();
        let halt = approve(
            &mut ledger,
            GovernedRequest::unit_control(ActionKind::IssuanceHalt, "cdk-mint", "sat", "t"),
            Role::Checker,
        );
        let rotate = approve(
            &mut ledger,
            GovernedRequest::unit_control(ActionKind::KeysetRotation, "cdk-mint", "sat", "t"),
            Role::Checker,
        );
        let sweep = approve(
            &mut ledger,
            GovernedRequest::movement(
                ActionKind::TillSweep,
                "bdk-onchain",
                "vault-reserve",
                "sat",
                50_000,
                "t",
            ),
            Role::Checker,
        );
        let controls = pending_mint_controls(&ledger);
        assert_eq!(
            controls,
            vec![
                MintControl::Halt {
                    unit: "sat".into(),
                    intent_id: halt
                },
                MintControl::RotateKeyset {
                    unit: "sat".into(),
                    intent_id: rotate
                },
            ]
        );
        assert!(approved_movement(&ledger, &sweep, ActionKind::TillSweep).is_some());
        assert!(approved_movement(&ledger, &sweep, ActionKind::VaultRebalance).is_none());
    }
}
