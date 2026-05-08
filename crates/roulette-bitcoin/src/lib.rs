use roulette_core::{hex, ChannelBalances, CoreError, Outcome, PayoutClass, RoundAccounting, Sats};
use std::fmt;

pub const DEFAULT_TO_SELF_DELAY_BLOCKS: u16 = 144;
pub const DEFAULT_REVEAL_TIMEOUT_BLOCKS: u16 = 24;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BitcoinPlanError {
    Core(CoreError),
    MissingPayoutClassForOutcome(u8),
    EmptyFundingTxid,
}

impl From<CoreError> for BitcoinPlanError {
    fn from(value: CoreError) -> Self {
        Self::Core(value)
    }
}

impl fmt::Display for BitcoinPlanError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            BitcoinPlanError::Core(err) => write!(f, "{err}"),
            BitcoinPlanError::MissingPayoutClassForOutcome(outcome) => {
                write!(f, "no payout class covers outcome {outcome}")
            }
            BitcoinPlanError::EmptyFundingTxid => write!(f, "funding txid must not be empty"),
        }
    }
}

impl std::error::Error for BitcoinPlanError {}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Broadcaster {
    Player,
    Casino,
}

impl Broadcaster {
    pub fn label(self) -> &'static str {
        match self {
            Broadcaster::Player => "player",
            Broadcaster::Casino => "casino",
        }
    }

    pub fn counterparty(self) -> Broadcaster {
        match self {
            Broadcaster::Player => Broadcaster::Casino,
            Broadcaster::Casino => Broadcaster::Player,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EnforcementParams {
    pub funding_txid: String,
    pub funding_vout: u32,
    pub round_id: String,
    pub base_preimage_len: usize,
    pub to_self_delay_blocks: u16,
    pub first_reveal_timeout_blocks: u16,
    pub second_reveal_timeout_blocks: u16,
    pub anchor_value: Sats,
}

impl EnforcementParams {
    pub fn demo(round_id: impl Into<String>, funding_txid: impl Into<String>) -> Self {
        Self {
            funding_txid: funding_txid.into(),
            funding_vout: 0,
            round_id: round_id.into(),
            base_preimage_len: roulette_core::DEFAULT_BASE_PREIMAGE_LEN,
            to_self_delay_blocks: DEFAULT_TO_SELF_DELAY_BLOCKS,
            first_reveal_timeout_blocks: DEFAULT_REVEAL_TIMEOUT_BLOCKS,
            second_reveal_timeout_blocks: DEFAULT_REVEAL_TIMEOUT_BLOCKS,
            anchor_value: 330,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EnforcementInventory {
    pub funding_output: FundingOutputPlan,
    pub player_commitment: CommitmentPlan,
    pub casino_commitment: CommitmentPlan,
    pub settlement_leaves: Vec<SettlementLeafPlan>,
    pub settlement_transactions: Vec<SettlementTransactionPlan>,
    pub timeout_paths: Vec<TimeoutPathPlan>,
    pub revocation_paths: Vec<RevocationPathPlan>,
    pub invariants: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DisputeInventory {
    pub player_started: DisputeBranchPlan,
    pub casino_started: DisputeBranchPlan,
    pub revoked_state_punishments: Vec<RevocationPathPlan>,
    pub notes: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DisputeBranchPlan {
    pub starter: Broadcaster,
    pub commitment_template: String,
    pub game_stage_zero: String,
    pub reveal_transaction: String,
    pub game_stage_one: String,
    pub first_timeout: TimeoutPathPlan,
    pub second_timeout: TimeoutPathPlan,
    pub settlement_transaction_count: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FundingOutputPlan {
    pub outpoint: String,
    pub script_plan: ScriptPlan,
    pub value: Sats,
    pub player_contribution_balance: Sats,
    pub casino_contribution_balance: Sats,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CommitmentPlan {
    pub broadcaster: Broadcaster,
    pub template_id: String,
    pub input: String,
    pub outputs: Vec<OutputPlan>,
    pub game_stage_zero: GameOutputPlan,
    pub anchor_output: OutputPlan,
    pub required_signatures: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GameOutputPlan {
    pub label: String,
    pub value: Sats,
    pub script_paths: Vec<ScriptPlan>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SettlementLeafPlan {
    pub class_index: usize,
    pub gross_payout: Sats,
    pub outcomes: Vec<u8>,
    pub expected_probability_weight: u32,
    pub script_plan: ScriptPlan,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SettlementTransactionPlan {
    pub template_id: String,
    pub broadcaster_branch: Broadcaster,
    pub class_index: usize,
    pub input: String,
    pub outputs: Vec<OutputPlan>,
    pub required_signatures: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TimeoutPathPlan {
    pub label: String,
    pub from_output: String,
    pub csv_delay_blocks: u16,
    pub winner: Broadcaster,
    pub sweeps_value: Sats,
    pub script_plan: ScriptPlan,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RevocationPathPlan {
    pub label: String,
    pub stale_broadcaster: Broadcaster,
    pub sweep_party: Broadcaster,
    pub protected_outputs: Vec<String>,
    pub script_plan: ScriptPlan,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OutputPlan {
    pub label: String,
    pub value: Sats,
    pub spend_policy: SpendPolicy,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SpendPolicy {
    DirectToPlayer,
    DirectToCasino,
    DelayedRevocableToPlayer { delay_blocks: u16 },
    DelayedRevocableToCasino { delay_blocks: u16 },
    TaprootGameOutput,
    Anchor,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ScriptPlan {
    pub name: String,
    pub witness_order: Vec<String>,
    pub opcodes: Vec<String>,
    pub notes: Vec<String>,
}

pub fn build_enforcement_inventory(
    balances: &ChannelBalances,
    accounting: &RoundAccounting,
    params: &EnforcementParams,
) -> Result<EnforcementInventory, BitcoinPlanError> {
    if params.funding_txid.is_empty() {
        return Err(BitcoinPlanError::EmptyFundingTxid);
    }

    let settlement_leaves = accounting
        .payout_classes
        .iter()
        .enumerate()
        .map(|(index, class)| settlement_leaf(index, class, params.base_preimage_len))
        .collect::<Vec<_>>();

    let funding_output = FundingOutputPlan {
        outpoint: format!("{}:{}", params.funding_txid, params.funding_vout),
        script_plan: two_of_two_script("player_funding_key", "casino_funding_key"),
        value: balances.total()?,
        player_contribution_balance: balances.player,
        casino_contribution_balance: balances.casino,
    };

    let player_commitment = commitment_plan(Broadcaster::Player, accounting, params);
    let casino_commitment = commitment_plan(Broadcaster::Casino, accounting, params);
    let settlement_transactions = settlement_transactions(
        accounting,
        params,
        &[Broadcaster::Player, Broadcaster::Casino],
    );
    let timeout_paths = timeout_paths(accounting, params);
    let revocation_paths = revocation_paths(params);
    let invariants = invariants(accounting, &settlement_leaves);

    Ok(EnforcementInventory {
        funding_output,
        player_commitment,
        casino_commitment,
        settlement_leaves,
        settlement_transactions,
        timeout_paths,
        revocation_paths,
        invariants,
    })
}

pub fn build_dispute_inventory(inventory: &EnforcementInventory) -> DisputeInventory {
    let player_first_timeout = timeout_by_label(inventory, "A-no-reveal from game_A0");
    let player_second_timeout = timeout_by_label(inventory, "B-no-reveal from game_A1");
    let casino_first_timeout = timeout_by_label(inventory, "B-no-reveal from game_B0");
    let casino_second_timeout = timeout_by_label(inventory, "A-no-reveal from game_B1");

    DisputeInventory {
        player_started: DisputeBranchPlan {
            starter: Broadcaster::Player,
            commitment_template: inventory.player_commitment.template_id.clone(),
            game_stage_zero: inventory.player_commitment.game_stage_zero.label.clone(),
            reveal_transaction: "A_reveal_tx".to_string(),
            game_stage_one: "game_A1".to_string(),
            first_timeout: player_first_timeout,
            second_timeout: player_second_timeout,
            settlement_transaction_count: inventory
                .settlement_transactions
                .iter()
                .filter(|tx| tx.broadcaster_branch == Broadcaster::Player)
                .count(),
        },
        casino_started: DisputeBranchPlan {
            starter: Broadcaster::Casino,
            commitment_template: inventory.casino_commitment.template_id.clone(),
            game_stage_zero: inventory.casino_commitment.game_stage_zero.label.clone(),
            reveal_transaction: "B_reveal_tx".to_string(),
            game_stage_one: "game_B1".to_string(),
            first_timeout: casino_first_timeout,
            second_timeout: casino_second_timeout,
            settlement_transaction_count: inventory
                .settlement_transactions
                .iter()
                .filter(|tx| tx.broadcaster_branch == Broadcaster::Casino)
                .count(),
        },
        revoked_state_punishments: inventory.revocation_paths.clone(),
        notes: vec![
            "Dispute inventory is a deterministic template plan, not a signed Bitcoin transaction set yet."
                .to_string(),
            "The party that starts a dispute must reveal first or lose the game pot after the first CSV timeout."
                .to_string(),
            "After the starter reveals, the responder must reveal and settle or lose the game pot after the second CSV timeout."
                .to_string(),
        ],
    }
}

pub fn len_commitment_script(commitment_name: &str, base_len: usize) -> ScriptPlan {
    ScriptPlan {
        name: format!("LENCOM({commitment_name})"),
        witness_order: vec!["R".to_string()],
        opcodes: vec![
            "OP_DUP".to_string(),
            format!("OP_SHA256 <{commitment_name}> OP_EQUALVERIFY"),
            "OP_SIZE".to_string(),
            format!(
                "OP_DUP <{base_len}> <{}> OP_WITHIN OP_VERIFY",
                base_len + 37
            ),
            format!("<{base_len}> OP_SUB"),
            "OP_SWAP OP_DROP".to_string(),
        ],
        notes: vec![format!(
            "Leaves encoded share len(R) - {base_len} on the stack."
        )],
    }
}

pub fn roll_script(base_len: usize) -> ScriptPlan {
    let mut opcodes = len_commitment_script("C_A", base_len).opcodes;
    opcodes.push("OP_TOALTSTACK".to_string());
    opcodes.extend(len_commitment_script("C_B", base_len).opcodes);
    opcodes.extend([
        "OP_FROMALTSTACK".to_string(),
        "OP_ADD".to_string(),
        "OP_DUP <36> OP_GREATERTHAN".to_string(),
        "OP_IF <37> OP_SUB OP_ENDIF".to_string(),
    ]);
    ScriptPlan {
        name: "roll_from_length_commitments".to_string(),
        witness_order: vec!["R_B".to_string(), "R_A".to_string()],
        opcodes,
        notes: vec![
            "Computes (a_share + b_share) mod 37 with one conditional subtraction.".to_string(),
        ],
    }
}

pub fn membership_script(outcomes: &[u8]) -> ScriptPlan {
    let mut opcodes = Vec::new();
    match outcomes {
        [] => opcodes.push("OP_FALSE".to_string()),
        [single] => {
            opcodes.push(format!("OP_DUP <{single}> OP_NUMEQUAL"));
            opcodes.push("OP_NIP".to_string());
        }
        [first, rest @ ..] => {
            opcodes.push(format!("OP_DUP <{first}> OP_NUMEQUAL"));
            for outcome in rest {
                opcodes.push(format!("OP_OVER <{outcome}> OP_NUMEQUAL OP_BOOLOR"));
            }
            opcodes.push("OP_NIP".to_string());
        }
    }

    ScriptPlan {
        name: format!("is_in_set({})", compact_outcomes(outcomes)),
        witness_order: vec!["roll".to_string()],
        opcodes,
        notes: vec![
            "Uses OP_OVER so the original roll remains below the boolean accumulator.".to_string(),
        ],
    }
}

fn settlement_leaf(class_index: usize, class: &PayoutClass, base_len: usize) -> SettlementLeafPlan {
    let outcomes = class
        .outcomes
        .iter()
        .map(|outcome| outcome.get())
        .collect::<Vec<_>>();
    let mut opcodes = roll_script(base_len).opcodes;
    opcodes.extend(membership_script(&outcomes).opcodes);
    opcodes.extend([
        "OP_VERIFY".to_string(),
        "<B_settlement_key_j> OP_CHECKSIGVERIFY".to_string(),
        "<A_settlement_key_j> OP_CHECKSIG".to_string(),
    ]);

    SettlementLeafPlan {
        class_index,
        gross_payout: class.gross_payout,
        expected_probability_weight: outcomes.len() as u32,
        outcomes,
        script_plan: ScriptPlan {
            name: format!("settle_class_{class_index}"),
            witness_order: vec![
                "sig_A_for_settle_j".to_string(),
                "sig_B_for_settle_j".to_string(),
                "R_B".to_string(),
                "R_A".to_string(),
            ],
            opcodes,
            notes: vec![
                "Script proves the payout class; pre-signed settlement tx fixes output amounts."
                    .to_string(),
            ],
        },
    }
}

fn commitment_plan(
    broadcaster: Broadcaster,
    accounting: &RoundAccounting,
    params: &EnforcementParams,
) -> CommitmentPlan {
    let counterparty = broadcaster.counterparty();
    let local_policy = match broadcaster {
        Broadcaster::Player => SpendPolicy::DelayedRevocableToPlayer {
            delay_blocks: params.to_self_delay_blocks,
        },
        Broadcaster::Casino => SpendPolicy::DelayedRevocableToCasino {
            delay_blocks: params.to_self_delay_blocks,
        },
    };
    let remote_policy = match counterparty {
        Broadcaster::Player => SpendPolicy::DirectToPlayer,
        Broadcaster::Casino => SpendPolicy::DirectToCasino,
    };

    let (local_base, remote_base) = match broadcaster {
        Broadcaster::Player => (accounting.player_base, accounting.casino_base),
        Broadcaster::Casino => (accounting.casino_base, accounting.player_base),
    };

    CommitmentPlan {
        broadcaster,
        template_id: format!("tx{}_N", broadcaster_prefix(broadcaster)),
        input: format!(
            "funding_output({}:{})",
            params.funding_txid, params.funding_vout
        ),
        outputs: vec![
            OutputPlan {
                label: format!("base_{}", broadcaster.label()),
                value: local_base,
                spend_policy: local_policy,
            },
            OutputPlan {
                label: format!("base_{}", counterparty.label()),
                value: remote_base,
                spend_policy: remote_policy,
            },
        ],
        game_stage_zero: GameOutputPlan {
            label: format!("game_{}0", broadcaster_prefix(broadcaster)),
            value: accounting.game_pot,
            script_paths: vec![
                revocation_script(counterparty, "stage_0"),
                reveal_script(broadcaster, params.base_preimage_len),
                first_timeout_script(counterparty, params.first_reveal_timeout_blocks),
            ],
        },
        anchor_output: OutputPlan {
            label: format!("anchor_{}", broadcaster.label()),
            value: params.anchor_value,
            spend_policy: SpendPolicy::Anchor,
        },
        required_signatures: vec![
            "player_funding_signature".to_string(),
            "casino_funding_signature".to_string(),
        ],
    }
}

fn settlement_transactions(
    accounting: &RoundAccounting,
    params: &EnforcementParams,
    branches: &[Broadcaster],
) -> Vec<SettlementTransactionPlan> {
    let mut txs = Vec::new();
    for branch in branches {
        for (class_index, class) in accounting.payout_classes.iter().enumerate() {
            let player_value = class.gross_payout + accounting.player_bond;
            let casino_value = accounting.risk_pot - class.gross_payout + accounting.casino_bond;
            let outputs = match branch {
                Broadcaster::Player => vec![
                    OutputPlan {
                        label: "player_settlement_delayed".to_string(),
                        value: player_value,
                        spend_policy: SpendPolicy::DelayedRevocableToPlayer {
                            delay_blocks: params.to_self_delay_blocks,
                        },
                    },
                    OutputPlan {
                        label: "casino_settlement_direct".to_string(),
                        value: casino_value,
                        spend_policy: SpendPolicy::DirectToCasino,
                    },
                ],
                Broadcaster::Casino => vec![
                    OutputPlan {
                        label: "player_settlement_direct".to_string(),
                        value: player_value,
                        spend_policy: SpendPolicy::DirectToPlayer,
                    },
                    OutputPlan {
                        label: "casino_settlement_delayed".to_string(),
                        value: casino_value,
                        spend_policy: SpendPolicy::DelayedRevocableToCasino {
                            delay_blocks: params.to_self_delay_blocks,
                        },
                    },
                ],
            };

            txs.push(SettlementTransactionPlan {
                template_id: format!("settle_{}_class_{class_index}", broadcaster_prefix(*branch)),
                broadcaster_branch: *branch,
                class_index,
                input: format!("game_{}1", broadcaster_prefix(*branch)),
                outputs,
                required_signatures: vec![
                    format!("player_settlement_signature_class_{class_index}"),
                    format!("casino_settlement_signature_class_{class_index}"),
                ],
            });
        }
    }
    txs
}

fn timeout_paths(accounting: &RoundAccounting, params: &EnforcementParams) -> Vec<TimeoutPathPlan> {
    vec![
        TimeoutPathPlan {
            label: "A-no-reveal from game_A0".to_string(),
            from_output: "game_A0".to_string(),
            csv_delay_blocks: params.first_reveal_timeout_blocks,
            winner: Broadcaster::Casino,
            sweeps_value: accounting.game_pot,
            script_plan: first_timeout_script(
                Broadcaster::Casino,
                params.first_reveal_timeout_blocks,
            ),
        },
        TimeoutPathPlan {
            label: "B-no-reveal from game_A1".to_string(),
            from_output: "game_A1".to_string(),
            csv_delay_blocks: params.second_reveal_timeout_blocks,
            winner: Broadcaster::Player,
            sweeps_value: accounting.game_pot,
            script_plan: second_timeout_script(
                Broadcaster::Player,
                params.second_reveal_timeout_blocks,
            ),
        },
        TimeoutPathPlan {
            label: "B-no-reveal from game_B0".to_string(),
            from_output: "game_B0".to_string(),
            csv_delay_blocks: params.first_reveal_timeout_blocks,
            winner: Broadcaster::Player,
            sweeps_value: accounting.game_pot,
            script_plan: first_timeout_script(
                Broadcaster::Player,
                params.first_reveal_timeout_blocks,
            ),
        },
        TimeoutPathPlan {
            label: "A-no-reveal from game_B1".to_string(),
            from_output: "game_B1".to_string(),
            csv_delay_blocks: params.second_reveal_timeout_blocks,
            winner: Broadcaster::Casino,
            sweeps_value: accounting.game_pot,
            script_plan: second_timeout_script(
                Broadcaster::Casino,
                params.second_reveal_timeout_blocks,
            ),
        },
    ]
}

fn timeout_by_label(inventory: &EnforcementInventory, label: &str) -> TimeoutPathPlan {
    inventory
        .timeout_paths
        .iter()
        .find(|path| path.label == label)
        .cloned()
        .unwrap_or_else(|| TimeoutPathPlan {
            label: format!("missing timeout path: {label}"),
            from_output: "missing".to_string(),
            csv_delay_blocks: 0,
            winner: Broadcaster::Player,
            sweeps_value: 0,
            script_plan: ScriptPlan {
                name: "missing_timeout".to_string(),
                witness_order: Vec::new(),
                opcodes: Vec::new(),
                notes: vec!["Internal template error: timeout path was not found.".to_string()],
            },
        })
}

fn revocation_paths(params: &EnforcementParams) -> Vec<RevocationPathPlan> {
    vec![
        RevocationPathPlan {
            label: "revoked txA_N branch".to_string(),
            stale_broadcaster: Broadcaster::Player,
            sweep_party: Broadcaster::Casino,
            protected_outputs: vec![
                "base_player".to_string(),
                "game_A0".to_string(),
                "game_A1".to_string(),
                "player settlement descendants".to_string(),
                "player timeout descendants".to_string(),
            ],
            script_plan: revocation_script(Broadcaster::Casino, "txA_descendants"),
        },
        RevocationPathPlan {
            label: "revoked txB_N branch".to_string(),
            stale_broadcaster: Broadcaster::Casino,
            sweep_party: Broadcaster::Player,
            protected_outputs: vec![
                "base_casino".to_string(),
                "game_B0".to_string(),
                "game_B1".to_string(),
                "casino settlement descendants".to_string(),
                "casino timeout descendants".to_string(),
            ],
            script_plan: revocation_script(Broadcaster::Player, "txB_descendants"),
        },
        RevocationPathPlan {
            label: "delayed local output fallback".to_string(),
            stale_broadcaster: Broadcaster::Player,
            sweep_party: Broadcaster::Casino,
            protected_outputs: vec![format!(
                "all local outputs delayed by {} blocks",
                params.to_self_delay_blocks
            )],
            script_plan: ScriptPlan {
                name: "to_self_delay_revocation_window".to_string(),
                witness_order: vec!["revocation_secret OR delayed_local_signature".to_string()],
                opcodes: vec![
                    "OP_IF <revocation_key> OP_CHECKSIG".to_string(),
                    format!(
                        "OP_ELSE <{}> OP_CHECKSEQUENCEVERIFY OP_DROP <local_delayed_key> OP_CHECKSIG OP_ENDIF",
                        params.to_self_delay_blocks
                    ),
                ],
                notes: vec![
                    "Concrete keys are per-state in the real compiler; this records the policy."
                        .to_string(),
                ],
            },
        },
    ]
}

fn invariants(accounting: &RoundAccounting, leaves: &[SettlementLeafPlan]) -> Vec<String> {
    let mut covered = [false; 37];
    for leaf in leaves {
        for outcome in &leaf.outcomes {
            covered[usize::from(*outcome)] = true;
        }
    }
    let partition = covered.into_iter().all(|seen| seen);
    vec![
        format!(
            "base_A + base_B + game_pot is conserved: {} + {} + {}",
            accounting.player_base, accounting.casino_base, accounting.game_pot
        ),
        format!("payout classes partition 0..36: {partition}"),
        format!(
            "settlement tx count is 2 branches * {} classes = {}",
            leaves.len(),
            leaves.len() * 2
        ),
        "script leaves prove payout class; settlement signatures fix output amounts".to_string(),
        "broadcaster payouts are delayed/revocable on their own commitment branch".to_string(),
        "no-reveal timeouts sweep the entire game pot, including both bonds".to_string(),
    ]
}

fn two_of_two_script(player_key: &str, casino_key: &str) -> ScriptPlan {
    ScriptPlan {
        name: "funding_2_of_2".to_string(),
        witness_order: vec![
            "player_funding_sig".to_string(),
            "casino_funding_sig".to_string(),
        ],
        opcodes: vec![format!(
            "<{player_key}> OP_CHECKSIGVERIFY <{casino_key}> OP_CHECKSIG"
        )],
        notes: vec!["Jointly funded Taproot output controlled by player and casino.".to_string()],
    }
}

fn reveal_script(broadcaster: Broadcaster, base_len: usize) -> ScriptPlan {
    let commitment = match broadcaster {
        Broadcaster::Player => "C_A",
        Broadcaster::Casino => "C_B",
    };
    let mut script = len_commitment_script(commitment, base_len);
    script.name = format!(
        "{}_reveal_to_game_{}1",
        broadcaster.label(),
        broadcaster_prefix(broadcaster)
    );
    script
        .notes
        .push("Spend must be constrained to the exact pre-signed reveal transaction.".to_string());
    script
}

fn first_timeout_script(winner: Broadcaster, csv_delay_blocks: u16) -> ScriptPlan {
    ScriptPlan {
        name: format!("first_reveal_timeout_to_{}", winner.label()),
        witness_order: vec![format!("{}_timeout_signature", winner.label())],
        opcodes: vec![
            format!("<{csv_delay_blocks}> OP_CHECKSEQUENCEVERIFY OP_DROP"),
            format!("<{}_timeout_key> OP_CHECKSIG", winner.label()),
        ],
        notes: vec![
            "First broadcaster failed to reveal; counterparty sweeps game pot.".to_string(),
        ],
    }
}

fn second_timeout_script(winner: Broadcaster, csv_delay_blocks: u16) -> ScriptPlan {
    ScriptPlan {
        name: format!("second_reveal_timeout_to_{}", winner.label()),
        witness_order: vec![format!("{}_timeout_signature", winner.label())],
        opcodes: vec![
            format!("<{csv_delay_blocks}> OP_CHECKSEQUENCEVERIFY OP_DROP"),
            format!("<{}_timeout_key> OP_CHECKSIG", winner.label()),
        ],
        notes: vec![
            "Responder failed to reveal after seeing the first preimage; revealer sweeps game pot."
                .to_string(),
        ],
    }
}

fn revocation_script(sweep_party: Broadcaster, scope: &str) -> ScriptPlan {
    ScriptPlan {
        name: format!("revocation_sweep_{scope}_to_{}", sweep_party.label()),
        witness_order: vec![
            "revocation_secret".to_string(),
            format!("{}_revocation_signature", sweep_party.label()),
        ],
        opcodes: vec![
            "<revocation_secret> OP_SHA256 <revocation_hash> OP_EQUALVERIFY".to_string(),
            format!("<{}_revocation_key> OP_CHECKSIG", sweep_party.label()),
        ],
        notes: vec!["Punishes stale-state broadcast and protected descendants.".to_string()],
    }
}

fn broadcaster_prefix(broadcaster: Broadcaster) -> &'static str {
    match broadcaster {
        Broadcaster::Player => "A",
        Broadcaster::Casino => "B",
    }
}

fn compact_outcomes(outcomes: &[u8]) -> String {
    let bytes = outcomes
        .iter()
        .flat_map(|outcome| [*outcome])
        .collect::<Vec<_>>();
    if outcomes.len() <= 8 {
        outcomes
            .iter()
            .map(u8::to_string)
            .collect::<Vec<_>>()
            .join(",")
    } else {
        format!("{} outcomes:{}", outcomes.len(), hex(&bytes))
    }
}

pub fn find_settlement_class_for_outcome(
    leaves: &[SettlementLeafPlan],
    outcome: Outcome,
) -> Result<&SettlementLeafPlan, BitcoinPlanError> {
    leaves
        .iter()
        .find(|leaf| leaf.outcomes.contains(&outcome.get()))
        .ok_or(BitcoinPlanError::MissingPayoutClassForOutcome(
            outcome.get(),
        ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use roulette_core::{Bet, BettingPattern, ChannelBalances, RoundAccounting};

    fn accounting() -> (ChannelBalances, RoundAccounting) {
        let balances = ChannelBalances {
            player: 99_000,
            casino: 149_000,
        };
        let pattern = BettingPattern::new(vec![
            Bet::red(1_000).unwrap(),
            Bet::straight_up(17, 500).unwrap(),
        ]);
        let accounting = RoundAccounting::new(balances.clone(), &pattern, 2_000, 2_000).unwrap();
        (balances, accounting)
    }

    #[test]
    fn inventory_has_two_commitments_and_settlements_per_class() {
        let (balances, accounting) = accounting();
        let inventory = build_enforcement_inventory(
            &balances,
            &accounting,
            &EnforcementParams::demo("round-1", "funding"),
        )
        .unwrap();

        assert_eq!(inventory.funding_output.value, 248_000);
        assert_eq!(inventory.settlement_leaves.len(), 3);
        assert_eq!(inventory.settlement_transactions.len(), 6);
        assert_eq!(inventory.timeout_paths.len(), 4);
        assert_eq!(inventory.player_commitment.game_stage_zero.value, 22_000);
        assert_eq!(inventory.casino_commitment.game_stage_zero.value, 22_000);
    }

    #[test]
    fn membership_script_uses_op_over_for_multi_value_sets() {
        let script = membership_script(&[1, 3, 5]);
        assert!(script
            .opcodes
            .iter()
            .any(|opcode| opcode.contains("OP_OVER <3> OP_NUMEQUAL OP_BOOLOR")));
        assert_eq!(script.opcodes.last().unwrap(), "OP_NIP");
    }

    #[test]
    fn broadcaster_outputs_are_delayed_on_own_branch() {
        let (balances, accounting) = accounting();
        let inventory = build_enforcement_inventory(
            &balances,
            &accounting,
            &EnforcementParams::demo("round-1", "funding"),
        )
        .unwrap();

        assert!(matches!(
            inventory.player_commitment.outputs[0].spend_policy,
            SpendPolicy::DelayedRevocableToPlayer { .. }
        ));
        assert!(matches!(
            inventory.casino_commitment.outputs[0].spend_policy,
            SpendPolicy::DelayedRevocableToCasino { .. }
        ));
    }

    #[test]
    fn outcome_maps_to_expected_settlement_class() {
        let (balances, accounting) = accounting();
        let inventory = build_enforcement_inventory(
            &balances,
            &accounting,
            &EnforcementParams::demo("round-1", "funding"),
        )
        .unwrap();
        let leaf = find_settlement_class_for_outcome(
            &inventory.settlement_leaves,
            Outcome::new(17).unwrap(),
        )
        .unwrap();

        assert_eq!(leaf.gross_payout, 18_000);
        assert_eq!(leaf.outcomes, vec![17]);
    }

    #[test]
    fn dispute_inventory_describes_both_unilateral_branches() {
        let (balances, accounting) = accounting();
        let inventory = build_enforcement_inventory(
            &balances,
            &accounting,
            &EnforcementParams::demo("round-1", "funding"),
        )
        .unwrap();
        let dispute = build_dispute_inventory(&inventory);

        assert_eq!(dispute.player_started.commitment_template, "txA_N");
        assert_eq!(dispute.player_started.reveal_transaction, "A_reveal_tx");
        assert_eq!(
            dispute.player_started.first_timeout.winner,
            Broadcaster::Casino
        );
        assert_eq!(
            dispute.player_started.second_timeout.winner,
            Broadcaster::Player
        );
        assert_eq!(dispute.player_started.settlement_transaction_count, 3);

        assert_eq!(dispute.casino_started.commitment_template, "txB_N");
        assert_eq!(dispute.casino_started.reveal_transaction, "B_reveal_tx");
        assert_eq!(
            dispute.casino_started.first_timeout.winner,
            Broadcaster::Player
        );
        assert_eq!(
            dispute.casino_started.second_timeout.winner,
            Broadcaster::Casino
        );
        assert_eq!(dispute.casino_started.settlement_transaction_count, 3);
        assert_eq!(dispute.revoked_state_punishments.len(), 3);
    }
}
