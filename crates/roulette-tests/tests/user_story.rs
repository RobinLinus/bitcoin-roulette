use roulette_bitcoin::{
    build_enforcement_inventory, find_settlement_class_for_outcome, EnforcementParams,
};
use roulette_core::{FundingTerms, Preimage, DEFAULT_BASE_PREIMAGE_LEN};
use roulette_protocol::{
    demo_betting_pattern, ChannelPhase, ChannelSession, FundingInput, FundingInputOwner,
    JointFundingProposal,
};

#[test]
fn casino_server_browser_player_user_story() {
    let mut session = ChannelSession::new("user-story");
    let balances = session.propose_funding(joint_funding()).unwrap();
    assert_eq!(balances.player, 99_000);
    assert_eq!(balances.casino, 149_000);

    session
        .mark_jointly_funded("joint-regtest-funding-txid")
        .unwrap();
    session.mark_confirmed().unwrap();
    session.open().unwrap();
    assert_eq!(session.phase, ChannelPhase::Open);

    let casino_preimage =
        Preimage::from_share(DEFAULT_BASE_PREIMAGE_LEN, 7, b"casino-story").unwrap();
    let player_preimage =
        Preimage::from_share(DEFAULT_BASE_PREIMAGE_LEN, 10, b"player-story").unwrap();
    let round_preview = session
        .propose_round(
            demo_betting_pattern(1_000, 500).unwrap(),
            2_000,
            2_000,
            casino_preimage.commitment(),
        )
        .unwrap();
    assert_eq!(round_preview.stake, 1_500);
    assert_eq!(round_preview.casino_liability, 16_500);
    assert_eq!(round_preview.game_pot, 22_000);
    assert_eq!(round_preview.payout_class_count, 3);

    let inventory = session.current_enforcement_inventory().unwrap().unwrap();
    assert_eq!(
        inventory.funding_output.outpoint,
        "joint-regtest-funding-txid:0"
    );
    assert_eq!(inventory.settlement_transactions.len(), 6);
    assert_eq!(inventory.timeout_paths.len(), 4);
    assert!(inventory
        .invariants
        .iter()
        .any(|invariant| invariant.contains("payout classes partition 0..36: true")));

    session.player_commit(player_preimage.commitment()).unwrap();
    session.reveal_player(player_preimage).unwrap();
    let settlement = session.reveal_casino_and_settle(casino_preimage).unwrap();
    assert_eq!(settlement.outcome.get(), 17);
    assert_eq!(settlement.gross_payout, 18_000);
    assert_eq!(settlement.new_balances.player, 115_500);
    assert_eq!(settlement.new_balances.casino, 132_500);

    let selected_leaf =
        find_settlement_class_for_outcome(&inventory.settlement_leaves, settlement.outcome)
            .unwrap();
    assert_eq!(selected_leaf.gross_payout, settlement.gross_payout);
    assert_eq!(session.phase, ChannelPhase::Settled);
}

#[test]
fn enforcement_inventory_matches_direct_bitcoin_planner() {
    let mut session = ChannelSession::new("direct-plan");
    let balances = session.propose_funding(joint_funding()).unwrap();
    session.mark_jointly_funded("funding-txid").unwrap();
    session.mark_confirmed().unwrap();
    session.open().unwrap();

    let casino_preimage =
        Preimage::from_share(DEFAULT_BASE_PREIMAGE_LEN, 3, b"casino-direct").unwrap();
    session
        .propose_round(
            demo_betting_pattern(1_000, 0).unwrap(),
            2_000,
            2_000,
            casino_preimage.commitment(),
        )
        .unwrap();

    let protocol_inventory = session.current_enforcement_inventory().unwrap().unwrap();
    let round = session.active_round.as_ref().unwrap();
    let direct_inventory = build_enforcement_inventory(
        &balances,
        &round.accounting,
        &EnforcementParams::demo(&round.id, "funding-txid"),
    )
    .unwrap();

    assert_eq!(
        protocol_inventory.settlement_leaves,
        direct_inventory.settlement_leaves
    );
    assert_eq!(
        protocol_inventory.timeout_paths,
        direct_inventory.timeout_paths
    );
}

fn joint_funding() -> JointFundingProposal {
    JointFundingProposal {
        terms: FundingTerms {
            player_contribution: 100_000,
            casino_contribution: 150_000,
            player_fee_reserve: 1_000,
            casino_fee_reserve: 1_000,
        },
        player_funding_key: "player-funding-key".to_string(),
        casino_funding_key: "casino-funding-key".to_string(),
        player_inputs: vec![FundingInput {
            txid: "11".repeat(32),
            vout: 0,
            amount: 100_000,
            owner: FundingInputOwner::Player,
        }],
        casino_inputs: vec![FundingInput {
            txid: "22".repeat(32),
            vout: 0,
            amount: 150_000,
            owner: FundingInputOwner::Casino,
        }],
    }
}
