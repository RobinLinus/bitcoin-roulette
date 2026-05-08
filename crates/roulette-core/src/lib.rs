use std::collections::BTreeMap;
use std::fmt;

pub const OUTCOME_COUNT: usize = 37;
pub const DEFAULT_BASE_PREIMAGE_LEN: usize = 12;
pub const CONSERVATIVE_BASE_PREIMAGE_LEN: usize = 32;

pub type Sats = u64;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Party {
    Player,
    Casino,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Outcome(u8);

impl Outcome {
    pub fn new(value: u8) -> Result<Self, CoreError> {
        if value <= 36 {
            Ok(Self(value))
        } else {
            Err(CoreError::InvalidOutcome(value))
        }
    }

    pub const fn get(self) -> u8 {
        self.0
    }

    pub fn all() -> impl Iterator<Item = Outcome> {
        (0..=36).map(Outcome)
    }
}

impl fmt::Display for Outcome {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CoreError {
    InvalidOutcome(u8),
    EmptyOutcomeSet,
    DuplicateOutcome(u8),
    ZeroStake,
    InvalidPayoutMultiplier,
    InsufficientPlayerBalance {
        required: Sats,
        available: Sats,
    },
    InsufficientCasinoBalance {
        required: Sats,
        available: Sats,
    },
    FundingBelowReserve {
        party: Party,
        contribution: Sats,
        reserve: Sats,
    },
    InvalidPreimageLength {
        len: usize,
        base_len: usize,
    },
    InvalidHex(String),
    CommitmentMismatch,
    PayoutClassPartition,
    ArithmeticOverflow,
}

impl fmt::Display for CoreError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CoreError::InvalidOutcome(value) => write!(f, "invalid roulette outcome {value}"),
            CoreError::EmptyOutcomeSet => write!(f, "bet outcome set must not be empty"),
            CoreError::DuplicateOutcome(value) => write!(f, "duplicate roulette outcome {value}"),
            CoreError::ZeroStake => write!(f, "bet stake must be greater than zero"),
            CoreError::InvalidPayoutMultiplier => {
                write!(f, "payout multiplier must be greater than zero")
            }
            CoreError::InsufficientPlayerBalance {
                required,
                available,
            } => write!(
                f,
                "player balance {available} sats is below required {required} sats"
            ),
            CoreError::InsufficientCasinoBalance {
                required,
                available,
            } => write!(
                f,
                "casino balance {available} sats is below required {required} sats"
            ),
            CoreError::FundingBelowReserve {
                party,
                contribution,
                reserve,
            } => write!(
                f,
                "{party:?} contribution {contribution} sats is below reserve {reserve} sats"
            ),
            CoreError::InvalidPreimageLength { len, base_len } => write!(
                f,
                "preimage length {len} does not encode a share for base length {base_len}"
            ),
            CoreError::InvalidHex(value) => write!(f, "invalid hex string: {value}"),
            CoreError::CommitmentMismatch => write!(f, "preimage does not match commitment"),
            CoreError::PayoutClassPartition => write!(f, "payout classes do not partition 0..36"),
            CoreError::ArithmeticOverflow => write!(f, "satoshi arithmetic overflow"),
        }
    }
}

