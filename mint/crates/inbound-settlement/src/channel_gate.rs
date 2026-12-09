use bitcoin::OutPoint;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ChannelFundingDecision {
    Accept,
    Reject {
        reason: String,
    },
    ForceClose {
        vendor_decision_id: String,
        paying_vins: Vec<OutPoint>,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChannelScreenHit {
    pub vendor_decision_id: String,
    pub peer_pubkey: String,
    pub paying_vins: Vec<OutPoint>,
}

#[derive(Debug, Default)]
pub struct ChannelGate;

impl ChannelGate {
    pub fn evaluate_funding(
        &self,
        push_sat: u64,
        paying_vins: &[OutPoint],
        vendor_decision_id: Option<&str>,
        zero_conf: bool,
    ) -> ChannelFundingDecision {
        if zero_conf && vendor_decision_id.is_none() {
            return ChannelFundingDecision::Reject {
                reason: "zero-conf refused when paying vins are unseen".into(),
            };
        }
        if let Some(id) = vendor_decision_id.filter(|id| !id.trim().is_empty()) {
            if paying_vins.is_empty() {
                return ChannelFundingDecision::Reject {
                    reason: "funding tx has no paying vins".into(),
                };
            }
            return ChannelFundingDecision::ForceClose {
                vendor_decision_id: id.to_string(),
                paying_vins: paying_vins.to_vec(),
            };
        }
        if push_sat > 0 {
            return ChannelFundingDecision::Reject {
                reason: "push funding requires a sanctions-vendor decision id".into(),
            };
        }
        ChannelFundingDecision::Reject {
            reason: "channel open missing screening decision".into(),
        }
    }
}
