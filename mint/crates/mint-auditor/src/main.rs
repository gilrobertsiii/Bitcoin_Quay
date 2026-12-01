use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use mint_auditor::{Auditor, CoreTotals, MintAdmin, write_export};
use mint_core::{ChainSource, MintdConfig, RpcChain};

struct Args {
    config: PathBuf,
    token_file: PathBuf,
    core_totals: Option<PathBuf>,
    out: PathBuf,
    every_secs: Option<u64>,
}

fn args() -> Result<Args, String> {
    let usage = "usage: mint-auditor --config <mint.toml> --token-file <read-only token> --out <export.json> [--core-totals <totals.json>] [--every <secs>]";
    let mut config = None;
    let mut token_file = None;
    let mut core_totals = None;
    let mut out = None;
    let mut every_secs = None;
    let mut iter = std::env::args().skip(1);
    while let Some(arg) = iter.next() {
        match arg.as_str() {
            "--config" => config = Some(PathBuf::from(iter.next().ok_or(usage)?)),
            "--token-file" => token_file = Some(PathBuf::from(iter.next().ok_or(usage)?)),
            "--core-totals" => core_totals = Some(PathBuf::from(iter.next().ok_or(usage)?)),
            "--out" => out = Some(PathBuf::from(iter.next().ok_or(usage)?)),
            "--every" => {
                every_secs = Some(
                    iter.next()
                        .ok_or(usage)?
                        .parse()
                        .map_err(|_| usage.to_string())?,
                )
            }
            _ => return Err(usage.to_string()),
        }
    }
    Ok(Args {
        config: config.ok_or(usage)?,
        token_file: token_file.ok_or(usage)?,
        core_totals,
        out: out.ok_or(usage)?,
        every_secs,
    })
}

async fn run() -> Result<(), String> {
    let args = args()?;
    let config = MintdConfig::load(&args.config).map_err(|err| err.to_string())?;
    let chain: Arc<dyn ChainSource> = Arc::new(
        RpcChain::new(config.node.rpc_url.clone(), config.node.auth.clone())
            .map_err(|err| err.to_string())?,
    );
    let reported = chain.chain_name().await.map_err(|err| err.to_string())?;
    config
        .network
        .check_node_chain(&reported)
        .map_err(|err| err.to_string())?;
    let token = std::fs::read_to_string(&args.token_file).map_err(|err| err.to_string())?;
    let admin = MintAdmin::new(
        format!("http://{}", config.enclosure.admin_listen),
        token.trim().to_string(),
    );
    let ledger_path = config.quay.ledger.clone();
    let auditor =
        Auditor::new(config, "mint-auditor", admin, chain, 300).map_err(|err| err.to_string())?;
    loop {
        let core = match &args.core_totals {
            Some(path) => Some(
                serde_json::from_str::<CoreTotals>(
                    &std::fs::read_to_string(path).map_err(|err| err.to_string())?,
                )
                .map_err(|err| err.to_string())?,
            ),
            None => None,
        };
        let reports = auditor
            .run(core.as_ref(), &[])
            .await
            .map_err(|err| err.to_string())?;
        let head = quay::Ledger::load(&ledger_path)
            .ok()
            .and_then(|ledger| ledger.verify().ok())
            .map(|report| report.head_hash);
        write_export(&args.out, &reports, head.as_deref()).map_err(|err| err.to_string())?;
        for report in &reports {
            println!(
                "{}: notes {} till {} vault {} findings {}{}",
                report.unit,
                report.notes_outstanding,
                report.till_backing,
                report.vault_backing,
                report.findings.len(),
                if report.halted { " (halted)" } else { "" }
            );
        }
        match args.every_secs {
            Some(secs) => tokio::time::sleep(Duration::from_secs(secs.max(1))).await,
            None => return Ok(()),
        }
    }
}

#[tokio::main]
async fn main() {
    if let Err(err) = run().await {
        eprintln!("mint-auditor: {err}");
        std::process::exit(2);
    }
}
