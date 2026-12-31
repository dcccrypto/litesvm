use {
    agave_feature_set::{disable_sbpf_v0_execution, reenable_sbpf_v0_execution},
    litesvm::LiteSVM,
    solana_address::address,
    solana_keypair::Keypair,
    solana_message::Message,
    solana_signer::Signer,
    solana_system_interface::instruction::transfer,
    solana_transaction::Transaction,
    std::panic::{catch_unwind, AssertUnwindSafe},
};

fn run(label: &str, builtins: bool) {
    let mut fs = LiteSVM::mainnet_feature_set();
    fs.activate(&disable_sbpf_v0_execution::id(), 0);
    fs.deactivate(&reenable_sbpf_v0_execution::id());
    let mut svm = LiteSVM::new().with_feature_set(fs);
    if builtins {
        svm = svm.with_builtins();
    }
    let payer = Keypair::new();
    svm.airdrop(&payer.pubkey(), 1_000_000_000).unwrap();
    let token = address!("TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA");
    let before = svm.get_balance(&token).unwrap();
    let tx = Transaction::new(
        &[&payer],
        Message::new(&[transfer(&payer.pubkey(), &token, 1)], Some(&payer.pubkey())),
        svm.latest_blockhash(),
    );
    let sig = tx.signatures[0];
    let res = catch_unwind(AssertUnwindSafe(|| svm.send_transaction(tx).is_ok()));
    let spent = 1_000_000_000 - svm.get_balance(&payer.pubkey()).unwrap();
    let credited = svm.get_balance(&token).unwrap() - before;
    let history = svm.get_transaction(&sig).map(|r| r.is_ok());
    let outcome = match res {
        Ok(ok) => format!("returned ok={ok}"),
        Err(_) => "PANIC".to_string(),
    };
    println!("PROBE {label}: {outcome}; payer spent {spent}; token credited {credited}; history ok {history:?}");
}

#[test]
fn probe() {
    run("with_feature_set", false);
    run("with_feature_set + with_builtins", true);
}
