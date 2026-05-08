use roulette_bitcoin::{
    build_enforcement_inventory, BitcoinPlanError, EnforcementInventory, EnforcementParams,
};
use roulette_core::{
    hex, roll_from_preimages, Bet, BettingPattern, ChannelBalances, Commitment, CoreError,
    FundingTerms, Outcome, Preimage, RoundAccounting, Sats, DEFAULT_BASE_PREIMAGE_LEN,
};
use std::fmt;

pub const PROTOCOL_VERSION: u16 = 1;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ProtocolError {
    Core(CoreError),
    BitcoinPlan(BitcoinPlanError),
    InvalidTransition {
        from: ChannelPhase,
        action: &'static str,
    },
    CasinoMustCommitFirst,
    MissingRound,
}

impl From<CoreError> for ProtocolError {
    fn from(value: CoreError) -> Self {
        Self::Core(value)
    }
}

impl From<BitcoinPlanError> for ProtocolError {
    fn from(value: BitcoinPlanError) -> Self {
        Self::BitcoinPlan(value)
    }
}

impl fmt::Display for ProtocolError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ProtocolError::Core(err) => write!(f, "{err}"),
            ProtocolError::BitcoinPlan(err) => write!(f, "{err}"),
            ProtocolError::InvalidTransition { from, action } => {
                write!(f, "cannot {action} while channel is {from:?}")
            }
            ProtocolError::CasinoMustCommitFirst => write!(f, "casino must commit first"),
            ProtocolError::MissingRound => write!(f, "channel has no active round"),
        }
    }
}

