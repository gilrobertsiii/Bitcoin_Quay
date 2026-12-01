//! Lab operator tool: create a Quay ledger from a profile, propose intents,
//! and decide them. Stands in for the operator console, which is not part of
//! this repository. Regtest and signet labs only.

use std::collections::HashMap;

use mint_core::LedgerStore;
use quay::{ActionKind, Decision, GovernedRequest, Ledger, Profile, Role, actor};

const USAGE: &str = "usage:
  quay-lab init --profile <profile.toml> --ledger <ledger.json>
  quay-lab propose --ledger <ledger.json> --actor <id> --kind <kind> --connector <name> --ref <ticket>
                   [--destination <name>] [--unit <unit>] [--amount <minor>] [--subject <operation id>]
  quay-lab decide --ledger <ledger.json> --actor <id> --role <checker|compliance> --intent <id> --approve|--reject";

fn flags(args: &[String]) -> Result<HashMap<String, String>, String> {
    let mut out = HashMap::new();
    let mut iter = args.iter();
    while let Some(arg) = iter.next() {
        let key = arg.strip_prefix("--").ok_or(USAGE)?;
        if key == "approve" || key == "reject" {
            out.insert(key.to_string(), String::new());
            continue;
        }
        out.insert(key.to_string(), iter.next().ok_or(USAGE)?.clone());
    }
    Ok(out)
}

fn kind(name: &str) -> Result<ActionKind, String> {
    serde_json::from_value(serde_json::Value::String(name.to_string()))
        .map_err(|_| format!("unknown kind `{name}`"))
}

fn run() -> Result<String, String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (command, rest) = args.split_first().ok_or(USAGE)?;
    let flags = flags(rest)?;
    let get = |key: &str| {
        flags
            .get(key)
            .cloned()
            .ok_or_else(|| format!("--{key} is required\n{USAGE}"))
    };
    let now = mint_core::now_rfc3339();
    match command.as_str() {
        "init" => {
            let profile = Profile::load(get("profile")?).map_err(|err| err.to_string())?;
            let store = LedgerStore::open(get("ledger")?, "quay-lab");
            store
                .create_if_missing(&Ledger::from_profile(profile))
                .map_err(|err| err.to_string())?;
            Ok(format!("ledger ready at {}", store.path().display()))
        }
        "propose" => {
            let mut request =
                GovernedRequest::new(kind(&get("kind")?)?, get("connector")?, get("ref")?);
            request.destination = flags.get("destination").cloned();
            request.unit = flags.get("unit").cloned();
            request.subject = flags.get("subject").cloned();
            request.amount_minor = match flags.get("amount") {
                Some(value) => Some(
                    value
                        .parse()
                        .map_err(|_| "--amount must be a number".to_string())?,
                ),
                None => None,
            };
            let maker = actor(&get("actor")?, Role::Maker);
            let store = LedgerStore::open(get("ledger")?, "quay-lab");
            store
                .update_as(|ledger| ledger.create_governed_intent(&maker, request, &now))
                .map_err(|err| err.to_string())
        }
        "decide" => {
            let role = match get("role")?.as_str() {
                "checker" => Role::Checker,
                "compliance" => Role::Compliance,
                other => return Err(format!("role `{other}` cannot decide")),
            };
            let decision = match (flags.contains_key("approve"), flags.contains_key("reject")) {
                (true, false) => Decision::Approve,
                (false, true) => Decision::Reject,
                _ => return Err(USAGE.to_string()),
            };
            let decider = actor(&get("actor")?, role);
            let intent = get("intent")?;
            let store = LedgerStore::open(get("ledger")?, "quay-lab");
            store
                .update_as(|ledger| ledger.decide(&decider, &intent, decision, &now))
                .map_err(|err| err.to_string())?;
            Ok(format!("{intent}: {decision:?}"))
        }
        _ => Err(USAGE.to_string()),
    }
}

fn main() {
    match run() {
        Ok(message) => println!("{message}"),
        Err(err) => {
            eprintln!("{err}");
            std::process::exit(2);
        }
    }
}