impl std::error::Error for CoreError {}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FundingTerms {
    pub player_contribution: Sats,
    pub casino_contribution: Sats,
    pub player_fee_reserve: Sats,
    pub casino_fee_reserve: Sats,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChannelBalances {
    pub player: Sats,
    pub casino: Sats,
}

impl ChannelBalances {
    pub fn total(&self) -> Result<Sats, CoreError> {
        self.player
            .checked_add(self.casino)
            .ok_or(CoreError::ArithmeticOverflow)
    }
}

impl FundingTerms {
    pub fn validate(&self) -> Result<ChannelBalances, CoreError> {
        if self.player_contribution < self.player_fee_reserve {
            return Err(CoreError::FundingBelowReserve {
                party: Party::Player,
                contribution: self.player_contribution,
                reserve: self.player_fee_reserve,
            });
        }

        if self.casino_contribution < self.casino_fee_reserve {
            return Err(CoreError::FundingBelowReserve {
                party: Party::Casino,
                contribution: self.casino_contribution,
                reserve: self.casino_fee_reserve,
            });
        }

        Ok(ChannelBalances {
            player: self.player_contribution - self.player_fee_reserve,
            casino: self.casino_contribution - self.casino_fee_reserve,
        })
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Bet {
    pub label: String,
    pub stake: Sats,
    pub gross_payout_multiplier: u64,
    outcomes: Vec<Outcome>,
}

impl Bet {
    pub fn new(
        label: impl Into<String>,
        stake: Sats,
        gross_payout_multiplier: u64,
        outcomes: Vec<Outcome>,
    ) -> Result<Self, CoreError> {
        if stake == 0 {
            return Err(CoreError::ZeroStake);
        }
        if gross_payout_multiplier == 0 {
            return Err(CoreError::InvalidPayoutMultiplier);
        }
        if outcomes.is_empty() {
            return Err(CoreError::EmptyOutcomeSet);
        }

        let mut seen = [false; OUTCOME_COUNT];
        for outcome in &outcomes {
            let index = usize::from(outcome.get());
            if seen[index] {
                return Err(CoreError::DuplicateOutcome(outcome.get()));
            }
            seen[index] = true;
        }

        Ok(Self {
            label: label.into(),
            stake,
            gross_payout_multiplier,
            outcomes,
        })
    }

    pub fn straight_up(outcome: u8, stake: Sats) -> Result<Self, CoreError> {
        Self::new(
            format!("straight {outcome}"),
            stake,
            36,
            vec![Outcome::new(outcome)?],
        )
    }

    pub fn red(stake: Sats) -> Result<Self, CoreError> {
        Self::new("red", stake, 2, red_outcomes())
    }

    pub fn black(stake: Sats) -> Result<Self, CoreError> {
        Self::new("black", stake, 2, black_outcomes())
    }

    pub fn even(stake: Sats) -> Result<Self, CoreError> {
        Self::new(
            "even",
            stake,
            2,
            (2..=36).step_by(2).map(Outcome).collect::<Vec<Outcome>>(),
        )
    }

    pub fn odd(stake: Sats) -> Result<Self, CoreError> {
        Self::new(
            "odd",
            stake,
            2,
            (1..=35).step_by(2).map(Outcome).collect::<Vec<Outcome>>(),
        )
    }

    pub fn custom(
        label: impl Into<String>,
        stake: Sats,
        gross_payout_multiplier: u64,
        outcomes: &[u8],
    ) -> Result<Self, CoreError> {
        let outcomes = outcomes
            .iter()
            .copied()
            .map(Outcome::new)
            .collect::<Result<Vec<_>, _>>()?;
        Self::new(label, stake, gross_payout_multiplier, outcomes)
    }

    pub fn outcomes(&self) -> &[Outcome] {
        &self.outcomes
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BettingPattern {
    bets: Vec<Bet>,
}

impl BettingPattern {
    pub fn new(bets: Vec<Bet>) -> Self {
        Self { bets }
    }

    pub fn bets(&self) -> &[Bet] {
        &self.bets
    }

    pub fn total_stake(&self) -> Result<Sats, CoreError> {
        self.bets.iter().try_fold(0u64, |total, bet| {
            total
                .checked_add(bet.stake)
                .ok_or(CoreError::ArithmeticOverflow)
        })
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PayoutTable {
    gross: [Sats; OUTCOME_COUNT],
}

impl PayoutTable {
    pub fn from_pattern(pattern: &BettingPattern) -> Result<Self, CoreError> {
        let mut gross = [0u64; OUTCOME_COUNT];
        for bet in pattern.bets() {
            let gross_payout = bet
                .stake
                .checked_mul(bet.gross_payout_multiplier)
                .ok_or(CoreError::ArithmeticOverflow)?;

            for outcome in bet.outcomes() {
                let slot = &mut gross[usize::from(outcome.get())];
                *slot = slot
                    .checked_add(gross_payout)
                    .ok_or(CoreError::ArithmeticOverflow)?;
            }
        }
        Ok(Self { gross })
    }

    pub fn gross_for(&self, outcome: Outcome) -> Sats {
        self.gross[usize::from(outcome.get())]
    }

    pub fn max_gross(&self) -> Sats {
        self.gross.iter().copied().max().unwrap_or(0)
    }

    pub fn as_array(&self) -> &[Sats; OUTCOME_COUNT] {
        &self.gross
    }

    pub fn payout_classes(&self) -> Result<Vec<PayoutClass>, CoreError> {
        let mut grouped: BTreeMap<Sats, Vec<Outcome>> = BTreeMap::new();
        for outcome in Outcome::all() {
            grouped
                .entry(self.gross_for(outcome))
                .or_default()
                .push(outcome);
        }

        let classes = grouped
            .into_iter()
            .map(|(gross_payout, outcomes)| PayoutClass {
                gross_payout,
                outcomes,
            })
            .collect::<Vec<_>>();
        verify_payout_class_partition(&classes)?;
        Ok(classes)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PayoutClass {
    pub gross_payout: Sats,
    pub outcomes: Vec<Outcome>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RoundAccounting {
    pub stake: Sats,
    pub max_gross_payout: Sats,
    pub casino_liability: Sats,
    pub player_bond: Sats,
    pub casino_bond: Sats,
    pub risk_pot: Sats,
    pub game_pot: Sats,
    pub player_base: Sats,
    pub casino_base: Sats,
    pub payout_table: PayoutTable,
    pub payout_classes: Vec<PayoutClass>,
}

impl RoundAccounting {
    pub fn new(
        balances: ChannelBalances,
        pattern: &BettingPattern,
        player_bond: Sats,
        casino_bond: Sats,
    ) -> Result<Self, CoreError> {
        let stake = pattern.total_stake()?;
        let payout_table = PayoutTable::from_pattern(pattern)?;
        let max_gross_payout = payout_table.max_gross();
        let casino_liability = max_gross_payout.saturating_sub(stake);

        let player_required = stake
            .checked_add(player_bond)
            .ok_or(CoreError::ArithmeticOverflow)?;
        if balances.player < player_required {
            return Err(CoreError::InsufficientPlayerBalance {
                required: player_required,
                available: balances.player,
            });
        }

        let casino_required = casino_liability
            .checked_add(casino_bond)
            .ok_or(CoreError::ArithmeticOverflow)?;
        if balances.casino < casino_required {
            return Err(CoreError::InsufficientCasinoBalance {
                required: casino_required,
                available: balances.casino,
            });
        }

        let risk_pot = stake
            .checked_add(casino_liability)
            .ok_or(CoreError::ArithmeticOverflow)?;
        let game_pot = risk_pot
            .checked_add(player_bond)
            .and_then(|value| value.checked_add(casino_bond))
            .ok_or(CoreError::ArithmeticOverflow)?;

        let player_base = balances.player - stake - player_bond;
        let casino_base = balances.casino - casino_liability - casino_bond;
        let payout_classes = payout_table.payout_classes()?;

        let conserved = player_base
            .checked_add(casino_base)
            .and_then(|value| value.checked_add(game_pot))
            .ok_or(CoreError::ArithmeticOverflow)?;
        if conserved != balances.total()? {
            return Err(CoreError::ArithmeticOverflow);
        }

        Ok(Self {
            stake,
            max_gross_payout,
            casino_liability,
            player_bond,
            casino_bond,
            risk_pot,
            game_pot,
            player_base,
            casino_base,
            payout_table,
            payout_classes,
        })
    }

    pub fn settle_balances(
        &self,
        starting_balances: ChannelBalances,
        outcome: Outcome,
    ) -> Result<ChannelBalances, CoreError> {
        let gross = self.payout_table.gross_for(outcome);
        Ok(ChannelBalances {
            player: starting_balances
                .player
                .checked_sub(self.stake)
                .and_then(|value| value.checked_add(gross))
                .ok_or(CoreError::ArithmeticOverflow)?,
            casino: starting_balances
                .casino
                .checked_add(self.stake)
                .and_then(|value| value.checked_sub(gross))
                .ok_or(CoreError::ArithmeticOverflow)?,
        })
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Preimage {
    bytes: Vec<u8>,
}

impl Preimage {
    pub fn from_share(base_len: usize, share: u8, seed: &[u8]) -> Result<Self, CoreError> {
        if share > 36 {
            return Err(CoreError::InvalidOutcome(share));
        }
        let len = base_len + usize::from(share);
        let mut bytes = Vec::with_capacity(len);
        let mut counter = 0u64;
        while bytes.len() < len {
            let mut block_input = Vec::new();
            block_input.extend_from_slice(seed);
            block_input.extend_from_slice(&counter.to_be_bytes());
            let block = sha256(&block_input);
            bytes.extend_from_slice(&block);
            counter += 1;
        }
        bytes.truncate(len);
        Ok(Self { bytes })
    }

    pub fn from_bytes(bytes: Vec<u8>) -> Self {
        Self { bytes }
    }

    pub fn len(&self) -> usize {
        self.bytes.len()
    }

    pub fn is_empty(&self) -> bool {
        self.bytes.is_empty()
    }

    pub fn bytes(&self) -> &[u8] {
        &self.bytes
    }

    pub fn commitment(&self) -> Commitment {
        Commitment(sha256(&self.bytes))
    }

    pub fn share(&self, base_len: usize) -> Result<u8, CoreError> {
        share_from_len(self.len(), base_len)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Commitment(pub [u8; 32]);

impl Commitment {
    pub fn verify(&self, preimage: &Preimage) -> Result<u8, CoreError> {
        if preimage.commitment() == *self {
            preimage.share(DEFAULT_BASE_PREIMAGE_LEN)
        } else {
            Err(CoreError::CommitmentMismatch)
        }
    }
}

pub fn verify_preimage(
    preimage: &Preimage,
    commitment: Commitment,
    base_len: usize,
) -> Result<u8, CoreError> {
    if preimage.commitment() != commitment {
        return Err(CoreError::CommitmentMismatch);
    }
    preimage.share(base_len)
}

pub fn roll_from_shares(player_share: u8, casino_share: u8) -> Result<Outcome, CoreError> {
    if player_share > 36 {
        return Err(CoreError::InvalidOutcome(player_share));
    }
    if casino_share > 36 {
        return Err(CoreError::InvalidOutcome(casino_share));
    }
    Outcome::new((player_share + casino_share) % 37)
}

pub fn roll_from_preimages(
    player_preimage: &Preimage,
    player_commitment: Commitment,
    casino_preimage: &Preimage,
    casino_commitment: Commitment,
    base_len: usize,
) -> Result<Outcome, CoreError> {
    let player_share = verify_preimage(player_preimage, player_commitment, base_len)?;
    let casino_share = verify_preimage(casino_preimage, casino_commitment, base_len)?;
    roll_from_shares(player_share, casino_share)
}

pub fn red_outcomes() -> Vec<Outcome> {
    [
        1u8, 3, 5, 7, 9, 12, 14, 16, 18, 19, 21, 23, 25, 27, 30, 32, 34, 36,
    ]
    .into_iter()
    .map(Outcome)
    .collect()
}

pub fn black_outcomes() -> Vec<Outcome> {
    [
        2u8, 4, 6, 8, 10, 11, 13, 15, 17, 20, 22, 24, 26, 28, 29, 31, 33, 35,
    ]
    .into_iter()
    .map(Outcome)
    .collect()
}

pub fn parse_outcome_csv(input: &str) -> Result<Vec<Outcome>, CoreError> {
    let mut outcomes = Vec::new();
    for raw in input.split(',') {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            continue;
        }
        let value = trimmed
            .parse::<u8>()
            .map_err(|_| CoreError::InvalidOutcome(u8::MAX))?;
        outcomes.push(Outcome::new(value)?);
    }
    if outcomes.is_empty() {
        return Err(CoreError::EmptyOutcomeSet);
    }
    let mut seen = [false; OUTCOME_COUNT];
    for outcome in &outcomes {
        let index = usize::from(outcome.get());
        if seen[index] {
            return Err(CoreError::DuplicateOutcome(outcome.get()));
        }
        seen[index] = true;
    }
    Ok(outcomes)
}

pub fn hex(bytes: &[u8]) -> String {
    const TABLE: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        out.push(TABLE[(byte >> 4) as usize] as char);
        out.push(TABLE[(byte & 0x0f) as usize] as char);
    }
    out
}

pub fn decode_hex(input: &str) -> Result<Vec<u8>, CoreError> {
    if !input.len().is_multiple_of(2) {
        return Err(CoreError::InvalidHex(input.to_string()));
    }
    let bytes = input.as_bytes();
    let mut out = Vec::with_capacity(input.len() / 2);
    for index in (0..bytes.len()).step_by(2) {
        let hi = hex_value(bytes[index]).ok_or_else(|| CoreError::InvalidHex(input.to_string()))?;
        let lo =
            hex_value(bytes[index + 1]).ok_or_else(|| CoreError::InvalidHex(input.to_string()))?;
        out.push((hi << 4) | lo);
    }
    Ok(out)
}

fn hex_value(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}

fn share_from_len(len: usize, base_len: usize) -> Result<u8, CoreError> {
    let Some(delta) = len.checked_sub(base_len) else {
        return Err(CoreError::InvalidPreimageLength { len, base_len });
    };
    if delta <= 36 {
        Ok(delta as u8)
    } else {
        Err(CoreError::InvalidPreimageLength { len, base_len })
    }
}

fn verify_payout_class_partition(classes: &[PayoutClass]) -> Result<(), CoreError> {
    let mut seen = [false; OUTCOME_COUNT];
    for class in classes {
        for outcome in &class.outcomes {
            let index = usize::from(outcome.get());
            if seen[index] {
                return Err(CoreError::PayoutClassPartition);
            }
            seen[index] = true;
        }
    }
    if seen.into_iter().all(|seen| seen) {
        Ok(())
    } else {
        Err(CoreError::PayoutClassPartition)
    }
}

// Small, std-only SHA256 for commitment tests and demo-mode commitments.
// Consensus code should eventually use the selected Bitcoin hash crate.
pub fn sha256(input: &[u8]) -> [u8; 32] {
    const H0: [u32; 8] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab,
        0x5be0cd19,
    ];
    const K: [u32; 64] = [
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4,
        0xab1c5ed5, 0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe,
        0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f,
        0x4a7484aa, 0x5cb0a9dc, 0x76f988da, 0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7,
        0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967, 0x27b70a85, 0x2e1b2138, 0x4d2c6dfc,
        0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b,
        0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070, 0x19a4c116,
        0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
        0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7,
        0xc67178f2,
    ];

    let mut data = input.to_vec();
    let bit_len = (data.len() as u64) * 8;
    data.push(0x80);
    while data.len() % 64 != 56 {
        data.push(0);
    }
    data.extend_from_slice(&bit_len.to_be_bytes());

    let mut h = H0;
    for chunk in data.chunks_exact(64) {
        let mut w = [0u32; 64];
        for (i, word) in w.iter_mut().take(16).enumerate() {
            let start = i * 4;
            *word = u32::from_be_bytes([
                chunk[start],
                chunk[start + 1],
                chunk[start + 2],
                chunk[start + 3],
            ]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16]
                .wrapping_add(s0)
                .wrapping_add(w[i - 7])
                .wrapping_add(s1);
        }

        let mut a = h[0];
        let mut b = h[1];
        let mut c = h[2];
        let mut d = h[3];
        let mut e = h[4];
        let mut f = h[5];
        let mut g = h[6];
        let mut hh = h[7];

        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ ((!e) & g);
            let temp1 = hh
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(K[i])
                .wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let temp2 = s0.wrapping_add(maj);

            hh = g;
            g = f;
            f = e;
            e = d.wrapping_add(temp1);
            d = c;
            c = b;
            b = a;
            a = temp1.wrapping_add(temp2);
        }

        h[0] = h[0].wrapping_add(a);
        h[1] = h[1].wrapping_add(b);
        h[2] = h[2].wrapping_add(c);
        h[3] = h[3].wrapping_add(d);
        h[4] = h[4].wrapping_add(e);
        h[5] = h[5].wrapping_add(f);
        h[6] = h[6].wrapping_add(g);
        h[7] = h[7].wrapping_add(hh);
    }

    let mut out = [0u8; 32];
    for (index, word) in h.into_iter().enumerate() {
        out[index * 4..index * 4 + 4].copy_from_slice(&word.to_be_bytes());
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sha256_matches_known_vector() {
        assert_eq!(
            hex(&sha256(b"abc")),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }

    #[test]
    fn hex_round_trips_bytes() {
        let bytes = [0u8, 1, 15, 16, 254, 255];
        let encoded = hex(&bytes);

        assert_eq!(encoded, "00010f10feff");
        assert_eq!(decode_hex(&encoded).unwrap(), bytes);
        assert!(matches!(
            decode_hex("abc"),
            Err(CoreError::InvalidHex(value)) if value == "abc"
        ));
    }

    #[test]
    fn joint_funding_subtracts_fee_reserves() {
        let balances = FundingTerms {
            player_contribution: 100_000,
            casino_contribution: 200_000,
            player_fee_reserve: 1_000,
            casino_fee_reserve: 2_000,
        }
        .validate()
        .unwrap();

        assert_eq!(balances.player, 99_000);
        assert_eq!(balances.casino, 198_000);
    }

    #[test]
    fn red_and_straight_payouts_group_into_classes() {
        let pattern = BettingPattern::new(vec![
            Bet::red(1_000).unwrap(),
            Bet::straight_up(17, 500).unwrap(),
        ]);
        let table = PayoutTable::from_pattern(&pattern).unwrap();

        assert_eq!(table.gross_for(Outcome::new(1).unwrap()), 2_000);
        assert_eq!(table.gross_for(Outcome::new(17).unwrap()), 18_000);
        assert_eq!(table.gross_for(Outcome::new(2).unwrap()), 0);

        let classes = table.payout_classes().unwrap();
        assert_eq!(classes.len(), 3);
        assert!(classes.iter().any(|class| class.gross_payout == 0));
        assert!(classes.iter().any(|class| class.gross_payout == 2_000));
        assert!(classes.iter().any(|class| class.gross_payout == 18_000));
    }

    #[test]
    fn round_accounting_conserves_balances() {
        let balances = ChannelBalances {
            player: 50_000,
            casino: 100_000,
        };
        let pattern = BettingPattern::new(vec![Bet::straight_up(17, 1_000).unwrap()]);
        let accounting = RoundAccounting::new(balances.clone(), &pattern, 2_000, 2_000).unwrap();

        assert_eq!(accounting.stake, 1_000);
        assert_eq!(accounting.max_gross_payout, 36_000);
        assert_eq!(accounting.casino_liability, 35_000);
        assert_eq!(
            accounting.player_base + accounting.casino_base + accounting.game_pot,
            balances.total().unwrap()
        );

        let settled = accounting
            .settle_balances(balances, Outcome::new(17).unwrap())
            .unwrap();
        assert_eq!(settled.player, 85_000);
        assert_eq!(settled.casino, 65_000);
    }

    #[test]
    fn preimages_encode_shares_by_length() {
        let player = Preimage::from_share(DEFAULT_BASE_PREIMAGE_LEN, 12, b"player").unwrap();
        let casino = Preimage::from_share(DEFAULT_BASE_PREIMAGE_LEN, 30, b"casino").unwrap();
        let roll = roll_from_preimages(
            &player,
            player.commitment(),
            &casino,
            casino.commitment(),
            DEFAULT_BASE_PREIMAGE_LEN,
        )
        .unwrap();

        assert_eq!(player.len(), 24);
        assert_eq!(casino.len(), 42);
        assert_eq!(roll.get(), 5);
    }

    #[test]
    fn commitment_mismatch_rejects_preimage() {
        let player = Preimage::from_share(DEFAULT_BASE_PREIMAGE_LEN, 1, b"player").unwrap();
        let other = Preimage::from_share(DEFAULT_BASE_PREIMAGE_LEN, 1, b"other").unwrap();

        assert_eq!(
            verify_preimage(&player, other.commitment(), DEFAULT_BASE_PREIMAGE_LEN),
            Err(CoreError::CommitmentMismatch)
        );
    }
}