impl std::error::Error for ProtocolError {}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChannelPhase {
    Created,
    FundingProposed,
    JointlyFunded,
    Confirmed,
    Open,
    RoundProposed,
    RoundSigned,
    RoundRevealed,
    Settled,
    Disputed,
    Closed,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RoundPhase {
    Proposed,
    CasinoCommitted,
    PlayerCommitted,
    EnforcementReady,
    PlayerRevealed,
    CasinoRevealed,
    Settled,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FundingInput {
    pub txid: String,
    pub vout: u32,
    pub amount: Sats,
    pub owner: FundingInputOwner,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FundingInputOwner {
    Player,
    Casino,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct JointFundingProposal {
    pub terms: FundingTerms,
    pub player_funding_key: String,
    pub casino_funding_key: String,
    pub player_inputs: Vec<FundingInput>,
    pub casino_inputs: Vec<FundingInput>,
}

impl JointFundingProposal {
    pub fn validate(&self) -> Result<ChannelBalances, ProtocolError> {
        let player_input_total = input_total(&self.player_inputs, FundingInputOwner::Player)?;
        let casino_input_total = input_total(&self.casino_inputs, FundingInputOwner::Casino)?;
        if player_input_total < self.terms.player_contribution {
            return Err(CoreError::InsufficientPlayerBalance {
                required: self.terms.player_contribution,
                available: player_input_total,
            }
            .into());
        }
        if casino_input_total < self.terms.casino_contribution {
            return Err(CoreError::InsufficientCasinoBalance {
                required: self.terms.casino_contribution,
                available: casino_input_total,
            }
            .into());
        }
        Ok(self.terms.validate()?)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChannelSession {
    pub id: String,
    pub phase: ChannelPhase,
    pub balances: Option<ChannelBalances>,
    pub funding: Option<JointFundingProposal>,
    pub funding_txid: Option<String>,
    pub active_round: Option<RoundSession>,
}

impl ChannelSession {
    pub fn new(id: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            phase: ChannelPhase::Created,
            balances: None,
            funding: None,
            funding_txid: None,
            active_round: None,
        }
    }

    pub fn propose_funding(
        &mut self,
        proposal: JointFundingProposal,
    ) -> Result<ChannelBalances, ProtocolError> {
        if self.phase != ChannelPhase::Created {
            return Err(ProtocolError::InvalidTransition {
                from: self.phase,
                action: "propose funding",
            });
        }
        let balances = proposal.validate()?;
        self.funding = Some(proposal);
        self.balances = Some(balances.clone());
        self.phase = ChannelPhase::FundingProposed;
        Ok(balances)
    }

    pub fn mark_jointly_funded(
        &mut self,
        funding_txid: impl Into<String>,
    ) -> Result<(), ProtocolError> {
        if self.phase != ChannelPhase::FundingProposed {
            return Err(ProtocolError::InvalidTransition {
                from: self.phase,
                action: "mark jointly funded",
            });
        }
        self.funding_txid = Some(funding_txid.into());
        self.phase = ChannelPhase::JointlyFunded;
        Ok(())
    }

    pub fn mark_confirmed(&mut self) -> Result<(), ProtocolError> {
        if self.phase != ChannelPhase::JointlyFunded {
            return Err(ProtocolError::InvalidTransition {
                from: self.phase,
                action: "confirm funding",
            });
        }
        self.phase = ChannelPhase::Confirmed;
        Ok(())
    }

    pub fn open(&mut self) -> Result<(), ProtocolError> {
        if self.phase != ChannelPhase::Confirmed {
            return Err(ProtocolError::InvalidTransition {
                from: self.phase,
                action: "open channel",
            });
        }
        self.phase = ChannelPhase::Open;
        Ok(())
    }

    pub fn propose_round(
        &mut self,
        pattern: BettingPattern,
        player_bond: Sats,
        casino_bond: Sats,
        casino_commitment: Commitment,
    ) -> Result<RoundPreview, ProtocolError> {
        if self.phase != ChannelPhase::Open && self.phase != ChannelPhase::Settled {
            return Err(ProtocolError::InvalidTransition {
                from: self.phase,
                action: "propose round",
            });
        }
        let balances = self
            .balances
            .clone()
            .ok_or(ProtocolError::InvalidTransition {
                from: self.phase,
                action: "propose round without balances",
            })?;
        let accounting = RoundAccounting::new(balances, &pattern, player_bond, casino_bond)?;
        let round = RoundSession {
            id: format!(
                "{}-round-{}",
                self.id,
                next_round_number(&self.active_round)
            ),
            phase: RoundPhase::CasinoCommitted,
            pattern,
            accounting,
            casino_commitment: Some(casino_commitment),
            player_commitment: None,
            player_preimage: None,
            casino_preimage: None,
            outcome: None,
        };
        let preview = round.preview();
        self.active_round = Some(round);
        self.phase = ChannelPhase::RoundProposed;
        Ok(preview)
    }

    pub fn player_commit(&mut self, player_commitment: Commitment) -> Result<(), ProtocolError> {
        if self.phase != ChannelPhase::RoundProposed {
            return Err(ProtocolError::InvalidTransition {
                from: self.phase,
                action: "commit player randomness",
            });
        }
        let round = self
            .active_round
            .as_mut()
            .ok_or(ProtocolError::MissingRound)?;
        if round.casino_commitment.is_none() {
            return Err(ProtocolError::CasinoMustCommitFirst);
        }
        round.player_commitment = Some(player_commitment);
        round.phase = RoundPhase::PlayerCommitted;
        self.phase = ChannelPhase::RoundSigned;
        Ok(())
    }

    pub fn reveal_player(&mut self, preimage: Preimage) -> Result<(), ProtocolError> {
        if self.phase != ChannelPhase::RoundSigned {
            return Err(ProtocolError::InvalidTransition {
                from: self.phase,
                action: "reveal player preimage",
            });
        }
        let round = self
            .active_round
            .as_mut()
            .ok_or(ProtocolError::MissingRound)?;
        let commitment = round
            .player_commitment
            .ok_or(ProtocolError::CasinoMustCommitFirst)?;
        roulette_core::verify_preimage(&preimage, commitment, DEFAULT_BASE_PREIMAGE_LEN)?;
        round.player_preimage = Some(preimage);
        round.phase = RoundPhase::PlayerRevealed;
        self.phase = ChannelPhase::RoundRevealed;
        Ok(())
    }

    pub fn reveal_casino_and_settle(
        &mut self,
        preimage: Preimage,
    ) -> Result<SettlementSummary, ProtocolError> {
        if self.phase != ChannelPhase::RoundRevealed {
            return Err(ProtocolError::InvalidTransition {
                from: self.phase,
                action: "reveal casino preimage",
            });
        }

        let balances = self.balances.clone().ok_or(ProtocolError::MissingRound)?;
        let round = self
            .active_round
            .as_mut()
            .ok_or(ProtocolError::MissingRound)?;
        let player_preimage = round
            .player_preimage
            .as_ref()
            .ok_or(ProtocolError::MissingRound)?;
        let player_commitment = round.player_commitment.ok_or(ProtocolError::MissingRound)?;
        let casino_commitment = round.casino_commitment.ok_or(ProtocolError::MissingRound)?;
        let outcome = roll_from_preimages(
            player_preimage,
            player_commitment,
            &preimage,
            casino_commitment,
            DEFAULT_BASE_PREIMAGE_LEN,
        )?;
        let new_balances = round.accounting.settle_balances(balances, outcome)?;
        let gross_payout = round.accounting.payout_table.gross_for(outcome);

        round.casino_preimage = Some(preimage);
        round.outcome = Some(outcome);
        round.phase = RoundPhase::Settled;
        self.balances = Some(new_balances.clone());
        self.phase = ChannelPhase::Settled;

        Ok(SettlementSummary {
            outcome,
            gross_payout,
            new_balances,
        })
    }

    pub fn current_round_preview(&self) -> Option<RoundPreview> {
        self.active_round.as_ref().map(RoundSession::preview)
    }

    pub fn current_enforcement_inventory(
        &self,
    ) -> Result<Option<EnforcementInventory>, ProtocolError> {
        let Some(round) = self.active_round.as_ref() else {
            return Ok(None);
        };
        let Some(balances) = self.balances.as_ref() else {
            return Ok(None);
        };
        let funding_txid = self
            .funding_txid
            .as_deref()
            .unwrap_or("unconfirmed-demo-funding-txid");
        let params = EnforcementParams::demo(&round.id, funding_txid);
        Ok(Some(build_enforcement_inventory(
            balances,
            &round.accounting,
            &params,
        )?))
    }

    pub fn action_hints(&self) -> Vec<ActionHint> {
        match self.phase {
            ChannelPhase::Created => vec![ActionHint::new(
                "propose_funding",
                "Create a joint funding proposal.",
            )],
            ChannelPhase::FundingProposed => vec![ActionHint::new(
                "broadcast_joint_funding",
                "Broadcast the jointly funded 2-of-2 channel transaction.",
            )],
            ChannelPhase::JointlyFunded => vec![ActionHint::new(
                "confirm_funding",
                "Wait for the funding transaction to confirm.",
            )],
            ChannelPhase::Confirmed => vec![ActionHint::new(
                "open_channel",
                "Open the confirmed channel for off-chain roulette rounds.",
            )],
            ChannelPhase::Open | ChannelPhase::Settled => vec![ActionHint::new(
                "propose_round",
                "Build a bet, verify accounting, and ask the casino to commit randomness.",
            )],
            ChannelPhase::RoundProposed => vec![
                ActionHint::new(
                    "inspect_enforcement",
                    "Inspect the enforcement inventory before committing player randomness.",
                ),
                ActionHint::new(
                    "player_commit",
                    "Generate browser-held player randomness and send only its commitment.",
                ),
                ActionHint::new(
                    "inspect_dispute",
                    "Inspect unilateral dispute and timeout paths for this round.",
                ),
            ],
            ChannelPhase::RoundSigned => vec![
                ActionHint::new(
                    "player_reveal",
                    "Reveal the browser-held player preimage after signatures are ready.",
                ),
                ActionHint::new(
                    "inspect_dispute",
                    "Inspect timeout paths if the casino stops responding.",
                ),
            ],
            ChannelPhase::RoundRevealed => vec![
                ActionHint::new(
                    "casino_reveal",
                    "Wait for the casino reveal and verify the settlement result.",
                ),
                ActionHint::new(
                    "player_timeout",
                    "If the casino withholds its reveal, use the second timeout path.",
                ),
            ],
            ChannelPhase::Disputed => vec![ActionHint::new(
                "monitor_dispute",
                "Monitor CSV windows, revocation paths, and settlement transactions.",
            )],
            ChannelPhase::Closed => Vec::new(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RoundSession {
    pub id: String,
    pub phase: RoundPhase,
    pub pattern: BettingPattern,
    pub accounting: RoundAccounting,
    pub casino_commitment: Option<Commitment>,
    pub player_commitment: Option<Commitment>,
    pub player_preimage: Option<Preimage>,
    pub casino_preimage: Option<Preimage>,
    pub outcome: Option<Outcome>,
}

impl RoundSession {
    pub fn preview(&self) -> RoundPreview {
        RoundPreview {
            round_id: self.id.clone(),
            stake: self.accounting.stake,
            max_gross_payout: self.accounting.max_gross_payout,
            casino_liability: self.accounting.casino_liability,
            player_bond: self.accounting.player_bond,
            casino_bond: self.accounting.casino_bond,
            risk_pot: self.accounting.risk_pot,
            game_pot: self.accounting.game_pot,
            player_base: self.accounting.player_base,
            casino_base: self.accounting.casino_base,
            payout_table: *self.accounting.payout_table.as_array(),
            payout_class_count: self.accounting.payout_classes.len(),
            casino_commitment_hex: self.casino_commitment.map(|commitment| hex(&commitment.0)),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RoundPreview {
    pub round_id: String,
    pub stake: Sats,
    pub max_gross_payout: Sats,
    pub casino_liability: Sats,
    pub player_bond: Sats,
    pub casino_bond: Sats,
    pub risk_pot: Sats,
    pub game_pot: Sats,
    pub player_base: Sats,
    pub casino_base: Sats,
    pub payout_table: [Sats; 37],
    pub payout_class_count: usize,
    pub casino_commitment_hex: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EnforcementPreview {
    pub round_id: String,
    pub funding_outpoint: String,
    pub commitment_templates: Vec<String>,
    pub reveal_templates: Vec<String>,
    pub settlement_leaf_count: usize,
    pub settlement_transaction_count: usize,
    pub timeout_path_count: usize,
    pub revocation_path_count: usize,
    pub invariants: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ActionHint {
    pub code: String,
    pub label: String,
}

impl ActionHint {
    pub fn new(code: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            code: code.into(),
            label: label.into(),
        }
    }
}

impl EnforcementPreview {
    pub fn from_inventory(round_id: impl Into<String>, inventory: &EnforcementInventory) -> Self {
        let reveal_templates = inventory
            .player_commitment
            .game_stage_zero
            .script_paths
            .iter()
            .chain(
                inventory
                    .casino_commitment
                    .game_stage_zero
                    .script_paths
                    .iter(),
            )
            .filter(|script| script.name.contains("_reveal_to_"))
            .map(|script| script.name.clone())
            .collect::<Vec<_>>();

        Self {
            round_id: round_id.into(),
            funding_outpoint: inventory.funding_output.outpoint.clone(),
            commitment_templates: vec![
                inventory.player_commitment.template_id.clone(),
                inventory.casino_commitment.template_id.clone(),
            ],
            reveal_templates,
            settlement_leaf_count: inventory.settlement_leaves.len(),
            settlement_transaction_count: inventory.settlement_transactions.len(),
            timeout_path_count: inventory.timeout_paths.len(),
            revocation_path_count: inventory.revocation_paths.len(),
            invariants: inventory.invariants.clone(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SettlementSummary {
    pub outcome: Outcome,
    pub gross_payout: Sats,
    pub new_balances: ChannelBalances,
}

pub fn demo_betting_pattern(
    red_stake: Sats,
    straight_17_stake: Sats,
) -> Result<BettingPattern, ProtocolError> {
    let mut bets = Vec::new();
    if red_stake > 0 {
        bets.push(Bet::red(red_stake)?);
    }
    if straight_17_stake > 0 {
        bets.push(Bet::straight_up(17, straight_17_stake)?);
    }
    Ok(BettingPattern::new(bets))
}

fn input_total(inputs: &[FundingInput], owner: FundingInputOwner) -> Result<Sats, ProtocolError> {
    inputs.iter().try_fold(0u64, |total, input| {
        if input.owner != owner {
            return Ok(total);
        }
        total
            .checked_add(input.amount)
            .ok_or(ProtocolError::Core(CoreError::ArithmeticOverflow))
    })
}

fn next_round_number(active_round: &Option<RoundSession>) -> u64 {
    active_round
        .as_ref()
        .and_then(|round| round.id.rsplit('-').next())
        .and_then(|value| value.parse::<u64>().ok())
        .map(|value| value + 1)
        .unwrap_or(1)
}

#[cfg(test)]
mod tests {
    use super::*;
    use roulette_core::DEFAULT_BASE_PREIMAGE_LEN;

    fn funding_proposal() -> JointFundingProposal {
        JointFundingProposal {
            terms: FundingTerms {
                player_contribution: 100_000,
                casino_contribution: 120_000,
                player_fee_reserve: 1_000,
                casino_fee_reserve: 1_000,
            },
            player_funding_key: "player-key".to_string(),
            casino_funding_key: "casino-key".to_string(),
            player_inputs: vec![FundingInput {
                txid: "a".repeat(64),
                vout: 0,
                amount: 100_000,
                owner: FundingInputOwner::Player,
            }],
            casino_inputs: vec![FundingInput {
                txid: "b".repeat(64),
                vout: 0,
                amount: 120_000,
                owner: FundingInputOwner::Casino,
            }],
        }
    }

    #[test]
    fn channel_reaches_open_after_joint_funding() {
        let mut session = ChannelSession::new("demo");
        let balances = session.propose_funding(funding_proposal()).unwrap();
        assert_eq!(balances.player, 99_000);
        assert_eq!(session.phase, ChannelPhase::FundingProposed);

        session.mark_jointly_funded("funding-txid").unwrap();
        session.mark_confirmed().unwrap();
        session.open().unwrap();

        assert_eq!(session.phase, ChannelPhase::Open);
    }

    #[test]
    fn round_can_settle_after_both_reveals() {
        let mut session = ChannelSession::new("demo");
        session.propose_funding(funding_proposal()).unwrap();
        session.mark_jointly_funded("funding-txid").unwrap();
        session.mark_confirmed().unwrap();
        session.open().unwrap();

        let casino_preimage =
            Preimage::from_share(DEFAULT_BASE_PREIMAGE_LEN, 4, b"casino").unwrap();
        let player_preimage =
            Preimage::from_share(DEFAULT_BASE_PREIMAGE_LEN, 13, b"player").unwrap();
        let preview = session
            .propose_round(
                demo_betting_pattern(1_000, 500).unwrap(),
                2_000,
                2_000,
                casino_preimage.commitment(),
            )
            .unwrap();
        assert_eq!(preview.stake, 1_500);

        session.player_commit(player_preimage.commitment()).unwrap();
        session.reveal_player(player_preimage).unwrap();
        let settlement = session.reveal_casino_and_settle(casino_preimage).unwrap();

        assert_eq!(settlement.outcome.get(), 17);
        assert_eq!(settlement.gross_payout, 18_000);
        assert_eq!(settlement.new_balances.player, 115_500);
        assert_eq!(settlement.new_balances.casino, 102_500);
    }

    #[test]
    fn round_exposes_enforcement_inventory() {
        let mut session = ChannelSession::new("demo");
        session.propose_funding(funding_proposal()).unwrap();
        session.mark_jointly_funded("funding-txid").unwrap();
        session.mark_confirmed().unwrap();
        session.open().unwrap();

        let casino_preimage =
            Preimage::from_share(DEFAULT_BASE_PREIMAGE_LEN, 4, b"casino").unwrap();
        session
            .propose_round(
                demo_betting_pattern(1_000, 500).unwrap(),
                2_000,
                2_000,
                casino_preimage.commitment(),
            )
            .unwrap();
        let inventory = session.current_enforcement_inventory().unwrap().unwrap();
        let preview = EnforcementPreview::from_inventory("round", &inventory);

        assert_eq!(preview.commitment_templates, vec!["txA_N", "txB_N"]);
        assert_eq!(preview.settlement_leaf_count, 3);
        assert_eq!(preview.settlement_transaction_count, 6);
        assert_eq!(preview.timeout_path_count, 4);
    }

    #[test]
    fn action_hints_follow_round_phase() {
        let mut session = ChannelSession::new("demo");
        session.propose_funding(funding_proposal()).unwrap();
        session.mark_jointly_funded("funding-txid").unwrap();
        session.mark_confirmed().unwrap();
        session.open().unwrap();
        assert_eq!(session.action_hints()[0].code, "propose_round");

        let casino_preimage =
            Preimage::from_share(DEFAULT_BASE_PREIMAGE_LEN, 4, b"casino").unwrap();
        let player_preimage =
            Preimage::from_share(DEFAULT_BASE_PREIMAGE_LEN, 13, b"player").unwrap();
        session
            .propose_round(
                demo_betting_pattern(1_000, 500).unwrap(),
                2_000,
                2_000,
                casino_preimage.commitment(),
            )
            .unwrap();
        assert!(session
            .action_hints()
            .iter()
            .any(|hint| hint.code == "player_commit"));

        session.player_commit(player_preimage.commitment()).unwrap();
        assert_eq!(session.action_hints()[0].code, "player_reveal");

        session.reveal_player(player_preimage).unwrap();
        assert_eq!(session.action_hints()[0].code, "casino_reveal");
    }

    #[test]
    fn player_cannot_commit_before_round() {
        let mut session = ChannelSession::new("demo");
        let preimage = Preimage::from_share(DEFAULT_BASE_PREIMAGE_LEN, 1, b"player").unwrap();

        assert!(matches!(
            session.player_commit(preimage.commitment()),
            Err(ProtocolError::InvalidTransition { .. })
        ));
    }
}
