use roulette_bitcoin::{
    build_dispute_inventory, build_enforcement_inventory, DisputeBranchPlan, DisputeInventory,
    EnforcementInventory, EnforcementParams,
};
use roulette_core::{
    decode_hex, hex, Bet, BettingPattern, ChannelBalances, Commitment, FundingTerms, Preimage,
    RoundAccounting, Sats, DEFAULT_BASE_PREIMAGE_LEN,
};
use roulette_protocol::{
    ChannelPhase, ChannelSession, FundingInput, FundingInputOwner, JointFundingProposal,
};
use std::collections::BTreeMap;
use std::env;
use std::fs::File;
use std::io::{ErrorKind, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

const DEFAULT_PLAYER_CONTRIBUTION: Sats = 100_000;
const DEFAULT_CASINO_CONTRIBUTION: Sats = 150_000;
const DEFAULT_PLAYER_FEE_RESERVE: Sats = 1_000;
const DEFAULT_CASINO_FEE_RESERVE: Sats = 1_000;
const DEFAULT_PLAYER_BOND: Sats = 2_000;
const DEFAULT_CASINO_BOND: Sats = 2_000;

fn main() -> std::io::Result<()> {
    let address = env::args()
        .nth(1)
        .unwrap_or_else(|| "127.0.0.1:8080".to_string());
    let state = Arc::new(Mutex::new(ServerState::new()));
    let listener = TcpListener::bind(&address)?;
    println!("roulette casino server listening on http://{address}");

    for stream in listener.incoming() {
        match stream {
            Ok(stream) => {
                let state = Arc::clone(&state);
                std::thread::spawn(move || {
                    if let Err(err) = handle_connection(stream, state) {
                        eprintln!("connection error: {err}");
                    }
                });
            }
            Err(err) => eprintln!("incoming connection failed: {err}"),
        }
    }
    Ok(())
}

#[derive(Debug)]
struct ServerState {
    session: ChannelSession,
    casino_preimage: Preimage,
    events: Vec<ProtocolEvent>,
    next_event_id: u64,
    latest_result: Option<RoundResult>,
    runtime: RuntimeConfig,
    signet: SignetConfig,
    signet_deposit_address: Option<String>,
    idempotency_cache: BTreeMap<String, String>,
}

#[derive(Clone, Debug)]
struct ProtocolEvent {
    id: u64,
    actor: String,
    action: String,
    detail: String,
}

#[derive(Clone, Debug)]
struct RoundResult {
    round_id: String,
    outcome: u8,
    gross_payout: Sats,
    player_balance: Sats,
    casino_balance: Sats,
    player_commitment_hex: String,
    casino_commitment_hex: String,
    player_share: u8,
    casino_share: u8,
    player_preimage_len: usize,
    casino_preimage_len: usize,
    payout_class_index: usize,
    payout_class_gross_payout: Sats,
    payout_class_outcomes: Vec<u8>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct SignetConfig {
    enabled: bool,
    rpc_url: Option<String>,
    rpc_user: Option<String>,
    rpc_password: Option<String>,
    wallet: Option<String>,
    read_only: bool,
}

#[derive(Clone, Debug, PartialEq)]
struct SignetRuntimeStatus {
    connected: bool,
    chain: Option<String>,
    blocks: Option<u64>,
    headers: Option<u64>,
    verification_progress: Option<String>,
    initial_block_download: Option<bool>,
    wallet_loaded: Option<bool>,
    wallet_balance_btc: Option<String>,
    error: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum RuntimeMode {
    Demo,
    Regtest,
    Signet,
    RealValue,
}

impl RuntimeMode {
    fn from_str(value: &str) -> Result<Self, String> {
        match value {
            "" | "demo" => Ok(Self::Demo),
            "regtest" => Ok(Self::Regtest),
            "signet" => Ok(Self::Signet),
            "real-value" | "real_value" | "mainnet" => Ok(Self::RealValue),
            _ => Err(format!("unsupported runtime mode '{value}'")),
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::Demo => "demo",
            Self::Regtest => "regtest",
            Self::Signet => "signet",
            Self::RealValue => "real-value",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct RuntimeConfig {
    mode: RuntimeMode,
    demo_simulation: bool,
    regtest_broadcast: bool,
    signet_broadcast: bool,
    real_value: bool,
}

impl RuntimeConfig {
    fn from_env() -> Self {
        let mode = env::var("BITCOIN_ROULETTE_MODE")
            .ok()
            .and_then(|value| RuntimeMode::from_str(&value).ok())
            .unwrap_or(RuntimeMode::Demo);
        Self {
            mode,
            demo_simulation: mode == RuntimeMode::Demo,
            regtest_broadcast: mode == RuntimeMode::Regtest
                && env_bool("BITCOIN_ROULETTE_REGTEST_ALLOW_BROADCAST"),
            signet_broadcast: mode == RuntimeMode::Signet
                && env_bool("BITCOIN_ROULETTE_SIGNET_ALLOW_BROADCAST"),
            real_value: mode == RuntimeMode::RealValue
                && env_bool("BITCOIN_ROULETTE_REAL_VALUE_ACKNOWLEDGE_RISK"),
        }
    }

    fn broadcast_allowed(&self, network: &str) -> bool {
        match (self.mode, network) {
            (RuntimeMode::Regtest, "regtest") => self.regtest_broadcast,
            (RuntimeMode::Signet, "signet") => self.signet_broadcast,
            (RuntimeMode::RealValue, "mainnet") => self.real_value,
            _ => false,
        }
    }
}

impl SignetConfig {
    fn from_env() -> Self {
        Self {
            enabled: env_bool("BITCOIN_ROULETTE_SIGNET_ENABLED"),
            rpc_url: env::var("BITCOIN_ROULETTE_SIGNET_RPC_URL").ok(),
            rpc_user: env::var("BITCOIN_ROULETTE_SIGNET_RPC_USER").ok(),
            rpc_password: env::var("BITCOIN_ROULETTE_SIGNET_RPC_PASSWORD").ok(),
            wallet: env::var("BITCOIN_ROULETTE_SIGNET_WALLET").ok(),
            read_only: !env_bool("BITCOIN_ROULETTE_SIGNET_ALLOW_BROADCAST"),
        }
    }

    fn configured(&self) -> bool {
        self.enabled
            && self.rpc_url.as_ref().is_some_and(|value| !value.is_empty())
            && self
                .rpc_user
                .as_ref()
                .is_some_and(|value| !value.is_empty())
            && self
                .rpc_password
                .as_ref()
                .is_some_and(|value| !value.is_empty())
    }
}

impl ServerState {
    fn new() -> Self {
        let casino_preimage = random_preimage().expect("OS randomness must be available");
        let mut session = ChannelSession::new("demo-session");
        let proposal = demo_funding_proposal();
        session
            .propose_funding(proposal)
            .expect("demo funding must validate");
        session
            .mark_jointly_funded("demo-regtest-funding-txid")
            .expect("demo funding transition must work");
        session
            .mark_confirmed()
            .expect("demo confirmation transition must work");
        session.open().expect("demo channel opens");

        let mut state = Self {
            session,
            casino_preimage,
            events: Vec::new(),
            next_event_id: 1,
            latest_result: None,
            runtime: RuntimeConfig::from_env(),
            signet: SignetConfig::from_env(),
            signet_deposit_address: None,
            idempotency_cache: BTreeMap::new(),
        };
        state.push_event(
            "casino",
            "funding_proposed",
            "Casino proposed demo channel terms and its funding contribution.",
        );
        state.push_event(
            "player_casino",
            "joint_funding_confirmed",
            "Player and casino jointly funded and confirmed the 2-of-2 channel output.",
        );
        state.push_event(
            "casino",
            "channel_opened",
            "Casino server opened the demo channel for player rounds.",
        );
        state
    }

    fn reset(&mut self) {
        *self = Self::new();
    }

    fn push_event(
        &mut self,
        actor: impl Into<String>,
        action: impl Into<String>,
        detail: impl Into<String>,
    ) {
        self.events.push(ProtocolEvent {
            id: self.next_event_id,
            actor: actor.into(),
            action: action.into(),
            detail: detail.into(),
        });
        self.next_event_id += 1;
    }
}

fn handle_connection(mut stream: TcpStream, state: Arc<Mutex<ServerState>>) -> std::io::Result<()> {
    let mut buffer = [0u8; 8192];
    let read = stream.read(&mut buffer)?;
    if read == 0 {
        return Ok(());
    }
    let request = String::from_utf8_lossy(&buffer[..read]);
    let Some(request_line) = request.lines().next() else {
        return Ok(());
    };
    let response = route_request(request_line, state);
    stream.write_all(response.as_bytes())?;
    stream.flush()
}

fn route_request(request_line: &str, state: Arc<Mutex<ServerState>>) -> String {
    let mut parts = request_line.split_whitespace();
    let method = parts.next().unwrap_or("");
    let target = parts.next().unwrap_or("/");
    if method != "GET" && method != "POST" {
        return response(405, "text/plain", "method not allowed");
    }

    let (path, query) = split_target(target);
    match path {
        "/" => response(
            200,
            "text/html; charset=utf-8",
            &roulette_client::index_html(),
        ),
        "/api/session" => {
            let state = state.lock().expect("server state poisoned");
            response(200, "application/json", &session_json(&state))
        }
        "/api/preview" => {
            let params = parse_query(query);
            match preview_json(&params, &state) {
                Ok(body) => response(200, "application/json", &body),
                Err(err) => response(400, "application/json", &json_error(&err.to_string())),
            }
        }
        "/api/round/propose" => {
            let params = parse_query(query);
            match idempotent_json("round_propose", &params, &state, || {
                propose_round_json(&params, &state)
            }) {
                Ok(body) => response(200, "application/json", &body),
                Err(err) => response(400, "application/json", &json_error(&err.to_string())),
            }
        }
        "/api/round/player-commit" => {
            let params = parse_query(query);
            match idempotent_json("player_commit", &params, &state, || {
                player_commit_json(&params, &state)
            }) {
                Ok(body) => response(200, "application/json", &body),
                Err(err) => response(400, "application/json", &json_error(&err.to_string())),
            }
        }
        "/api/round/player-reveal" => {
            let params = parse_query(query);
            match idempotent_json("player_reveal", &params, &state, || {
                player_reveal_json(&params, &state)
            }) {
                Ok(body) => response(200, "application/json", &body),
                Err(err) => response(400, "application/json", &json_error(&err.to_string())),
            }
        }
        "/api/round/casino-reveal" => {
            let params = parse_query(query);
            match idempotent_json("casino_reveal", &params, &state, || {
                casino_reveal_json(&state)
            }) {
                Ok(body) => response(200, "application/json", &body),
                Err(err) => response(400, "application/json", &json_error(&err.to_string())),
            }
        }
        "/api/enforcement" => match current_enforcement_json(&state) {
            Ok(body) => response(200, "application/json", &body),
            Err(err) => response(400, "application/json", &json_error(&err.to_string())),
        },
        "/api/dispute" => match current_dispute_json(&state) {
            Ok(body) => response(200, "application/json", &body),
            Err(err) => response(400, "application/json", &json_error(&err.to_string())),
        },
        "/api/signet/status" => {
            let state = state.lock().expect("server state poisoned");
            response(
                200,
                "application/json",
                &signet_status_json(&state.signet, state.signet_deposit_address.as_deref()),
            )
        }
        "/api/signet/deposit-address" => match signet_deposit_address_json(&state) {
            Ok(body) => response(200, "application/json", &body),
            Err(err) => response(400, "application/json", &json_error(&err.to_string())),
        },
        "/api/reset" => {
            let mut state = state.lock().expect("server state poisoned");
            state.reset();
            response(200, "application/json", "{\"ok\":true}")
        }
        _ => response(404, "text/plain", "not found"),
    }
}

fn demo_funding_proposal() -> JointFundingProposal {
    JointFundingProposal {
        terms: FundingTerms {
            player_contribution: DEFAULT_PLAYER_CONTRIBUTION,
            casino_contribution: DEFAULT_CASINO_CONTRIBUTION,
            player_fee_reserve: DEFAULT_PLAYER_FEE_RESERVE,
            casino_fee_reserve: DEFAULT_CASINO_FEE_RESERVE,
        },
        player_funding_key: "demo-player-2of2-key".to_string(),
        casino_funding_key: "demo-casino-2of2-key".to_string(),
        player_inputs: vec![FundingInput {
            txid: "11".repeat(32),
            vout: 0,
            amount: DEFAULT_PLAYER_CONTRIBUTION,
            owner: FundingInputOwner::Player,
        }],
        casino_inputs: vec![FundingInput {
            txid: "22".repeat(32),
            vout: 0,
            amount: DEFAULT_CASINO_CONTRIBUTION,
            owner: FundingInputOwner::Casino,
        }],
    }
}

fn idempotent_json<F>(
    scope: &str,
    params: &BTreeMap<String, String>,
    state: &Arc<Mutex<ServerState>>,
    action: F,
) -> Result<String, Box<dyn std::error::Error>>
where
    F: FnOnce() -> Result<String, Box<dyn std::error::Error>>,
{
    let Some(key) = params
        .get("idempotency_key")
        .filter(|value| !value.trim().is_empty())
        .map(|value| format!("{scope}:{value}"))
    else {
        return action();
    };

    if let Some(cached) = state
        .lock()
        .expect("server state poisoned")
        .idempotency_cache
        .get(&key)
        .cloned()
    {
        return Ok(cached);
    }

    let body = action()?;
    state
        .lock()
        .expect("server state poisoned")
        .idempotency_cache
        .insert(key, body.clone());
    Ok(body)
}

fn random_preimage() -> Result<Preimage, Box<dyn std::error::Error>> {
    let mut share_byte = [0u8; 1];
    fill_random_bytes(&mut share_byte)?;
    let share = share_byte[0] % 37;
    let mut bytes = vec![0u8; DEFAULT_BASE_PREIMAGE_LEN + usize::from(share)];
    fill_random_bytes(&mut bytes)?;
    Ok(Preimage::from_bytes(bytes))
}

fn fill_random_bytes(bytes: &mut [u8]) -> std::io::Result<()> {
    File::open("/dev/urandom")?.read_exact(bytes)
}

fn preview_json(
    params: &BTreeMap<String, String>,
    state: &Arc<Mutex<ServerState>>,
) -> Result<String, Box<dyn std::error::Error>> {
    let player_bond = get_sats(params, "player_bond", DEFAULT_PLAYER_BOND)?;
    let casino_bond = get_sats(params, "casino_bond", DEFAULT_CASINO_BOND)?;
    let pattern = betting_pattern_from_params(params)?;
    let state = state.lock().expect("server state poisoned");
    let balances = state.session.balances.clone().unwrap_or(ChannelBalances {
        player: 0,
        casino: 0,
    });
    let accounting = RoundAccounting::new(balances.clone(), &pattern, player_bond, casino_bond)?;
    let params = EnforcementParams::demo("preview-round", "demo-regtest-funding-txid");
    let inventory = build_enforcement_inventory(&balances, &accounting, &params)?;
    Ok(round_preview_json(
        &balances,
        &accounting,
        &state.casino_preimage,
        &inventory,
    ))
}

fn propose_round_json(
    params: &BTreeMap<String, String>,
    state: &Arc<Mutex<ServerState>>,
) -> Result<String, Box<dyn std::error::Error>> {
    let player_bond = get_sats(params, "player_bond", DEFAULT_PLAYER_BOND)?;
    let casino_bond = get_sats(params, "casino_bond", DEFAULT_CASINO_BOND)?;
    let pattern = betting_pattern_from_params(params)?;

    let mut state = state.lock().expect("server state poisoned");
    state.casino_preimage = random_preimage()?;
    let casino_commitment = state.casino_preimage.commitment();
    let preview =
        state
            .session
            .propose_round(pattern, player_bond, casino_bond, casino_commitment)?;
    let inventory = state
        .session
        .current_enforcement_inventory()?
        .ok_or("missing enforcement inventory after round proposal")?;
    let balances = state
        .session
        .balances
        .clone()
        .ok_or("missing balances after round proposal")?;
    state.push_event(
        "casino",
        "round_proposed",
        format!(
            "Casino committed randomness {} for {} before the player commitment.",
            preview.casino_commitment_hex.clone().unwrap_or_default(),
            preview.round_id
        ),
    );
    Ok(round_preview_from_protocol_json(
        &balances,
        &preview,
        &inventory,
        "round_proposed",
    ))
}

fn player_commit_json(
    params: &BTreeMap<String, String>,
    state: &Arc<Mutex<ServerState>>,
) -> Result<String, Box<dyn std::error::Error>> {
    let player_commitment = commitment_param(params, "player_commitment")?;
    let mut state = state.lock().expect("server state poisoned");
    state.session.player_commit(player_commitment)?;
    state.push_event(
        "player",
        "player_commit",
        format!(
            "Browser generated player randomness and sent commitment {}.",
            hex(&player_commitment.0)
        ),
    );
    Ok(format!(
        "{{\"ok\":true,\"phase\":\"{}\",\"player_commitment\":\"{}\"}}",
        phase_name(state.session.phase),
        hex(&player_commitment.0)
    ))
}

fn player_reveal_json(
    params: &BTreeMap<String, String>,
    state: &Arc<Mutex<ServerState>>,
) -> Result<String, Box<dyn std::error::Error>> {
    let player_preimage = preimage_param(params, "player_preimage")?;
    let mut state = state.lock().expect("server state poisoned");
    let preimage_len = player_preimage.len();
    state.session.reveal_player(player_preimage)?;
    state.push_event(
        "player",
        "player_reveal",
        format!("Browser revealed player preimage length {preimage_len}."),
    );
    Ok(format!(
        "{{\"ok\":true,\"phase\":\"{}\",\"player_preimage_len\":{}}}",
        phase_name(state.session.phase),
        preimage_len
    ))
}

fn casino_reveal_json(
    state: &Arc<Mutex<ServerState>>,
) -> Result<String, Box<dyn std::error::Error>> {
    let mut state = state.lock().expect("server state poisoned");
    let casino_preimage = state.casino_preimage.clone();
    let casino_preimage_len = casino_preimage.len();
    let round_id = state
        .session
        .active_round
        .as_ref()
        .map(|round| round.id.clone())
        .ok_or("missing active round before casino reveal")?;
    let settlement = state.session.reveal_casino_and_settle(casino_preimage)?;
    let (
        player_commitment_hex,
        casino_commitment_hex,
        player_share,
        casino_share,
        player_preimage_len,
        payout_class_index,
        payout_class_gross_payout,
        payout_class_outcomes,
    ) = {
        let round = state
            .session
            .active_round
            .as_ref()
            .ok_or("missing settled round after casino reveal")?;
        let player_commitment = round
            .player_commitment
            .ok_or("missing player commitment after settlement")?;
        let casino_commitment = round
            .casino_commitment
            .ok_or("missing casino commitment after settlement")?;
        let player_preimage = round
            .player_preimage
            .as_ref()
            .ok_or("missing player preimage after settlement")?;
        let casino_preimage = round
            .casino_preimage
            .as_ref()
            .ok_or("missing casino preimage after settlement")?;
        let payout_class_index = round
            .accounting
            .payout_classes
            .iter()
            .position(|class| class.outcomes.contains(&settlement.outcome))
            .ok_or("settled outcome missing payout class")?;
        let payout_class = &round.accounting.payout_classes[payout_class_index];
        (
            hex(&player_commitment.0),
            hex(&casino_commitment.0),
            player_preimage.share(DEFAULT_BASE_PREIMAGE_LEN)?,
            casino_preimage.share(DEFAULT_BASE_PREIMAGE_LEN)?,
            player_preimage.len(),
            payout_class_index,
            payout_class.gross_payout,
            payout_class
                .outcomes
                .iter()
                .map(|outcome| outcome.get())
                .collect::<Vec<_>>(),
        )
    };
    state.latest_result = Some(RoundResult {
        round_id,
        outcome: settlement.outcome.get(),
        gross_payout: settlement.gross_payout,
        player_balance: settlement.new_balances.player,
        casino_balance: settlement.new_balances.casino,
        player_commitment_hex,
        casino_commitment_hex,
        player_share,
        casino_share,
        player_preimage_len,
        casino_preimage_len,
        payout_class_index,
        payout_class_gross_payout,
        payout_class_outcomes,
    });
    state.push_event(
        "casino",
        "casino_reveal",
        format!(
            "Casino revealed its preimage, roll {} paid {} sats gross, balances are player {} / casino {}.",
            settlement.outcome.get(),
            settlement.gross_payout,
            settlement.new_balances.player,
            settlement.new_balances.casino
        ),
    );
    Ok(format!(
        "{{\"ok\":true,\"phase\":\"{}\",\"outcome\":{},\"gross_payout\":{},\"player_balance\":{},\"casino_balance\":{},\"casino_preimage_len\":{}}}",
        phase_name(state.session.phase),
        settlement.outcome.get(),
        settlement.gross_payout,
        settlement.new_balances.player,
        settlement.new_balances.casino,
        casino_preimage_len
    ))
}

fn current_enforcement_json(
    state: &Arc<Mutex<ServerState>>,
) -> Result<String, Box<dyn std::error::Error>> {
    let state = state.lock().expect("server state poisoned");
    let inventory = state
        .session
        .current_enforcement_inventory()?
        .ok_or("no active round enforcement inventory")?;
    Ok(enforcement_json(&inventory))
}

fn current_dispute_json(
    state: &Arc<Mutex<ServerState>>,
) -> Result<String, Box<dyn std::error::Error>> {
    let state = state.lock().expect("server state poisoned");
    let inventory = state
        .session
        .current_enforcement_inventory()?
        .ok_or("no active round dispute inventory")?;
    Ok(dispute_json(&build_dispute_inventory(&inventory)))
}

fn signet_deposit_address_json(
    state: &Arc<Mutex<ServerState>>,
) -> Result<String, Box<dyn std::error::Error>> {
    let mut state = state.lock().expect("server state poisoned");
    if let Some(address) = state.signet_deposit_address.as_deref() {
        return Ok(format!(
            "{{\"ok\":true,\"network\":\"signet\",\"address\":\"{}\",\"cached\":true}}",
            escape_json(address)
        ));
    }
    let address = request_signet_deposit_address(&state.signet)?;
    state.signet_deposit_address = Some(address.clone());
    state.push_event(
        "casino",
        "signet_deposit_address",
        format!("Casino wallet derived signet deposit address {address}."),
    );
    Ok(format!(
        "{{\"ok\":true,\"network\":\"signet\",\"address\":\"{}\",\"cached\":false}}",
        escape_json(&address)
    ))
}

fn round_preview_from_protocol_json(
    balances: &ChannelBalances,
    preview: &roulette_protocol::RoundPreview,
    inventory: &EnforcementInventory,
    status: &str,
) -> String {
    let player_required = preview.stake + preview.player_bond;
    let casino_required = preview.casino_liability + preview.casino_bond;
    let player_margin = balances.player.saturating_sub(player_required);
    let casino_margin = balances.casino.saturating_sub(casino_required);
    let payout_table = preview
        .payout_table
        .iter()
        .map(u64::to_string)
        .collect::<Vec<_>>()
        .join(",");
    format!(
        "{{\"ok\":true,\"status\":\"{}\",\"round_id\":\"{}\",\"player_balance\":{},\"casino_balance\":{},\"stake\":{},\"max_gross_payout\":{},\"casino_liability\":{},\"player_bond\":{},\"casino_bond\":{},\"player_required\":{},\"casino_required\":{},\"player_margin\":{},\"casino_margin\":{},\"risk_pot\":{},\"game_pot\":{},\"player_base\":{},\"casino_base\":{},\"payout_class_count\":{},\"payout_table\":[{}],\"casino_commitment\":\"{}\",\"enforcement\":{}}}",
        escape_json(status),
        escape_json(&preview.round_id),
        balances.player,
        balances.casino,
        preview.stake,
        preview.max_gross_payout,
        preview.casino_liability,
        preview.player_bond,
        preview.casino_bond,
        player_required,
        casino_required,
        player_margin,
        casino_margin,
        preview.risk_pot,
        preview.game_pot,
        preview.player_base,
        preview.casino_base,
        preview.payout_class_count,
        payout_table,
        preview.casino_commitment_hex.clone().unwrap_or_default(),
        enforcement_json(inventory)
    )
}

fn betting_pattern_from_params(
    params: &BTreeMap<String, String>,
) -> Result<BettingPattern, Box<dyn std::error::Error>> {
    if let Some(encoded) = params.get("bets").filter(|value| !value.trim().is_empty()) {
        return pattern_from_encoded_bets(encoded);
    }
    let red_stake = get_sats(params, "red_stake", 1_000)?;
    let straight_17_stake = get_sats(params, "straight_17_stake", 500)?;
    pattern_from_stakes(red_stake, straight_17_stake)
}

fn pattern_from_stakes(
    red_stake: Sats,
    straight_17_stake: Sats,
) -> Result<BettingPattern, Box<dyn std::error::Error>> {
    let mut bets = Vec::new();
    if red_stake > 0 {
        bets.push(Bet::red(red_stake)?);
    }
    if straight_17_stake > 0 {
        bets.push(Bet::straight_up(17, straight_17_stake)?);
    }
    Ok(BettingPattern::new(bets))
}

fn pattern_from_encoded_bets(encoded: &str) -> Result<BettingPattern, Box<dyn std::error::Error>> {
    let bets = encoded
        .split(';')
        .filter(|entry| !entry.trim().is_empty())
        .map(bet_from_encoded_entry)
        .collect::<Result<Vec<_>, _>>()?;
    if bets.is_empty() {
        return Err("place at least one bet".into());
    }
    Ok(BettingPattern::new(bets))
}

fn bet_from_encoded_entry(entry: &str) -> Result<Bet, Box<dyn std::error::Error>> {
    let parts = entry.split(':').collect::<Vec<_>>();
    let kind = parts.first().copied().unwrap_or_default();
    match kind {
        "straight" if parts.len() == 3 => {
            let outcome = parts[1].parse::<u8>()?;
            let stake = parts[2].parse::<Sats>()?;
            Ok(Bet::straight_up(outcome, stake)?)
        }
        "red" if parts.len() == 2 => Ok(Bet::red(parts[1].parse::<Sats>()?)?),
        "black" if parts.len() == 2 => Ok(Bet::black(parts[1].parse::<Sats>()?)?),
        "even" if parts.len() == 2 => Ok(Bet::even(parts[1].parse::<Sats>()?)?),
        "odd" if parts.len() == 2 => Ok(Bet::odd(parts[1].parse::<Sats>()?)?),
        "low" if parts.len() == 2 => Ok(Bet::custom(
            "1 to 18",
            parts[1].parse::<Sats>()?,
            2,
            &(1..=18).collect::<Vec<_>>(),
        )?),
        "high" if parts.len() == 2 => Ok(Bet::custom(
            "19 to 36",
            parts[1].parse::<Sats>()?,
            2,
            &(19..=36).collect::<Vec<_>>(),
        )?),
        "dozen" if parts.len() == 3 => {
            let dozen = parts[1].parse::<u8>()?;
            let outcomes = match dozen {
                1 => (1..=12).collect::<Vec<_>>(),
                2 => (13..=24).collect::<Vec<_>>(),
                3 => (25..=36).collect::<Vec<_>>(),
                _ => return Err("dozen must be 1, 2, or 3".into()),
            };
            Ok(Bet::custom(
                format!("dozen {dozen}"),
                parts[2].parse::<Sats>()?,
                3,
                &outcomes,
            )?)
        }
        "column" if parts.len() == 3 => {
            let column = parts[1].parse::<u8>()?;
            let outcomes = match column {
                1 => (1..=34).step_by(3).collect::<Vec<_>>(),
                2 => (2..=35).step_by(3).collect::<Vec<_>>(),
                3 => (3..=36).step_by(3).collect::<Vec<_>>(),
                _ => return Err("column must be 1, 2, or 3".into()),
            };
            Ok(Bet::custom(
                format!("column {column}"),
                parts[2].parse::<Sats>()?,
                3,
                &outcomes,
            )?)
        }
        _ => Err(format!("invalid bet entry '{entry}'").into()),
    }
}

fn round_preview_json(
    balances: &ChannelBalances,
    accounting: &RoundAccounting,
    casino_preimage: &Preimage,
    inventory: &EnforcementInventory,
) -> String {
    let player_required = accounting.stake + accounting.player_bond;
    let casino_required = accounting.casino_liability + accounting.casino_bond;
    let player_margin = balances.player.saturating_sub(player_required);
    let casino_margin = balances.casino.saturating_sub(casino_required);
    let payout_table = accounting
        .payout_table
        .as_array()
        .iter()
        .map(u64::to_string)
        .collect::<Vec<_>>()
        .join(",");
    let payout_classes = accounting
        .payout_classes
        .iter()
        .map(|class| {
            let outcomes = class
                .outcomes
                .iter()
                .map(|outcome| outcome.get().to_string())
                .collect::<Vec<_>>()
                .join(",");
            format!(
                "{{\"gross_payout\":{},\"outcomes\":[{}]}}",
                class.gross_payout, outcomes
            )
        })
        .collect::<Vec<_>>()
        .join(",");

    format!(
        "{{\"player_balance\":{},\"casino_balance\":{},\"stake\":{},\"max_gross_payout\":{},\"casino_liability\":{},\"player_bond\":{},\"casino_bond\":{},\"player_required\":{},\"casino_required\":{},\"player_margin\":{},\"casino_margin\":{},\"risk_pot\":{},\"game_pot\":{},\"player_base\":{},\"casino_base\":{},\"payout_table\":[{}],\"payout_classes\":[{}],\"casino_commitment\":\"{}\",\"enforcement\":{}}}",
        balances.player,
        balances.casino,
        accounting.stake,
        accounting.max_gross_payout,
        accounting.casino_liability,
        accounting.player_bond,
        accounting.casino_bond,
        player_required,
        casino_required,
        player_margin,
        casino_margin,
        accounting.risk_pot,
        accounting.game_pot,
        accounting.player_base,
        accounting.casino_base,
        payout_table,
        payout_classes,
        hex(&casino_preimage.commitment().0),
        enforcement_json(inventory)
    )
}

fn enforcement_json(inventory: &EnforcementInventory) -> String {
    let commitment_templates = [
        inventory.player_commitment.template_id.as_str(),
        inventory.casino_commitment.template_id.as_str(),
    ]
    .iter()
    .map(|value| format!("\"{}\"", escape_json(value)))
    .collect::<Vec<_>>()
    .join(",");
    let settlement_leaves = inventory
        .settlement_leaves
        .iter()
        .map(|leaf| {
            let outcomes = leaf
                .outcomes
                .iter()
                .map(u8::to_string)
                .collect::<Vec<_>>()
                .join(",");
            format!(
                "{{\"class_index\":{},\"gross_payout\":{},\"outcomes\":[{}],\"script\":\"{}\"}}",
                leaf.class_index,
                leaf.gross_payout,
                outcomes,
                escape_json(&leaf.script_plan.name)
            )
        })
        .collect::<Vec<_>>()
        .join(",");
    let timeout_paths = inventory
        .timeout_paths
        .iter()
        .map(|path| {
            format!(
                "{{\"label\":\"{}\",\"from_output\":\"{}\",\"winner\":\"{}\",\"csv_delay_blocks\":{},\"sweeps_value\":{}}}",
                escape_json(&path.label),
                escape_json(&path.from_output),
                path.winner.label(),
                path.csv_delay_blocks,
                path.sweeps_value
            )
        })
        .collect::<Vec<_>>()
        .join(",");
    let invariants = inventory
        .invariants
        .iter()
        .map(|value| format!("\"{}\"", escape_json(value)))
        .collect::<Vec<_>>()
        .join(",");

    format!(
        "{{\"funding_outpoint\":\"{}\",\"funding_value\":{},\"commitment_templates\":[{}],\"settlement_leaf_count\":{},\"settlement_transaction_count\":{},\"timeout_path_count\":{},\"revocation_path_count\":{},\"settlement_leaves\":[{}],\"timeout_paths\":[{}],\"invariants\":[{}]}}",
        escape_json(&inventory.funding_output.outpoint),
        inventory.funding_output.value,
        commitment_templates,
        inventory.settlement_leaves.len(),
        inventory.settlement_transactions.len(),
        inventory.timeout_paths.len(),
        inventory.revocation_paths.len(),
        settlement_leaves,
        timeout_paths,
        invariants
    )
}

fn dispute_json(dispute: &DisputeInventory) -> String {
    let revocations = dispute
        .revoked_state_punishments
        .iter()
        .map(|path| {
            let protected = path
                .protected_outputs
                .iter()
                .map(|output| format!("\"{}\"", escape_json(output)))
                .collect::<Vec<_>>()
                .join(",");
            format!(
                "{{\"label\":\"{}\",\"stale_broadcaster\":\"{}\",\"sweep_party\":\"{}\",\"protected_outputs\":[{}]}}",
                escape_json(&path.label),
                path.stale_broadcaster.label(),
                path.sweep_party.label(),
                protected
            )
        })
        .collect::<Vec<_>>()
        .join(",");
    let notes = dispute
        .notes
        .iter()
        .map(|note| format!("\"{}\"", escape_json(note)))
        .collect::<Vec<_>>()
        .join(",");

    format!(
        "{{\"player_started\":{},\"casino_started\":{},\"revoked_state_punishments\":[{}],\"notes\":[{}]}}",
        dispute_branch_json(&dispute.player_started),
        dispute_branch_json(&dispute.casino_started),
        revocations,
        notes
    )
}

fn dispute_branch_json(branch: &DisputeBranchPlan) -> String {
    format!(
        "{{\"starter\":\"{}\",\"commitment_template\":\"{}\",\"game_stage_zero\":\"{}\",\"reveal_transaction\":\"{}\",\"game_stage_one\":\"{}\",\"first_timeout\":{},\"second_timeout\":{},\"settlement_transaction_count\":{}}}",
        branch.starter.label(),
        escape_json(&branch.commitment_template),
        escape_json(&branch.game_stage_zero),
        escape_json(&branch.reveal_transaction),
        escape_json(&branch.game_stage_one),
        timeout_json(&branch.first_timeout),
        timeout_json(&branch.second_timeout),
        branch.settlement_transaction_count
    )
}

fn timeout_json(path: &roulette_bitcoin::TimeoutPathPlan) -> String {
    format!(
        "{{\"label\":\"{}\",\"from_output\":\"{}\",\"winner\":\"{}\",\"csv_delay_blocks\":{},\"sweeps_value\":{}}}",
        escape_json(&path.label),
        escape_json(&path.from_output),
        path.winner.label(),
        path.csv_delay_blocks,
        path.sweeps_value
    )
}

fn session_json(state: &ServerState) -> String {
    let session = &state.session;
    let balances = session
        .balances
        .as_ref()
        .map(|balances| {
            format!(
                "\"player_balance\":{},\"casino_balance\":{}",
                balances.player, balances.casino
            )
        })
        .unwrap_or_else(|| "\"player_balance\":null,\"casino_balance\":null".to_string());
    format!(
        "{{\"id\":\"{}\",\"protocol_version\":{},\"server_role\":\"casino\",\"browser_role\":\"player\",\"runtime\":{},\"phase\":\"{}\",{},\"funding_txid\":\"{}\",\"funding\":{},\"latest_result\":{},\"events\":[{}],\"action_hints\":[{}]}}",
        escape_json(&session.id),
        roulette_protocol::PROTOCOL_VERSION,
        runtime_json(&state.runtime),
        phase_name(session.phase),
        balances,
        escape_json(session.funding_txid.as_deref().unwrap_or("")),
        funding_json(session),
        latest_result_json(state.latest_result.as_ref()),
        events_json(&state.events),
        action_hints_json(session)
    )
}

fn runtime_json(config: &RuntimeConfig) -> String {
    format!(
        "{{\"mode\":\"{}\",\"demo_simulation\":{},\"regtest_broadcast\":{},\"signet_broadcast\":{},\"real_value\":{},\"broadcast_allowed\":{{\"regtest\":{},\"signet\":{},\"mainnet\":{}}}}}",
        config.mode.label(),
        config.demo_simulation,
        config.regtest_broadcast,
        config.signet_broadcast,
        config.real_value,
        config.broadcast_allowed("regtest"),
        config.broadcast_allowed("signet"),
        config.broadcast_allowed("mainnet")
    )
}

fn latest_result_json(result: Option<&RoundResult>) -> String {
    let Some(result) = result else {
        return "null".to_string();
    };
    let class_outcomes = result
        .payout_class_outcomes
        .iter()
        .map(u8::to_string)
        .collect::<Vec<_>>()
        .join(",");
    format!(
        "{{\"round_id\":\"{}\",\"outcome\":{},\"gross_payout\":{},\"player_balance\":{},\"casino_balance\":{},\"payout_class\":{{\"index\":{},\"gross_payout\":{},\"outcomes\":[{}]}},\"proof\":{{\"player_commitment\":\"{}\",\"casino_commitment\":\"{}\",\"player_share\":{},\"casino_share\":{},\"player_preimage_len\":{},\"casino_preimage_len\":{},\"roll_formula\":\"({} + {}) mod 37 = {}\"}}}}",
        escape_json(&result.round_id),
        result.outcome,
        result.gross_payout,
        result.player_balance,
        result.casino_balance,
        result.payout_class_index,
        result.payout_class_gross_payout,
        class_outcomes,
        escape_json(&result.player_commitment_hex),
        escape_json(&result.casino_commitment_hex),
        result.player_share,
        result.casino_share,
        result.player_preimage_len,
        result.casino_preimage_len,
        result.player_share,
        result.casino_share,
        result.outcome
    )
}

fn signet_status_json(config: &SignetConfig, deposit_address: Option<&str>) -> String {
    let runtime = query_signet_runtime(config);
    let status = if !config.enabled {
        "disabled"
    } else if config.configured() {
        if runtime.connected {
            "connected"
        } else {
            "rpc_unreachable"
        }
    } else {
        "missing_rpc_config"
    };
    format!(
        "{{\"network\":\"signet\",\"enabled\":{},\"status\":\"{}\",\"configured\":{},\"read_only\":{},\"rpc_url\":\"{}\",\"wallet\":\"{}\",\"deposit_address\":\"{}\",\"rpc_user_set\":{},\"rpc_password_set\":{},\"broadcasts_allowed\":{},\"connected\":{},\"chain\":\"{}\",\"blocks\":{},\"headers\":{},\"verification_progress\":\"{}\",\"initial_block_download\":{},\"wallet_loaded\":{},\"wallet_balance_btc\":\"{}\",\"error\":\"{}\"}}",
        config.enabled,
        status,
        config.configured(),
        config.read_only,
        escape_json(config.rpc_url.as_deref().unwrap_or("")),
        escape_json(config.wallet.as_deref().unwrap_or("")),
        escape_json(deposit_address.unwrap_or("")),
        config.rpc_user.as_ref().is_some_and(|value| !value.is_empty()),
        config.rpc_password.as_ref().is_some_and(|value| !value.is_empty()),
        !config.read_only,
        runtime.connected,
        escape_json(runtime.chain.as_deref().unwrap_or("")),
        optional_u64_json(runtime.blocks),
        optional_u64_json(runtime.headers),
        escape_json(runtime.verification_progress.as_deref().unwrap_or("")),
        optional_bool_json(runtime.initial_block_download),
        optional_bool_json(runtime.wallet_loaded),
        escape_json(runtime.wallet_balance_btc.as_deref().unwrap_or("")),
        escape_json(runtime.error.as_deref().unwrap_or(""))
    )
}

fn request_signet_deposit_address(config: &SignetConfig) -> Result<String, String> {
    if !config.enabled {
        return Err("signet integration is disabled".to_string());
    }
    if !config.configured() {
        return Err("signet RPC is not configured".to_string());
    }
    let wallet = config
        .wallet
        .as_deref()
        .filter(|wallet| !wallet.is_empty())
        .ok_or("signet wallet is not configured")?;
    let url = wallet_rpc_url(config.rpc_url.as_deref().unwrap_or_default(), wallet);
    let body = bitcoin_core_rpc_call(
        &url,
        config.rpc_user.as_deref().unwrap_or_default(),
        config.rpc_password.as_deref().unwrap_or_default(),
        "getnewaddress",
        "[\"roulette-casino\",\"bech32\"]",
    )?;
    json_result_string(&body).ok_or("missing address in getnewaddress response".to_string())
}

fn query_signet_runtime(config: &SignetConfig) -> SignetRuntimeStatus {
    let mut status = SignetRuntimeStatus {
        connected: false,
        chain: None,
        blocks: None,
        headers: None,
        verification_progress: None,
        initial_block_download: None,
        wallet_loaded: None,
        wallet_balance_btc: None,
        error: None,
    };

    if !config.enabled || !config.configured() {
        return status;
    }

    let url = config.rpc_url.as_deref().unwrap_or_default();
    let user = config.rpc_user.as_deref().unwrap_or_default();
    let password = config.rpc_password.as_deref().unwrap_or_default();
    match bitcoin_core_rpc_call(url, user, password, "getblockchaininfo", "[]") {
        Ok(body) => {
            status.connected = true;
            status.chain = json_string_field(&body, "chain");
            status.blocks = json_u64_field(&body, "blocks");
            status.headers = json_u64_field(&body, "headers");
            status.verification_progress =
                json_number_field_as_string(&body, "verificationprogress");
            status.initial_block_download = json_bool_field(&body, "initialblockdownload");
        }
        Err(err) => {
            status.error = Some(err);
            return status;
        }
    }

    if let Some(wallet) = config.wallet.as_deref().filter(|wallet| !wallet.is_empty()) {
        let wallet_url = wallet_rpc_url(url, wallet);
        match bitcoin_core_rpc_call(&wallet_url, user, password, "getwalletinfo", "[]") {
            Ok(body) => {
                status.wallet_loaded = Some(true);
                status.wallet_balance_btc = json_number_field_as_string(&body, "balance");
            }
            Err(err) => {
                status.wallet_loaded = Some(false);
                status.error = Some(err);
            }
        }
    }

    status
}

fn bitcoin_core_rpc_call(
    rpc_url: &str,
    user: &str,
    password: &str,
    method: &str,
    params_json: &str,
) -> Result<String, String> {
    let endpoint = RpcEndpoint::parse(rpc_url)?;
    let body = format!(
        "{{\"jsonrpc\":\"1.0\",\"id\":\"bitcoin-roulette\",\"method\":\"{}\",\"params\":{}}}",
        escape_json(method),
        params_json
    );
    let request = build_rpc_request(&endpoint, user, password, &body);
    let mut stream = TcpStream::connect((endpoint.host.as_str(), endpoint.port))
        .map_err(|err| format!("RPC connection failed: {err}"))?;
    stream
        .set_read_timeout(Some(Duration::from_millis(250)))
        .map_err(|err| format!("RPC timeout setup failed: {err}"))?;
    stream
        .set_write_timeout(Some(Duration::from_secs(2)))
        .map_err(|err| format!("RPC timeout setup failed: {err}"))?;
    stream
        .write_all(request.as_bytes())
        .map_err(|err| format!("RPC write failed: {err}"))?;

    let mut response = String::new();
    let mut buffer = [0u8; 4096];
    let deadline = Instant::now() + Duration::from_secs(10);
    loop {
        match stream.read(&mut buffer) {
            Ok(0) => break,
            Ok(read) => {
                response.push_str(&String::from_utf8_lossy(&buffer[..read]));
                if http_response_complete(&response) {
                    break;
                }
            }
            Err(err)
                if matches!(
                    err.kind(),
                    ErrorKind::WouldBlock | ErrorKind::TimedOut | ErrorKind::Interrupted
                ) =>
            {
                if Instant::now() >= deadline {
                    if response.is_empty() {
                        return Err("RPC read timed out before any response".to_string());
                    }
                    return Err("RPC read timed out before complete response".to_string());
                }
                std::thread::sleep(Duration::from_millis(25));
            }
            Err(err) => return Err(format!("RPC read failed: {err}")),
        }
    }
    let (status_line, response_body) = split_http_response(&response)?;
    if !status_line.contains(" 200 ") {
        return Err(format!("RPC returned {status_line}"));
    }
    if response_body.contains("\"error\":") && !response_body.contains("\"error\":null") {
        return Err(format!(
            "RPC error: {}",
            compact_json_error(response_body).unwrap_or("unknown".to_string())
        ));
    }
    Ok(response_body.to_string())
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct RpcEndpoint {
    host: String,
    port: u16,
    path: String,
}

impl RpcEndpoint {
    fn parse(url: &str) -> Result<Self, String> {
        let rest = url
            .strip_prefix("http://")
            .ok_or("only http:// Bitcoin Core RPC URLs are supported")?;
        let (authority, path) = rest.split_once('/').unwrap_or((rest, ""));
        let (host, port) = authority
            .rsplit_once(':')
            .ok_or("RPC URL must include host and port")?;
        let port = port
            .parse::<u16>()
            .map_err(|_| "RPC URL port must be a number".to_string())?;
        let path = if path.is_empty() {
            "/".to_string()
        } else {
            format!("/{path}")
        };
        Ok(Self {
            host: host.to_string(),
            port,
            path,
        })
    }
}

fn wallet_rpc_url(base: &str, wallet: &str) -> String {
    let base = base.trim_end_matches('/');
    format!("{base}/wallet/{}", url_path_escape(wallet))
}

fn build_rpc_request(endpoint: &RpcEndpoint, user: &str, password: &str, body: &str) -> String {
    let auth = base64_encode(format!("{user}:{password}").as_bytes());
    format!(
        "POST {} HTTP/1.1\r\nHost: {}:{}\r\nAuthorization: Basic {}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        endpoint.path,
        endpoint.host,
        endpoint.port,
        auth,
        body.len(),
        body
    )
}

fn split_http_response(response: &str) -> Result<(&str, &str), String> {
    let status_line = response
        .lines()
        .next()
        .ok_or("empty RPC response".to_string())?;
    let (_, body) = response
        .split_once("\r\n\r\n")
        .ok_or("malformed RPC response".to_string())?;
    Ok((status_line, body))
}

fn http_response_complete(response: &str) -> bool {
    let Some((headers, body)) = response.split_once("\r\n\r\n") else {
        return false;
    };
    let Some(content_length) = headers.lines().find_map(|line| {
        let (name, value) = line.split_once(':')?;
        if name.eq_ignore_ascii_case("content-length") {
            value.trim().parse::<usize>().ok()
        } else {
            None
        }
    }) else {
        return false;
    };
    body.len() >= content_length
}

fn compact_json_error(body: &str) -> Option<String> {
    json_string_field(body, "message").or_else(|| json_number_field_as_string(body, "code"))
}

fn json_result_string(body: &str) -> Option<String> {
    json_string_field(body, "result")
}

fn optional_u64_json(value: Option<u64>) -> String {
    value
        .map(|value| value.to_string())
        .unwrap_or_else(|| "null".to_string())
}

fn optional_bool_json(value: Option<bool>) -> String {
    value
        .map(|value| value.to_string())
        .unwrap_or_else(|| "null".to_string())
}

fn json_string_field(body: &str, key: &str) -> Option<String> {
    let marker = format!("\"{key}\":\"");
    let start = body.find(&marker)? + marker.len();
    let rest = &body[start..];
    let end = rest.find('"')?;
    Some(rest[..end].to_string())
}

fn json_u64_field(body: &str, key: &str) -> Option<u64> {
    json_number_field_as_string(body, key)?.parse().ok()
}

fn json_bool_field(body: &str, key: &str) -> Option<bool> {
    let marker = format!("\"{key}\":");
    let start = body.find(&marker)? + marker.len();
    let rest = &body[start..];
    if rest.starts_with("true") {
        Some(true)
    } else if rest.starts_with("false") {
        Some(false)
    } else {
        None
    }
}

fn json_number_field_as_string(body: &str, key: &str) -> Option<String> {
    let marker = format!("\"{key}\":");
    let start = body.find(&marker)? + marker.len();
    let rest = body[start..].trim_start();
    let end = rest
        .find(|ch: char| !(ch.is_ascii_digit() || ch == '.' || ch == '-'))
        .unwrap_or(rest.len());
    if end == 0 {
        None
    } else {
        Some(rest[..end].to_string())
    }
}

fn url_path_escape(input: &str) -> String {
    input
        .bytes()
        .flat_map(|byte| match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' => {
                vec![byte as char]
            }
            byte => format!("%{byte:02X}").chars().collect::<Vec<_>>(),
        })
        .collect()
}

fn base64_encode(bytes: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::new();
    for chunk in bytes.chunks(3) {
        let b0 = chunk[0];
        let b1 = *chunk.get(1).unwrap_or(&0);
        let b2 = *chunk.get(2).unwrap_or(&0);
        out.push(TABLE[(b0 >> 2) as usize] as char);
        out.push(TABLE[(((b0 & 0b0000_0011) << 4) | (b1 >> 4)) as usize] as char);
        if chunk.len() > 1 {
            out.push(TABLE[(((b1 & 0b0000_1111) << 2) | (b2 >> 6)) as usize] as char);
        } else {
            out.push('=');
        }
        if chunk.len() > 2 {
            out.push(TABLE[(b2 & 0b0011_1111) as usize] as char);
        } else {
            out.push('=');
        }
    }
    out
}

fn env_bool(key: &str) -> bool {
    matches!(
        env::var(key).ok().as_deref(),
        Some("1")
            | Some("true")
            | Some("TRUE")
            | Some("yes")
            | Some("YES")
            | Some("on")
            | Some("ON")
    )
}

fn events_json(events: &[ProtocolEvent]) -> String {
    events
        .iter()
        .map(|event| {
            format!(
                "{{\"id\":{},\"actor\":\"{}\",\"action\":\"{}\",\"detail\":\"{}\"}}",
                event.id,
                escape_json(&event.actor),
                escape_json(&event.action),
                escape_json(&event.detail)
            )
        })
        .collect::<Vec<_>>()
        .join(",")
}

fn funding_json(session: &ChannelSession) -> String {
    let Some(funding) = session.funding.as_ref() else {
        return "null".to_string();
    };
    format!(
        "{{\"player_contribution\":{},\"casino_contribution\":{},\"player_fee_reserve\":{},\"casino_fee_reserve\":{},\"player_funding_key\":\"{}\",\"casino_funding_key\":\"{}\",\"player_input_total\":{},\"casino_input_total\":{},\"player_input_count\":{},\"casino_input_count\":{},\"funding_output_value\":{}}}",
        funding.terms.player_contribution,
        funding.terms.casino_contribution,
        funding.terms.player_fee_reserve,
        funding.terms.casino_fee_reserve,
        escape_json(&funding.player_funding_key),
        escape_json(&funding.casino_funding_key),
        funding.player_inputs.iter().map(|input| input.amount).sum::<Sats>(),
        funding.casino_inputs.iter().map(|input| input.amount).sum::<Sats>(),
        funding.player_inputs.len(),
        funding.casino_inputs.len(),
        funding.terms.player_contribution + funding.terms.casino_contribution
    )
}

fn action_hints_json(session: &ChannelSession) -> String {
    session
        .action_hints()
        .iter()
        .map(|hint| {
            format!(
                "{{\"code\":\"{}\",\"label\":\"{}\"}}",
                escape_json(&hint.code),
                escape_json(&hint.label)
            )
        })
        .collect::<Vec<_>>()
        .join(",")
}

fn phase_name(phase: ChannelPhase) -> &'static str {
    match phase {
        ChannelPhase::Created => "created",
        ChannelPhase::FundingProposed => "funding_proposed",
        ChannelPhase::JointlyFunded => "jointly_funded",
        ChannelPhase::Confirmed => "confirmed",
        ChannelPhase::Open => "open",
        ChannelPhase::RoundProposed => "round_proposed",
        ChannelPhase::RoundSigned => "round_signed",
        ChannelPhase::RoundRevealed => "round_revealed",
        ChannelPhase::Settled => "settled",
        ChannelPhase::Disputed => "disputed",
        ChannelPhase::Closed => "closed",
    }
}

fn get_sats(
    params: &BTreeMap<String, String>,
    key: &str,
    default: Sats,
) -> Result<Sats, Box<dyn std::error::Error>> {
    Ok(params
        .get(key)
        .map(|value| value.parse::<Sats>())
        .transpose()?
        .unwrap_or(default))
}

fn commitment_param(
    params: &BTreeMap<String, String>,
    key: &str,
) -> Result<Commitment, Box<dyn std::error::Error>> {
    let value = params.get(key).ok_or("missing player commitment")?;
    let bytes = decode_hex(value)?;
    let commitment: [u8; 32] = bytes
        .try_into()
        .map_err(|_| "player commitment must be exactly 32 bytes")?;
    Ok(Commitment(commitment))
}

fn preimage_param(
    params: &BTreeMap<String, String>,
    key: &str,
) -> Result<Preimage, Box<dyn std::error::Error>> {
    let value = params.get(key).ok_or("missing player preimage")?;
    Ok(Preimage::from_bytes(decode_hex(value)?))
}

fn split_target(target: &str) -> (&str, &str) {
    target
        .split_once('?')
        .map_or((target, ""), |(path, query)| (path, query))
}

fn parse_query(query: &str) -> BTreeMap<String, String> {
    query
        .split('&')
        .filter(|pair| !pair.is_empty())
        .filter_map(|pair| {
            let (key, value) = pair.split_once('=').unwrap_or((pair, ""));
            Some((percent_decode(key)?, percent_decode(value)?))
        })
        .collect()
}

fn percent_decode(input: &str) -> Option<String> {
    let bytes = input.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        match bytes[index] {
            b'+' => {
                out.push(b' ');
                index += 1;
            }
            b'%' if index + 2 < bytes.len() => {
                let hi = from_hex(bytes[index + 1])?;
                let lo = from_hex(bytes[index + 2])?;
                out.push((hi << 4) | lo);
                index += 3;
            }
            byte => {
                out.push(byte);
                index += 1;
            }
        }
    }
    String::from_utf8(out).ok()
}

fn from_hex(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}

fn response(status: u16, content_type: &str, body: &str) -> String {
    let reason = match status {
        200 => "OK",
        400 => "Bad Request",
        404 => "Not Found",
        405 => "Method Not Allowed",
        _ => "Internal Server Error",
    };
    format!(
        "HTTP/1.1 {status} {reason}\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    )
}

fn json_error(message: &str) -> String {
    format!("{{\"error\":\"{}\"}}", escape_json(message))
}

fn escape_json(input: &str) -> String {
    input
        .chars()
        .flat_map(|ch| match ch {
            '"' => "\\\"".chars().collect::<Vec<_>>(),
            '\\' => "\\\\".chars().collect::<Vec<_>>(),
            '\n' => "\\n".chars().collect::<Vec<_>>(),
            '\r' => "\\r".chars().collect::<Vec<_>>(),
            '\t' => "\\t".chars().collect::<Vec<_>>(),
            ch => vec![ch],
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const PLAYER_PREIMAGE_HEX: &str = "07070707070707070707070707070707070707070707";
    const PLAYER_COMMITMENT_HEX: &str =
        "8925c25250266425c07c5fa4c3ac10ac189a63a2c8e7e48423124b0348da727d";

    #[test]
    fn staged_route_flow_settles_without_server_held_player_preimage() {
        let state = Arc::new(Mutex::new(ServerState::new()));

        let proposed = route(
            "GET /api/round/propose?red_stake=1000&straight_17_stake=500&player_bond=2000&casino_bond=2000 HTTP/1.1",
            &state,
        );
        assert!(proposed.contains("\"status\":\"round_proposed\""));
        assert!(proposed.contains("\"player_required\":3500"));
        assert!(proposed.contains("\"casino_required\":18500"));
        assert!(proposed.contains("\"player_margin\":95500"));
        assert!(proposed.contains("\"casino_margin\":130500"));
        assert!(proposed.contains("\"settlement_transaction_count\":6"));

        let committed = route(
            &format!(
                "GET /api/round/player-commit?player_commitment={PLAYER_COMMITMENT_HEX} HTTP/1.1"
            ),
            &state,
        );
        assert!(committed.contains("\"phase\":\"round_signed\""));
        assert!(committed.contains(PLAYER_COMMITMENT_HEX));

        let revealed = route(
            &format!("GET /api/round/player-reveal?player_preimage={PLAYER_PREIMAGE_HEX} HTTP/1.1"),
            &state,
        );
        assert!(revealed.contains("\"phase\":\"round_revealed\""));
        assert!(revealed.contains("\"player_preimage_len\":22"));

        let settled = route("GET /api/round/casino-reveal HTTP/1.1", &state);
        assert!(settled.contains("\"phase\":\"settled\""));
        assert!(settled.contains("\"outcome\":"));
        assert!(settled.contains("\"gross_payout\":"));
        assert!(settled.contains("\"player_balance\":"));
        assert!(settled.contains("\"casino_balance\":"));
        assert!(settled.contains("\"casino_preimage_len\":"));
    }

    #[test]
    fn idempotency_key_replays_cached_state_changing_response() {
        let state = Arc::new(Mutex::new(ServerState::new()));

        let first = route(
            "GET /api/round/propose?red_stake=1000&straight_17_stake=500&idempotency_key=round-1 HTTP/1.1",
            &state,
        );
        let second = route(
            "GET /api/round/propose?red_stake=1000&straight_17_stake=500&idempotency_key=round-1 HTTP/1.1",
            &state,
        );

        assert_eq!(first, second);
        let session = route("GET /api/session HTTP/1.1", &state);
        assert_eq!(session.matches("\"action\":\"round_proposed\"").count(), 1);
    }

    #[test]
    fn idempotency_keys_are_scoped_per_endpoint() {
        let state = Arc::new(Mutex::new(ServerState::new()));

        let proposed = route(
            "GET /api/round/propose?red_stake=1000&straight_17_stake=500&idempotency_key=same-key HTTP/1.1",
            &state,
        );
        assert!(proposed.contains("\"status\":\"round_proposed\""));

        let committed = route(
            &format!(
                "GET /api/round/player-commit?player_commitment={PLAYER_COMMITMENT_HEX}&idempotency_key=same-key HTTP/1.1"
            ),
            &state,
        );
        assert!(committed.contains("\"phase\":\"round_signed\""));
    }

    #[test]
    fn preview_accepts_encoded_table_bets() {
        let state = Arc::new(Mutex::new(ServerState::new()));
        let response = route(
            "GET /api/preview?bets=straight%3A17%3A500%3Bred%3A1000%3Bdozen%3A2%3A250%3Bcolumn%3A3%3A250&player_bond=2000&casino_bond=2000 HTTP/1.1",
            &state,
        );

        assert!(response.contains("\"stake\":2000"));
        assert!(response.contains("\"max_gross_payout\":18750"));
        assert!(response.contains("\"casino_liability\":16750"));
        assert!(response.contains("\"player_required\":4000"));
        assert!(response.contains("\"casino_required\":18750"));
    }

    #[test]
    fn encoded_table_bets_reject_unknown_bet_kind() {
        let state = Arc::new(Mutex::new(ServerState::new()));
        let response = route("GET /api/preview?bets=snake%3A1000 HTTP/1.1", &state);

        assert!(response.starts_with("HTTP/1.1 400 Bad Request"));
        assert!(response.contains("invalid bet entry"));
    }

    #[test]
    fn player_reveal_requires_preimage_parameter() {
        let state = Arc::new(Mutex::new(ServerState::new()));
        route(
            "GET /api/round/propose?red_stake=1000&straight_17_stake=500 HTTP/1.1",
            &state,
        );
        route(
            &format!(
                "GET /api/round/player-commit?player_commitment={PLAYER_COMMITMENT_HEX} HTTP/1.1"
            ),
            &state,
        );

        let response = route("GET /api/round/player-reveal HTTP/1.1", &state);
        assert!(response.starts_with("HTTP/1.1 400 Bad Request"));
        assert!(response.contains("missing player preimage"));
    }

    #[test]
    fn legacy_demo_settle_route_is_removed() {
        let state = Arc::new(Mutex::new(ServerState::new()));
        let response = route("GET /api/demo-settle HTTP/1.1", &state);

        assert!(response.starts_with("HTTP/1.1 404 Not Found"));
    }

    #[test]
    fn dispute_route_requires_active_round() {
        let state = Arc::new(Mutex::new(ServerState::new()));
        let response = route("GET /api/dispute HTTP/1.1", &state);

        assert!(response.starts_with("HTTP/1.1 400 Bad Request"));
        assert!(response.contains("no active round dispute inventory"));
    }

    #[test]
    fn dispute_route_describes_unilateral_paths() {
        let state = Arc::new(Mutex::new(ServerState::new()));
        route(
            "GET /api/round/propose?red_stake=1000&straight_17_stake=500&player_bond=2000&casino_bond=2000 HTTP/1.1",
            &state,
        );
        let response = route("GET /api/dispute HTTP/1.1", &state);

        assert!(response.contains("\"commitment_template\":\"txA_N\""));
        assert!(response.contains("\"reveal_transaction\":\"A_reveal_tx\""));
        assert!(response.contains("\"commitment_template\":\"txB_N\""));
        assert!(response.contains("\"reveal_transaction\":\"B_reveal_tx\""));
        assert!(response.contains("\"revoked_state_punishments\""));
    }

    #[test]
    fn session_route_exposes_phase_action_hints() {
        let state = Arc::new(Mutex::new(ServerState::new()));

        let open = route("GET /api/session HTTP/1.1", &state);
        assert!(open.contains("\"code\":\"propose_round\""));

        route(
            "GET /api/round/propose?red_stake=1000&straight_17_stake=500&player_bond=2000&casino_bond=2000 HTTP/1.1",
            &state,
        );
        let proposed = route("GET /api/session HTTP/1.1", &state);
        assert!(proposed.contains("\"code\":\"player_commit\""));
        assert!(proposed.contains("\"code\":\"inspect_dispute\""));

        route(
            &format!(
                "GET /api/round/player-commit?player_commitment={PLAYER_COMMITMENT_HEX} HTTP/1.1"
            ),
            &state,
        );
        let signed = route("GET /api/session HTTP/1.1", &state);
        assert!(signed.contains("\"code\":\"player_reveal\""));

        route(
            &format!("GET /api/round/player-reveal?player_preimage={PLAYER_PREIMAGE_HEX} HTTP/1.1"),
            &state,
        );
        let revealed = route("GET /api/session HTTP/1.1", &state);
        assert!(revealed.contains("\"code\":\"casino_reveal\""));
    }

    #[test]
    fn session_route_exposes_joint_funding_details() {
        let state = Arc::new(Mutex::new(ServerState::new()));
        let response = route("GET /api/session HTTP/1.1", &state);

        assert!(response.contains("\"funding\":{"));
        assert!(response.contains("\"player_contribution\":100000"));
        assert!(response.contains("\"casino_contribution\":150000"));
        assert!(response.contains("\"player_fee_reserve\":1000"));
        assert!(response.contains("\"casino_fee_reserve\":1000"));
        assert!(response.contains("\"player_input_count\":1"));
        assert!(response.contains("\"casino_input_count\":1"));
        assert!(response.contains("\"funding_output_value\":250000"));
        assert!(response.contains("\"player_balance\":99000"));
        assert!(response.contains("\"casino_balance\":149000"));
        assert!(response.contains("demo-player-2of2-key"));
        assert!(response.contains("demo-casino-2of2-key"));
    }

    #[test]
    fn session_route_exposes_protocol_event_log() {
        let state = Arc::new(Mutex::new(ServerState::new()));
        let open = route("GET /api/session HTTP/1.1", &state);
        assert!(open.contains("\"events\":["));
        assert!(open.contains("\"action\":\"funding_proposed\""));
        assert!(open.contains("\"action\":\"joint_funding_confirmed\""));
        assert!(open.contains("\"action\":\"channel_opened\""));

        route(
            "GET /api/round/propose?red_stake=1000&straight_17_stake=500&player_bond=2000&casino_bond=2000 HTTP/1.1",
            &state,
        );
        route(
            &format!(
                "GET /api/round/player-commit?player_commitment={PLAYER_COMMITMENT_HEX} HTTP/1.1"
            ),
            &state,
        );
        route(
            &format!("GET /api/round/player-reveal?player_preimage={PLAYER_PREIMAGE_HEX} HTTP/1.1"),
            &state,
        );
        route("GET /api/round/casino-reveal HTTP/1.1", &state);
        let settled = route("GET /api/session HTTP/1.1", &state);

        assert!(settled.contains("\"action\":\"round_proposed\""));
        assert!(settled.contains("\"action\":\"player_commit\""));
        assert!(settled.contains("\"action\":\"player_reveal\""));
        assert!(settled.contains("\"action\":\"casino_reveal\""));
        assert!(settled.contains("Casino revealed its preimage, roll "));
        assert!(settled.contains(" paid "));
        assert!(settled.contains(" sats gross"));
    }

    #[test]
    fn session_route_exposes_latest_settlement_result() {
        let state = Arc::new(Mutex::new(ServerState::new()));
        let open = route("GET /api/session HTTP/1.1", &state);
        assert!(open.contains("\"latest_result\":null"));

        route(
            "GET /api/round/propose?red_stake=1000&straight_17_stake=500&player_bond=2000&casino_bond=2000 HTTP/1.1",
            &state,
        );
        route(
            &format!(
                "GET /api/round/player-commit?player_commitment={PLAYER_COMMITMENT_HEX} HTTP/1.1"
            ),
            &state,
        );
        route(
            &format!("GET /api/round/player-reveal?player_preimage={PLAYER_PREIMAGE_HEX} HTTP/1.1"),
            &state,
        );
        route("GET /api/round/casino-reveal HTTP/1.1", &state);
        let settled = route("GET /api/session HTTP/1.1", &state);

        assert!(settled.contains("\"latest_result\":{"));
        assert!(settled.contains("\"round_id\":\"demo-session-round-1\""));
        assert!(settled.contains("\"outcome\":"));
        assert!(settled.contains("\"gross_payout\":"));
        assert!(settled.contains("\"player_balance\":"));
        assert!(settled.contains("\"casino_balance\":"));
        assert!(settled.contains("\"payout_class\":{"));
        assert!(settled.contains("\"index\":"));
        assert!(settled.contains("\"outcomes\":["));
        assert!(settled.contains("\"proof\":{"));
        assert!(settled.contains("\"player_commitment\""));
        assert!(settled.contains("\"casino_commitment\""));
        assert!(settled.contains("\"player_share\":10"));
        assert!(settled.contains("\"player_preimage_len\":22"));
        assert!(settled.contains("\"casino_share\":"));
        assert!(settled.contains("\"casino_preimage_len\":"));
        assert!(settled.contains("\"roll_formula\":\"(10 + "));
        assert!(settled.contains(") mod 37 = "));
    }

    #[test]
    fn signet_status_reports_disabled_and_read_only_defaults() {
        let config = SignetConfig {
            enabled: false,
            rpc_url: None,
            rpc_user: None,
            rpc_password: None,
            wallet: None,
            read_only: true,
        };
        let response = signet_status_json(&config, None);

        assert!(response.contains("\"network\":\"signet\""));
        assert!(response.contains("\"enabled\":false"));
        assert!(response.contains("\"status\":\"disabled\""));
        assert!(response.contains("\"configured\":false"));
        assert!(response.contains("\"read_only\":true"));
        assert!(response.contains("\"broadcasts_allowed\":false"));
    }

    #[test]
    fn signet_status_reports_configured_rpc_without_leaking_password() {
        let config = SignetConfig {
            enabled: true,
            rpc_url: Some("http://127.0.0.1:38332".to_string()),
            rpc_user: Some("casino".to_string()),
            rpc_password: Some("secret".to_string()),
            wallet: Some("roulette-casino".to_string()),
            read_only: true,
        };
        let response = signet_status_json(&config, Some("tb1qexample"));

        assert!(response.contains("\"configured\":true"));
        assert!(response.contains("\"deposit_address\":\"tb1qexample\""));
        assert!(response.contains("\"rpc_url\":\"http://127.0.0.1:38332\""));
        assert!(response.contains("\"wallet\":\"roulette-casino\""));
        assert!(response.contains("\"rpc_user_set\":true"));
        assert!(response.contains("\"rpc_password_set\":true"));
        assert!(!response.contains("secret"));
    }

    #[test]
    fn runtime_mode_separates_demo_and_broadcast_gates() {
        let demo = RuntimeConfig {
            mode: RuntimeMode::Demo,
            demo_simulation: true,
            regtest_broadcast: false,
            signet_broadcast: false,
            real_value: false,
        };
        assert!(demo.demo_simulation);
        assert!(!demo.broadcast_allowed("regtest"));
        assert!(!demo.broadcast_allowed("signet"));
        assert!(!demo.broadcast_allowed("mainnet"));

        let signet = RuntimeConfig {
            mode: RuntimeMode::Signet,
            demo_simulation: false,
            regtest_broadcast: true,
            signet_broadcast: true,
            real_value: true,
        };
        assert!(signet.broadcast_allowed("signet"));
        assert!(!signet.broadcast_allowed("regtest"));
        assert!(!signet.broadcast_allowed("mainnet"));
    }

    #[test]
    fn session_route_exposes_runtime_mode_and_feature_gates() {
        let state = Arc::new(Mutex::new(ServerState::new()));
        let response = route("GET /api/session HTTP/1.1", &state);

        assert!(response.contains("\"runtime\":{"));
        assert!(response.contains("\"mode\":\"demo\""));
        assert!(response.contains("\"demo_simulation\":true"));
        assert!(response.contains("\"signet_broadcast\":false"));
        assert!(response.contains("\"mainnet\":false"));
    }

    #[test]
    fn rpc_request_uses_basic_auth_and_wallet_path() {
        let endpoint = RpcEndpoint::parse("http://127.0.0.1:38332/wallet/roulette").unwrap();
        let request = build_rpc_request(
            &endpoint,
            "casino",
            "secret",
            "{\"method\":\"getblockchaininfo\"}",
        );

        assert!(request.starts_with("POST /wallet/roulette HTTP/1.1"));
        assert!(request.contains("Host: 127.0.0.1:38332"));
        assert!(request.contains("Authorization: Basic Y2FzaW5vOnNlY3JldA=="));
        assert!(request.contains("Content-Type: application/json"));
    }

    #[test]
    fn rpc_response_parsers_extract_blockchain_and_wallet_status() {
        let blockchain = "{\"result\":{\"chain\":\"signet\",\"blocks\":222,\"headers\":333,\"verificationprogress\":0.9875,\"initialblockdownload\":false},\"error\":null}";
        let wallet =
            "{\"result\":{\"walletname\":\"roulette-casino\",\"balance\":0.0125},\"error\":null}";

        assert_eq!(
            json_string_field(blockchain, "chain").as_deref(),
            Some("signet")
        );
        assert_eq!(json_u64_field(blockchain, "blocks"), Some(222));
        assert_eq!(json_u64_field(blockchain, "headers"), Some(333));
        assert_eq!(
            json_number_field_as_string(blockchain, "verificationprogress").as_deref(),
            Some("0.9875")
        );
        assert_eq!(
            json_bool_field(blockchain, "initialblockdownload"),
            Some(false)
        );
        assert_eq!(
            json_number_field_as_string(wallet, "balance").as_deref(),
            Some("0.0125")
        );
    }

    #[test]
    fn split_http_response_accepts_complete_rpc_response() {
        let response = "HTTP/1.1 200 OK\r\nContent-Length: 45\r\n\r\n{\"result\":\"tb1qabc\",\"error\":null,\"id\":\"addr\"}";
        let (status, body) = split_http_response(response).unwrap();

        assert_eq!(status, "HTTP/1.1 200 OK");
        assert_eq!(json_result_string(body).as_deref(), Some("tb1qabc"));
    }

    #[test]
    fn http_response_complete_waits_for_declared_body_length() {
        let partial = "HTTP/1.1 200 OK\r\nContent-Length: 45\r\n\r\n{\"result\":\"tb1qabc\"";
        let complete = "HTTP/1.1 200 OK\r\nContent-Length: 45\r\n\r\n{\"result\":\"tb1qabc\",\"error\":null,\"id\":\"addr\"}";

        assert!(!http_response_complete(partial));
        assert!(http_response_complete(complete));
    }

    #[test]
    fn signet_deposit_address_requires_enabled_configured_wallet() {
        let disabled = SignetConfig {
            enabled: false,
            rpc_url: None,
            rpc_user: None,
            rpc_password: None,
            wallet: None,
            read_only: true,
        };
        assert!(request_signet_deposit_address(&disabled)
            .unwrap_err()
            .contains("disabled"));

        let missing_wallet = SignetConfig {
            enabled: true,
            rpc_url: Some("http://127.0.0.1:38332".to_string()),
            rpc_user: Some("casino".to_string()),
            rpc_password: Some("secret".to_string()),
            wallet: None,
            read_only: true,
        };
        assert!(request_signet_deposit_address(&missing_wallet)
            .unwrap_err()
            .contains("wallet"));
    }

    #[test]
    fn json_result_string_extracts_rpc_string_results() {
        let body = "{\"result\":\"tb1qabc\",\"error\":null,\"id\":\"addr\"}";
        assert_eq!(json_result_string(body).as_deref(), Some("tb1qabc"));
    }

    fn route(request_line: &str, state: &Arc<Mutex<ServerState>>) -> String {
        route_request(request_line, Arc::clone(state))
    }
}
