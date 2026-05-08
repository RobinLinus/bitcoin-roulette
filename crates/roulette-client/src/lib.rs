pub fn index_html() -> String {
    format!(
        r##"<!doctype html>
<html lang="en">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1">
  <title>Bitcoin Roulette Casino</title>
  <style>{}</style>
</head>
<body>
  <header class="casino-topbar">
    <div>
      <h1>Bitcoin Roulette</h1>
      <p>Place chips, press Play, and get paid automatically.</p>
    </div>
    <nav class="top-actions" aria-label="Casino navigation">
      <div class="balance-pill" id="session">Loading balance...</div>
    </nav>
  </header>
  <main class="grid">
    <section class="panel play-panel">
      <div class="table-head">
        <div>
          <h2>Roulette</h2>
          <p class="status">Choose a chip, tap the table, then Play.</p>
        </div>
        <div class="roll-pill" id="rollPill">No roll yet</div>
      </div>
      <div class="quick-stats" aria-label="Round summary">
        <div><span>Playable balance</span><strong id="playerBalance">--</strong></div>
        <div><span>Total bet</span><strong id="totalBetStat">0 sats</strong></div>
        <div><span>Last result</span><strong id="lastResultStat">None</strong></div>
      </div>
      <div class="recent-rolls" id="recentRolls" aria-label="Recent rolls"></div>
      <div class="chip-rack" id="chipRack" aria-label="Chip rack"></div>
      <div class="table-shell">
        <div class="roulette-board" id="rouletteBoard" aria-label="European roulette betting table"></div>
      </div>
      <div class="bet-toolbar">
        <button class="icon-button secondary" id="undoBet" title="Undo last chip" aria-label="Undo last chip">Undo</button>
        <button class="icon-button secondary" id="clearBets" title="Clear bets" aria-label="Clear bets">Clear</button>
        <button class="secondary" id="repeatBets">Repeat</button>
        <button class="secondary" id="doubleBets">Double</button>
        <div class="bet-total" id="betTotal">Stake 0 sats</div>
      </div>
      <h2 class="spaced">Bet Slip</h2>
      <div class="bet-slip" id="betSlip"></div>
      <p class="status" id="betStatus"></p>
      <details class="advanced developer-only">
        <summary>Table limits and test settings</summary>
        <label>Player bond sats <input id="playerBond" type="number" min="0" step="1" value="2000"></label>
        <label>Casino bond sats <input id="casinoBond" type="number" min="0" step="1" value="2000"></label>
        <label>Last player randomness share <input id="share" type="text" value="not rolled yet" readonly></label>
      </details>
      <div class="play-actions">
        <button class="play-button" id="playRound">Play</button>
        <div class="play-status" id="playStatus">Ready</div>
      </div>
      <div class="actions developer-only">
        <button class="secondary" id="preview">Refresh odds</button>
      </div>
      <details class="advanced developer-only">
        <summary>Advanced round controls</summary>
        <div class="actions">
        <button class="secondary" id="propose">Propose round</button>
        <button class="secondary" id="commit">Player commit</button>
        <button class="secondary" id="reveal">Player reveal</button>
        <button class="secondary" id="casinoReveal">Casino reveal</button>
        <button class="secondary" id="dispute">Inspect recovery path</button>
        </div>
      </details>
      <p class="commitment" id="commitment"></p>
      <p class="status" id="flow"></p>
      <p class="status" id="secretStatus"></p>
      <div class="developer-only">
        <h2 class="spaced">Round Timeline</h2>
        <ol class="timeline" id="timeline"></ol>
        <h2 class="spaced">Round Status</h2>
        <ul class="hints" id="actionHints"></ul>
      </div>
    </section>
    <section class="panel side-panel">
      <h2>Results</h2>
      <div class="metrics compact" id="latestResult"></div>
      <p class="status" id="resultStatus"></p>
      <details class="drawer">
        <summary>Proof & recovery</summary>
        <p class="status">Everything here is optional during normal play.</p>
        <details id="fairness" class="nested-drawer">
          <summary>Fairness proof</summary>
          <div class="metrics compact" id="settlementProof"></div>
          <p class="commitment" id="proofStatus"></p>
          <div class="metrics compact" id="winningClass"></div>
          <p class="status" id="classStatus"></p>
        </details>
        <details id="recovery" class="nested-drawer">
          <summary>Recovery</summary>
          <p class="status">Only needed if the casino stops responding.</p>
          <table>
            <thead><tr><th>Branch</th><th>Commitment</th><th>Timeout winners</th></tr></thead>
            <tbody id="disputes"></tbody>
          </table>
          <p class="status" id="disputeNotes"></p>
        </details>
        <details id="cashier" class="nested-drawer">
          <summary>Cashier details</summary>
          <div class="metrics compact" id="funding"></div>
          <p class="status" id="fundingStatus"></p>
          <p class="commitment technical-copy" id="fundingKeys"></p>
        </details>
        <details class="nested-drawer">
          <summary>Testnet connection</summary>
          <div class="metrics compact" id="signet"></div>
          <p class="status" id="signetStatus"></p>
          <div class="actions">
            <button class="secondary" id="signetAddress">Create signet address</button>
          </div>
          <p class="commitment" id="signetAddressStatus"></p>
        </details>
        <details class="nested-drawer">
          <summary>Developer details</summary>
          <h2>Round Accounting</h2>
          <div class="metrics" id="metrics"></div>
          <h2 class="spaced">Solvency Check</h2>
          <div class="metrics compact" id="solvency"></div>
          <p class="status" id="solvencyStatus"></p>
          <h2 class="spaced">Payout Table</h2>
          <table>
            <thead><tr><th>Outcome</th><th>Gross payout</th></tr></thead>
            <tbody id="payouts"></tbody>
          </table>
          <h2 class="spaced">Enforcement Inventory</h2>
          <div class="metrics" id="enforcement"></div>
          <table>
            <thead><tr><th>Settlement class</th><th>Gross payout</th><th>Outcomes</th><th>Script</th></tr></thead>
            <tbody id="settlementLeaves"></tbody>
          </table>
          <table>
            <thead><tr><th>Timeout path</th><th>Winner</th><th>Delay</th></tr></thead>
            <tbody id="timeouts"></tbody>
          </table>
          <p class="status" id="invariants"></p>
          <h2 class="spaced">Transcript</h2>
          <ol class="events" id="events"></ol>
        </details>
      </details>
    </section>
  </main>
  <script>{}</script>
</body>
</html>
"##,
        stylesheet(),
        client_script()
    )
}

pub fn stylesheet() -> &'static str {
    r#"
    :root {
      color-scheme: light;
      --ink: #171717;
      --muted: #60646c;
      --line: #d8d5ce;
      --paper: #f7f5ef;
      --panel: #ffffff;
      --red: #b3261e;
      --green: #167348;
      --gold: #9b6a00;
      --blue: #1f5b8f;
    }
    * { box-sizing: border-box; }
    body {
      margin: 0;
      font-family: ui-sans-serif, system-ui, -apple-system, BlinkMacSystemFont, "Segoe UI", sans-serif;
      color: var(--ink);
      background: var(--paper);
    }
    header, main { max-width: 1180px; margin: 0 auto; padding: 24px; }
    header {
      display: flex;
      justify-content: space-between;
      gap: 16px;
      align-items: end;
      border-bottom: 1px solid var(--line);
    }
    .casino-topbar p { margin: 6px 0 0; }
    .top-actions {
      display: flex;
      align-items: center;
      justify-content: flex-end;
      gap: 10px;
      flex-wrap: wrap;
    }
    .top-actions a, .balance-pill {
      border: 1px solid var(--line);
      border-radius: 999px;
      padding: 8px 11px;
      background: #fbfaf7;
      color: var(--ink);
      text-decoration: none;
      font-size: 13px;
      font-weight: 750;
      white-space: nowrap;
    }
    .balance-pill {
      background: var(--green);
      border-color: var(--green);
      color: white;
    }
    h1 { margin: 0; font-size: 28px; letter-spacing: 0; }
    h2 { margin: 0 0 12px; font-size: 17px; }
    h2.spaced { margin-top: 18px; }
    p { color: var(--muted); line-height: 1.45; }
    .grid {
      display: grid;
      grid-template-columns: minmax(520px, 1fr) minmax(320px, 430px);
      gap: 18px;
      align-items: start;
    }
    .panel {
      background: var(--panel);
      border: 1px solid var(--line);
      border-radius: 8px;
      padding: 16px;
    }
    .play-panel { overflow: hidden; }
    .table-head {
      display: flex;
      align-items: start;
      justify-content: space-between;
      gap: 12px;
      margin-bottom: 12px;
    }
    .table-head p { margin: 4px 0 0; }
    .roll-pill {
      min-width: 112px;
      border: 1px solid var(--line);
      border-radius: 8px;
      padding: 9px 10px;
      text-align: center;
      color: var(--ink);
      background: #fbfaf7;
      font-weight: 700;
      font-size: 13px;
    }
    .quick-stats {
      display: grid;
      grid-template-columns: repeat(3, minmax(0, 1fr));
      gap: 10px;
      margin-bottom: 12px;
    }
    .quick-stats div {
      border: 1px solid var(--line);
      border-radius: 8px;
      background: #fbfaf7;
      padding: 10px 12px;
      min-height: 62px;
    }
    .quick-stats span {
      display: block;
      color: var(--muted);
      font-size: 12px;
      margin-bottom: 5px;
    }
    .quick-stats strong {
      font-size: 17px;
      overflow-wrap: anywhere;
    }
    .recent-rolls {
      min-height: 34px;
      display: flex;
      align-items: center;
      gap: 7px;
      flex-wrap: wrap;
      margin: 0 0 12px;
    }
    .recent-roll {
      width: 30px;
      height: 30px;
      border-radius: 999px;
      display: grid;
      place-items: center;
      color: white;
      font-size: 12px;
      font-weight: 850;
      background: #171717;
      border: 2px solid #ffffff;
      outline: 1px solid var(--line);
    }
    .recent-roll.red { background: var(--red); }
    .recent-roll.green { background: var(--green); }
    .chip-rack {
      display: flex;
      gap: 10px;
      flex-wrap: wrap;
      margin-bottom: 14px;
    }
    .chip {
      width: 46px;
      height: 46px;
      border-radius: 999px;
      border: 3px solid #ffffff;
      outline: 1px solid var(--line);
      color: white;
      display: grid;
      place-items: center;
      padding: 0;
      font-size: 12px;
      font-weight: 800;
      background: var(--blue);
      box-shadow: 0 2px 0 rgba(0,0,0,0.16);
    }
    .chip.active {
      outline: 3px solid var(--gold);
      transform: translateY(-1px);
    }
    .chip[data-value="100"] { background: #1f5b8f; }
    .chip[data-value="500"] { background: #167348; }
    .chip[data-value="1000"] { background: #b3261e; }
    .chip[data-value="5000"] { background: #171717; }
    .table-shell {
      overflow-x: auto;
      padding-bottom: 4px;
    }
    .roulette-board {
      display: grid;
      grid-template-columns: 68px repeat(12, minmax(42px, 1fr)) 58px;
      grid-template-rows: repeat(5, 48px);
      min-width: 680px;
      gap: 3px;
      background: #0f5132;
      border: 4px solid #0f5132;
      border-radius: 8px;
    }
    .bet-cell {
      position: relative;
      border: 1px solid rgba(255,255,255,0.45);
      color: white;
      background: #19633f;
      border-radius: 4px;
      display: grid;
      place-items: center;
      padding: 4px;
      min-width: 0;
      min-height: 0;
      font-weight: 800;
      font-size: 13px;
    }
    .bet-cell.red { background: #b3261e; }
    .bet-cell.black { background: #171717; }
    .bet-cell.green { background: #167348; }
    .bet-cell.outside { background: #1d7048; font-size: 12px; }
    .bet-cell.selected { box-shadow: inset 0 0 0 3px var(--gold); }
    .bet-cell.win { box-shadow: inset 0 0 0 4px #f4c542; }
    .chip-stack {
      position: absolute;
      right: 3px;
      bottom: 3px;
      min-width: 24px;
      height: 20px;
      border-radius: 999px;
      display: grid;
      place-items: center;
      padding: 0 5px;
      background: #f4c542;
      color: #171717;
      border: 1px solid #ffffff;
      font-size: 10px;
      line-height: 1;
    }
    .bet-toolbar {
      display: flex;
      align-items: center;
      gap: 10px;
      flex-wrap: wrap;
      margin-top: 12px;
    }
    .icon-button {
      min-width: 46px;
      padding-inline: 10px;
    }
    .bet-total {
      margin-left: auto;
      color: var(--ink);
      font-weight: 750;
      font-size: 14px;
    }
    .bet-slip {
      display: grid;
      gap: 8px;
      margin-bottom: 10px;
    }
    .bet-slip-row {
      display: grid;
      grid-template-columns: 1fr auto auto;
      gap: 8px;
      align-items: center;
      border: 1px solid var(--line);
      border-radius: 8px;
      background: #fbfaf7;
      padding: 9px 10px;
      font-size: 13px;
    }
    .bet-slip-row strong { color: var(--ink); }
    .bet-slip-row span { color: var(--muted); }
    label {
      display: grid;
      gap: 6px;
      margin: 0 0 12px;
      color: var(--muted);
      font-size: 13px;
    }
    input {
      width: 100%;
      border: 1px solid var(--line);
      border-radius: 6px;
      padding: 10px 11px;
      font: inherit;
      color: var(--ink);
      background: white;
    }
    button {
      border: 0;
      border-radius: 6px;
      padding: 10px 12px;
      font: inherit;
      font-weight: 650;
      color: white;
      background: var(--green);
      cursor: pointer;
    }
    button.secondary { background: var(--blue); }
    .play-actions {
      display: grid;
      grid-template-columns: minmax(180px, 260px) 1fr;
      gap: 12px;
      align-items: stretch;
      margin: 14px 0 12px;
    }
    .play-button {
      min-height: 52px;
      font-size: 17px;
      background: var(--green);
    }
    .play-button.running {
      background: var(--gold);
      color: #171717;
    }
    .play-status {
      border: 1px solid var(--line);
      border-radius: 8px;
      padding: 10px 12px;
      background: #fbfaf7;
      color: var(--ink);
      font-size: 13px;
      display: flex;
      align-items: center;
    }
    button:disabled {
      background: #a7adb5;
      cursor: not-allowed;
      opacity: 0.75;
    }
    .actions { display: flex; gap: 10px; flex-wrap: wrap; }
    .advanced {
      margin-top: 10px;
      border-top: 1px solid var(--line);
      padding-top: 10px;
    }
    .advanced summary {
      cursor: pointer;
      color: var(--muted);
      font-size: 13px;
      font-weight: 700;
      margin-bottom: 10px;
    }
    .side-panel {
      display: grid;
      gap: 12px;
    }
    .side-panel h2 { margin-bottom: 0; }
    .drawer {
      border-top: 1px solid var(--line);
      padding-top: 10px;
    }
    .drawer summary,
    .nested-drawer summary {
      cursor: pointer;
      color: var(--ink);
      font-size: 14px;
      font-weight: 800;
      margin-bottom: 10px;
    }
    .nested-drawer {
      border-top: 1px solid var(--line);
      padding: 10px 0 0;
      margin-top: 10px;
    }
    .technical-copy { color: var(--muted); }
    .play-panel > #commitment,
    .play-panel > #secretStatus,
    .developer-only {
      display: none;
    }
    .hints {
      display: grid;
      gap: 8px;
      margin: 0;
      padding: 0;
      list-style: none;
    }
    .hints li {
      border-left: 3px solid var(--green);
      padding: 7px 9px;
      background: #fbfaf7;
      color: var(--ink);
      font-size: 13px;
    }
    .timeline {
      display: grid;
      gap: 8px;
      margin: 0;
      padding: 0;
      list-style: none;
    }
    .timeline li {
      display: flex;
      align-items: center;
      gap: 8px;
      color: var(--muted);
      font-size: 13px;
    }
    .timeline li::before {
      content: "";
      width: 9px;
      height: 9px;
      border-radius: 999px;
      border: 1px solid var(--line);
      background: white;
      flex: 0 0 auto;
    }
    .timeline li.done { color: var(--ink); }
    .timeline li.done::before { background: var(--green); border-color: var(--green); }
    .timeline li.active { color: var(--blue); font-weight: 650; }
    .timeline li.active::before { background: var(--blue); border-color: var(--blue); }
    .events {
      display: grid;
      gap: 9px;
      margin: 0;
      padding: 0;
      list-style: none;
    }
    .events li {
      border-bottom: 1px solid var(--line);
      padding: 0 0 9px;
      font-size: 13px;
    }
    .events span {
      display: block;
      color: var(--muted);
      font-size: 12px;
      margin-bottom: 3px;
    }
    .metrics {
      display: grid;
      grid-template-columns: repeat(3, minmax(0, 1fr));
      gap: 10px;
    }
    .metrics.compact { grid-template-columns: 1fr 1fr; margin-bottom: 8px; }
    .metric {
      border: 1px solid var(--line);
      border-radius: 8px;
      padding: 12px;
      background: #fbfaf7;
      min-height: 74px;
    }
    .metric span {
      display: block;
      color: var(--muted);
      font-size: 12px;
      margin-bottom: 5px;
    }
    .metric strong { font-size: 18px; overflow-wrap: anywhere; }
    table {
      width: 100%;
      border-collapse: collapse;
      font-size: 13px;
    }
    th, td { border-bottom: 1px solid var(--line); padding: 7px 6px; text-align: right; }
    th:first-child, td:first-child { text-align: left; }
    .status { color: var(--muted); font-size: 13px; }
    .commitment {
      font-family: ui-monospace, SFMono-Regular, Menlo, Consolas, monospace;
      overflow-wrap: anywhere;
      font-size: 12px;
      color: var(--gold);
    }
    @media (max-width: 780px) {
      header { align-items: start; flex-direction: column; }
      .top-actions { justify-content: flex-start; }
      .grid { grid-template-columns: 1fr; }
      .metrics { grid-template-columns: 1fr 1fr; }
      .quick-stats { grid-template-columns: 1fr; }
      .table-head { flex-direction: column; }
      .bet-total { margin-left: 0; width: 100%; }
      .play-actions { grid-template-columns: 1fr; }
    }
"#
}

pub fn client_script() -> &'static str {
    r#"
    const $ = (id) => document.getElementById(id);
    let playerPreimageHex = "";
    let currentSessionId = "";
    let activeChip = 500;
    let betMap = new Map([["red", 1000], ["straight:17", 500]]);
    let previousBetMap = new Map(betMap);
    let betHistory = [];
    let recentResults = [];
    let currentPhase = "open";
    let roundRunning = false;
    let previewTimer = 0;
    const chipValues = [100, 500, 1000, 5000];
    const redNumbers = new Set([1,3,5,7,9,12,14,16,18,19,21,23,25,27,30,32,34,36]);
    const betInfo = (key) => {
      const parts = key.split(":");
      const kind = parts[0];
      if (kind === "straight") return { label: parts[1], detail: "Straight up", payout: "35:1", encoded: `${key}:${betMap.get(key) || 0}` };
      if (kind === "dozen") return { label: `${parts[1]} dozen`, detail: parts[1] === "1" ? "1-12" : parts[1] === "2" ? "13-24" : "25-36", payout: "2:1", encoded: `${key}:${betMap.get(key) || 0}` };
      if (kind === "column") return { label: `Column ${parts[1]}`, detail: "12 numbers", payout: "2:1", encoded: `${key}:${betMap.get(key) || 0}` };
      const labels = { red: "Red", black: "Black", even: "Even", odd: "Odd", low: "1 to 18", high: "19 to 36" };
      return { label: labels[kind] || key, detail: "18 numbers", payout: "1:1", encoded: `${key}:${betMap.get(key) || 0}` };
    };
    const encodedBets = () => Array.from(betMap.keys()).filter((key) => betMap.get(key) > 0).map((key) => betInfo(key).encoded).join(";");
    const fields = () => new URLSearchParams({
      bets: encodedBets(),
      player_bond: $("playerBond").value || "0",
      casino_bond: $("casinoBond").value || "0",
      player_share: "0"
    });
    const sats = (value) => `${Number(value).toLocaleString()} sats`;
    const toHex = (bytes) => Array.from(bytes).map((byte) => byte.toString(16).padStart(2, "0")).join("");
    async function sha256Hex(bytes) {
      const digest = await crypto.subtle.digest("SHA-256", bytes);
      return toHex(new Uint8Array(digest));
    }
    function chipLabel(value) {
      return value >= 1000 ? `${value / 1000}k` : String(value);
    }
    function renderChipRack() {
      $("chipRack").innerHTML = chipValues.map((value) => `<button class="chip ${value === activeChip ? "active" : ""}" data-value="${value}" aria-label="${value} sat chip">${chipLabel(value)}</button>`).join("");
      document.querySelectorAll(".chip").forEach((chip) => {
        chip.addEventListener("click", () => {
          activeChip = Number(chip.dataset.value);
          renderChipRack();
        });
      });
    }
    function betCount() {
      return Array.from(betMap.values()).filter((stake) => stake > 0).length;
    }
    function canAutoPlay() {
      return !roundRunning && betCount() > 0 && (currentPhase === "open" || currentPhase === "settled");
    }
    function setPlayStatus(message) {
      $("playStatus").textContent = message;
    }
    function updatePrimaryAction() {
      const play = $("playRound");
      play.disabled = !canAutoPlay();
      play.textContent = roundRunning ? "Playing..." : "Play";
      play.classList.toggle("running", roundRunning);
      if (!roundRunning && betCount() === 0) setPlayStatus("Place at least one chip to play.");
      if (!roundRunning && betCount() > 0 && !canAutoPlay()) setPlayStatus("Finish or reset the current round before playing again.");
      if (!roundRunning && canAutoPlay()) setPlayStatus("Ready to play.");
    }
    function schedulePreview() {
      clearTimeout(previewTimer);
      previewTimer = setTimeout(() => {
        preview().catch((error) => note(error.message));
      }, 120);
    }
    function tableButton(key, label, classes, style = "") {
      const stake = betMap.get(key) || 0;
      const selected = stake > 0 ? " selected" : "";
      const chip = stake > 0 ? `<span class="chip-stack">${chipLabel(stake)}</span>` : "";
      return `<button class="bet-cell ${classes}${selected}" style="${style}" data-bet="${key}" aria-label="${label}">${label}${chip}</button>`;
    }
    function renderRouletteBoard() {
      const cells = [];
      cells.push(tableButton("straight:0", "0", "green", "grid-column:1;grid-row:1 / span 3;"));
      for (let n = 1; n <= 36; n += 1) {
        const column = Math.floor((n - 1) / 3) + 2;
        const row = n % 3 === 0 ? 1 : n % 3 === 2 ? 2 : 3;
        const color = redNumbers.has(n) ? "red" : "black";
        cells.push(tableButton(`straight:${n}`, String(n), color, `grid-column:${column};grid-row:${row};`));
      }
      cells.push(tableButton("column:3", "2:1", "outside", "grid-column:14;grid-row:1;"));
      cells.push(tableButton("column:2", "2:1", "outside", "grid-column:14;grid-row:2;"));
      cells.push(tableButton("column:1", "2:1", "outside", "grid-column:14;grid-row:3;"));
      cells.push(tableButton("dozen:1", "1st 12", "outside", "grid-column:2 / span 4;grid-row:4;"));
      cells.push(tableButton("dozen:2", "2nd 12", "outside", "grid-column:6 / span 4;grid-row:4;"));
      cells.push(tableButton("dozen:3", "3rd 12", "outside", "grid-column:10 / span 4;grid-row:4;"));
      cells.push(tableButton("low", "1-18", "outside", "grid-column:2 / span 2;grid-row:5;"));
      cells.push(tableButton("even", "Even", "outside", "grid-column:4 / span 2;grid-row:5;"));
      cells.push(tableButton("red", "Red", "red outside", "grid-column:6 / span 2;grid-row:5;"));
      cells.push(tableButton("black", "Black", "black outside", "grid-column:8 / span 2;grid-row:5;"));
      cells.push(tableButton("odd", "Odd", "outside", "grid-column:10 / span 2;grid-row:5;"));
      cells.push(tableButton("high", "19-36", "outside", "grid-column:12 / span 2;grid-row:5;"));
      $("rouletteBoard").innerHTML = cells.join("");
      document.querySelectorAll("[data-bet]").forEach((cell) => {
        cell.addEventListener("click", () => placeBet(cell.dataset.bet));
        cell.addEventListener("contextmenu", (event) => {
          event.preventDefault();
          removeChip(cell.dataset.bet);
        });
      });
      highlightWinningCell();
    }
    function renderBetSlip() {
      const entries = Array.from(betMap.entries()).filter((entry) => entry[1] > 0);
      const total = entries.reduce((sum, [, stake]) => sum + stake, 0);
      $("betTotal").textContent = `Stake ${sats(total)}`;
      $("totalBetStat").textContent = sats(total);
      $("betStatus").textContent = entries.length
        ? `${entries.length} table bet${entries.length === 1 ? "" : "s"} ready.`
        : "Place at least one chip on the roulette table.";
      $("betSlip").innerHTML = entries.length
        ? entries.map(([key, stake]) => {
            const info = betInfo(key);
            return `<div class="bet-slip-row"><strong>${info.label}</strong><span>${info.detail} / ${info.payout}</span><strong>${sats(stake)}</strong></div>`;
          }).join("")
        : `<div class="bet-slip-row"><strong>No bets</strong><span>Select a chip and click the table</span><strong>0 sats</strong></div>`;
    }
    function syncBetUi() {
      renderRouletteBoard();
      renderBetSlip();
      updatePrimaryAction();
    }
    function placeBet(key) {
      previousBetMap = new Map(betMap);
      betHistory.push(new Map(betMap));
      betMap.set(key, (betMap.get(key) || 0) + activeChip);
      syncBetUi();
      schedulePreview();
    }
    function removeChip(key) {
      const current = betMap.get(key) || 0;
      if (current === 0) return;
      previousBetMap = new Map(betMap);
      betHistory.push(new Map(betMap));
      const next = Math.max(0, current - activeChip);
      if (next === 0) betMap.delete(key);
      else betMap.set(key, next);
      syncBetUi();
      schedulePreview();
    }
    function undoBet() {
      const previous = betHistory.pop();
      if (!previous) return;
      betMap = new Map(previous);
      syncBetUi();
      schedulePreview();
    }
    function clearBets() {
      previousBetMap = new Map(betMap);
      betHistory.push(new Map(betMap));
      betMap.clear();
      syncBetUi();
      note("Cleared table bets.");
      updatePrimaryAction();
    }
    function repeatBets() {
      if (previousBetMap.size === 0) return;
      betHistory.push(new Map(betMap));
      betMap = new Map(previousBetMap);
      syncBetUi();
      schedulePreview();
    }
    function doubleBets() {
      if (betMap.size === 0) return;
      previousBetMap = new Map(betMap);
      betHistory.push(new Map(betMap));
      betMap = new Map(Array.from(betMap.entries()).map(([key, stake]) => [key, stake * 2]));
      syncBetUi();
      schedulePreview();
    }
    function highlightWinningCell() {
      const text = $("rollPill").dataset.outcome;
      if (!text) return;
      const winner = document.querySelector(`[data-bet="straight:${text}"]`);
      if (winner) winner.classList.add("win");
    }
    function makePlayerPreimage() {
      const random = new Uint8Array(1);
      crypto.getRandomValues(random);
      const share = random[0] % 37;
      $("share").value = String(share);
      $("share").setAttribute("value", String(share));
      const bytes = new Uint8Array(12 + share);
      crypto.getRandomValues(bytes);
      return bytes;
    }
    function renderMetrics(data) {
      const rows = [
        ["Player balance", data.player_balance],
        ["Casino balance", data.casino_balance],
        ["Stake S", data.stake],
        ["Max gross payout", data.max_gross_payout],
        ["Casino liability L", data.casino_liability],
        ["Risk pot", data.risk_pot],
        ["Game pot", data.game_pot],
        ["Player base", data.player_base],
        ["Casino base", data.casino_base],
      ];
      $("metrics").innerHTML = rows.map(([label, value]) => `<div class="metric"><span>${label}</span><strong>${sats(value || 0)}</strong></div>`).join("");
      if (data.casino_commitment) $("commitment").textContent = `Casino commitment: ${data.casino_commitment}`;
      if (data.outcome !== undefined) $("commitment").textContent += ` | Roll: ${data.outcome}, gross payout: ${sats(data.gross_payout)}`;
    }
    function renderSolvency(data) {
      const rows = [
        ["Player required", data.player_required],
        ["Player margin", data.player_margin],
        ["Casino required", data.casino_required],
        ["Casino margin", data.casino_margin],
      ];
      $("solvency").innerHTML = rows.map(([label, value]) => `<div class="metric"><span>${label}</span><strong>${sats(value || 0)}</strong></div>`).join("");
      $("solvencyStatus").textContent = `Player requirement = stake + player bond. Casino requirement = liability + casino bond.`;
    }
    function note(message) {
      $("flow").textContent = message;
    }
    const secretKey = (sessionId) => `roulette-player-secret:${sessionId || "demo-session"}`;
    function storedSecret(sessionId) {
      try {
        const value = sessionStorage.getItem(secretKey(sessionId));
        return value ? JSON.parse(value) : null;
      } catch (_error) {
        return null;
      }
    }
    function storeSecret(sessionId, preimageHex, commitmentHex) {
      sessionStorage.setItem(secretKey(sessionId), JSON.stringify({ preimageHex, commitmentHex }));
    }
    function clearSecret(sessionId) {
      sessionStorage.removeItem(secretKey(sessionId));
      playerPreimageHex = "";
    }
    function renderSecretStatus(session) {
      const phase = session.phase;
      if (phase === "open" || phase === "settled") clearSecret(session.id);
      const secret = storedSecret(session.id);
      if (secret && !playerPreimageHex) playerPreimageHex = secret.preimageHex || "";
      if (roundRunning) {
        $("secretStatus").textContent = "Fairness seed is being handled automatically for this spin.";
      } else if (phase === "round_signed" || phase === "round_revealed") {
        $("secretStatus").textContent = secret
          ? "Fairness seed is ready for this spin."
          : "This browser is missing the saved fairness seed for the current spin.";
      } else {
        $("secretStatus").textContent = "Fairness seeds are created and revealed automatically during Play.";
      }
    }
    function renderPayouts(data) {
      const table = data.payout_table || [];
      $("payouts").innerHTML = table.map((value, index) => `<tr><td>${index}</td><td>${sats(value)}</td></tr>`).join("");
    }
    function renderEnforcement(data) {
      const enforcement = data.enforcement || {};
      const rows = [
        ["Funding output", enforcement.funding_value || 0],
        ["Settlement leaves", enforcement.settlement_leaf_count || 0],
        ["Settlement txs", enforcement.settlement_transaction_count || 0],
        ["Timeout paths", enforcement.timeout_path_count || 0],
        ["Revocation paths", enforcement.revocation_path_count || 0],
      ];
      $("enforcement").innerHTML = rows.map(([label, value]) => `<div class="metric"><span>${label}</span><strong>${label === "Funding output" ? sats(value) : value}</strong></div>`).join("");
      $("settlementLeaves").innerHTML = (enforcement.settlement_leaves || []).map((leaf) => `<tr><td>${leaf.class_index}</td><td>${sats(leaf.gross_payout)}</td><td>${(leaf.outcomes || []).join(", ")}</td><td>${leaf.script}</td></tr>`).join("");
      $("timeouts").innerHTML = (enforcement.timeout_paths || []).map((path) => `<tr><td>${path.label}</td><td>${path.winner}</td><td>${path.csv_delay_blocks} blocks</td></tr>`).join("");
      $("invariants").textContent = (enforcement.invariants || []).join(" | ");
    }
    function renderDispute(data) {
      const branches = [
        ["Player starts", data.player_started],
        ["Casino starts", data.casino_started],
      ].filter((entry) => entry[1]);
      $("disputes").innerHTML = branches.map(([label, branch]) => {
        const winners = `${branch.first_timeout.winner} after ${branch.first_timeout.csv_delay_blocks} blocks / ${branch.second_timeout.winner} after ${branch.second_timeout.csv_delay_blocks} blocks`;
        return `<tr><td>${label}</td><td>${branch.commitment_template} -> ${branch.reveal_transaction}</td><td>${winners}</td></tr>`;
      }).join("");
      $("disputeNotes").textContent = (data.notes || []).join(" | ");
    }
    function renderActionHints(hints) {
      const labels = {
        propose_round: "Ready for bets",
        inspect_enforcement: "Table protection is ready",
        player_commit: "Locking the spin",
        player_reveal: "Spin in progress",
        casino_reveal: "Result waiting",
        player_timeout: "Recovery timer available if needed",
        inspect_dispute: "Recovery is available if the casino stalls",
        monitor_dispute: "Recovery is active",
      };
      $("actionHints").innerHTML = (hints || []).map((hint) => `<li data-action="${hint.code}">${labels[hint.code] || hint.label}</li>`).join("");
    }
    function renderTimeline(phase) {
      const steps = [
        ["open", "Place bets"],
        ["round_proposed", "Bets closed"],
        ["round_signed", "Spinning"],
        ["round_revealed", "Result pending"],
        ["settled", "Paid"],
      ];
      const index = Math.max(0, steps.findIndex(([step]) => step === phase));
      $("timeline").innerHTML = steps.map(([step, label], position) => {
        const state = position < index ? "done" : position === index ? "active" : "";
        return `<li class="${state}" data-phase="${step}">${label}</li>`;
      }).join("");
    }
    function setButtonStates(phase) {
      currentPhase = phase;
      const enabled = {
        preview: true,
        propose: phase === "open" || phase === "settled",
        commit: phase === "round_proposed",
        reveal: phase === "round_signed",
        casinoReveal: phase === "round_revealed",
        dispute: phase === "round_proposed" || phase === "round_signed" || phase === "round_revealed",
      };
      Object.entries(enabled).forEach(([id, isEnabled]) => {
        $(id).disabled = roundRunning || !isEnabled;
      });
      updatePrimaryAction();
    }
    function renderFunding(session) {
      const funding = session.funding || {};
      const runtime = session.runtime || {};
      const rows = [
        ["App mode", runtime.mode || "demo"],
        ["Broadcasts", runtime.broadcast_allowed && (runtime.broadcast_allowed.regtest || runtime.broadcast_allowed.signet || runtime.broadcast_allowed.mainnet) ? "enabled" : "off"],
        ["Player funds", funding.player_contribution],
        ["Casino funds", funding.casino_contribution],
        ["Player fee reserve", funding.player_fee_reserve],
        ["Casino fee reserve", funding.casino_fee_reserve],
        ["2-of-2 output", funding.funding_output_value],
        ["Funding inputs", `${funding.player_input_count || 0} player / ${funding.casino_input_count || 0} casino`],
      ];
      $("funding").innerHTML = rows.map(([label, value]) => {
        const shown = typeof value === "number" ? sats(value) : value;
        return `<div class="metric"><span>${label}</span><strong>${shown || "n/a"}</strong></div>`;
      }).join("");
      $("fundingKeys").textContent = `Player key: ${funding.player_funding_key || "n/a"} | Casino key: ${funding.casino_funding_key || "n/a"}`;
      $("fundingStatus").textContent = `${runtime.demo_simulation ? "Demo simulation mode; real broadcasts are feature-gated off. " : ""}Funding txid: ${session.funding_txid || "not broadcast"} | Channel balances after fee reserves: player ${sats(session.player_balance)} / casino ${sats(session.casino_balance)}`;
    }
    function renderRecentRolls() {
      $("recentRolls").innerHTML = recentResults.length
        ? recentResults.map((result) => {
            const color = Number(result.outcome) === 0 ? "green" : redNumbers.has(Number(result.outcome)) ? "red" : "black";
            return `<span class="recent-roll ${color}" title="${result.gross_payout > 0 ? "Paid " + sats(result.gross_payout) : "No payout"}">${result.outcome}</span>`;
          }).join("")
        : `<span class="status">Recent rolls will appear here.</span>`;
    }
    function rememberResult(result) {
      if (!result || recentResults.some((item) => item.round_id === result.round_id)) return;
      recentResults.unshift(result);
      recentResults = recentResults.slice(0, 12);
      renderRecentRolls();
    }
    function renderSignetStatus(status) {
      const rows = [
        ["Network", status.network || "signet"],
        ["Status", status.status || "unknown"],
        ["RPC", status.connected ? "connected" : status.configured ? "configured" : "missing"],
        ["Mode", status.read_only ? "read-only" : "broadcast enabled"],
        ["Blocks", status.blocks ?? "n/a"],
        ["Headers", status.headers ?? "n/a"],
        ["IBD", status.initial_block_download === null ? "n/a" : status.initial_block_download ? "yes" : "no"],
        ["Wallet", status.wallet_loaded === null ? "n/a" : status.wallet_loaded ? "loaded" : "missing"],
      ];
      $("signet").innerHTML = rows.map(([label, value]) => `<div class="metric"><span>${label}</span><strong>${value}</strong></div>`).join("");
      const wallet = status.wallet ? ` wallet ${status.wallet}` : " no wallet selected";
      const sync = status.verification_progress ? ` Sync ${status.verification_progress}.` : "";
      const error = status.error ? ` Error: ${status.error}` : "";
      $("signetStatus").textContent = status.enabled
        ? `Signet RPC ${status.rpc_url || "not set"};${wallet}. Broadcasts are ${status.broadcasts_allowed ? "enabled" : "disabled"}.${sync}${error}`
        : "Signet integration is disabled. Set BITCOIN_ROULETTE_SIGNET_ENABLED=1 and RPC env vars to connect a node.";
      $("signetAddress").disabled = !status.enabled || !status.connected || status.wallet_loaded !== true;
      $("signetAddressStatus").textContent = status.deposit_address
        ? `Casino signet deposit address: ${status.deposit_address}`
        : "No casino signet deposit address requested yet.";
    }
    function renderLatestResult(result) {
      if (!result) {
        $("rollPill").textContent = "No roll yet";
        $("rollPill").dataset.outcome = "";
        $("lastResultStat").textContent = "None";
        renderRecentRolls();
        $("latestResult").innerHTML = `<div class="metric"><span>Status</span><strong>No settled round</strong></div>`;
        $("resultStatus").textContent = "Settle a round to persist its roll and final balances here.";
        $("settlementProof").innerHTML = `<div class="metric"><span>Status</span><strong>No reveal proof</strong></div>`;
        $("proofStatus").textContent = "";
        $("winningClass").innerHTML = `<div class="metric"><span>Status</span><strong>No settled class</strong></div>`;
        $("classStatus").textContent = "";
        return;
      }
      $("rollPill").textContent = `Roll ${result.outcome}`;
      $("rollPill").dataset.outcome = String(result.outcome);
      $("lastResultStat").textContent = result.gross_payout > 0 ? `Won ${sats(result.gross_payout)}` : `Rolled ${result.outcome}`;
      rememberResult(result);
      highlightWinningCell();
      const rows = [
        ["Roll", result.outcome],
        ["Gross payout", result.gross_payout],
        ["Player balance", result.player_balance],
        ["Casino balance", result.casino_balance],
      ];
      $("latestResult").innerHTML = rows.map(([label, value]) => {
        const shown = label === "Roll" ? value : sats(value);
        return `<div class="metric"><span>${label}</span><strong>${shown}</strong></div>`;
      }).join("");
      $("resultStatus").textContent = result.gross_payout > 0
        ? `Latest settled round: ${result.round_id}. Roll ${result.outcome} paid ${sats(result.gross_payout)} gross.`
        : `Latest settled round: ${result.round_id}. Roll ${result.outcome} was not covered by a paying bet.`;
      const proof = result.proof || {};
      const proofRows = [
        ["Player share", proof.player_share],
        ["Casino share", proof.casino_share],
        ["Player preimage len", proof.player_preimage_len],
        ["Casino preimage len", proof.casino_preimage_len],
      ];
      $("settlementProof").innerHTML = proofRows.map(([label, value]) => `<div class="metric"><span>${label}</span><strong>${value ?? "n/a"}</strong></div>`).join("");
      $("proofStatus").textContent = `${proof.roll_formula || ""} | Player commitment: ${proof.player_commitment || "n/a"} | Casino commitment: ${proof.casino_commitment || "n/a"}`;
      const payoutClass = result.payout_class || {};
      const classRows = [
        ["Class index", payoutClass.index],
        ["Class payout", payoutClass.gross_payout],
        ["Outcome count", (payoutClass.outcomes || []).length],
      ];
      $("winningClass").innerHTML = classRows.map(([label, value]) => {
        const shown = label === "Class payout" ? sats(value || 0) : value ?? "n/a";
        return `<div class="metric"><span>${label}</span><strong>${shown}</strong></div>`;
      }).join("");
      $("classStatus").textContent = result.gross_payout > 0
        ? `Roll ${result.outcome} belongs to paying outcomes ${(payoutClass.outcomes || []).join(", ")}.`
        : `Roll ${result.outcome} settled in the zero-payout class for this bet.`;
    }
    function renderEvents(events) {
      $("events").innerHTML = (events || []).map((event) => `<li><span>#${event.id} ${event.actor} / ${event.action}</span>${event.detail}</li>`).join("");
    }
    async function loadSession() {
      const session = await fetch("/api/session").then((r) => r.json());
      const signet = await fetch("/api/signet/status").then((r) => r.json());
      currentSessionId = session.id;
      const runtime = session.runtime || {};
      const mode = runtime.mode ? runtime.mode.toUpperCase() : "DEMO";
      $("session").textContent = `Playable ${sats(session.player_balance)} | ${mode}`;
      $("playerBalance").textContent = sats(session.player_balance);
      renderFunding(session);
      renderSignetStatus(signet);
      renderLatestResult(session.latest_result);
      renderTimeline(session.phase);
      setButtonStates(session.phase);
      renderSecretStatus(session);
      renderEvents(session.events || []);
      renderActionHints(session.action_hints || []);
    }
    async function preview() {
      if (betCount() === 0) {
        renderMetrics({});
        renderSolvency({});
        renderPayouts({ payout_table: [] });
        $("enforcement").innerHTML = "";
        $("settlementLeaves").innerHTML = "";
        $("timeouts").innerHTML = "";
        $("invariants").textContent = "";
        note("Place chips to see the next bet preview.");
        return;
      }
      const data = await fetch(`/api/preview?${fields()}`).then((r) => r.json());
      if (data.error) throw new Error(data.error);
      renderMetrics(data);
      renderSolvency(data);
      renderPayouts(data);
      renderEnforcement(data);
      note("Table is ready.");
    }
    async function proposeRound() {
      const data = await fetch(`/api/round/propose?${fields()}`).then((r) => r.json());
      if (data.error) throw new Error(data.error);
      renderMetrics(data);
      renderSolvency(data);
      renderPayouts(data);
      renderEnforcement(data);
      note(`Bets accepted for round ${data.round_id}.`);
      await loadSession();
    }
    async function playerCommit() {
      const preimage = makePlayerPreimage();
      playerPreimageHex = toHex(preimage);
      const playerCommitment = await sha256Hex(preimage);
      const query = new URLSearchParams({ player_commitment: playerCommitment });
      const data = await fetch(`/api/round/player-commit?${query}`).then((r) => r.json());
      if (data.error) throw new Error(data.error);
      storeSecret(currentSessionId, playerPreimageHex, playerCommitment);
      note("Spin locked.");
      await loadSession();
    }
    async function playerReveal() {
      if (!playerPreimageHex) {
        const secret = storedSecret(currentSessionId);
        playerPreimageHex = secret ? secret.preimageHex || "" : "";
      }
      if (!playerPreimageHex) throw new Error("The fairness seed is missing for this spin.");
      const query = new URLSearchParams({ player_preimage: playerPreimageHex });
      const data = await fetch(`/api/round/player-reveal?${query}`).then((r) => r.json());
      if (data.error) throw new Error(data.error);
      note("Spin proof is ready.");
      await loadSession();
    }
    async function casinoReveal() {
      const data = await fetch("/api/round/casino-reveal").then((r) => r.json());
      if (data.error) throw new Error(data.error);
      $("rollPill").textContent = `Roll ${data.outcome}`;
      $("rollPill").dataset.outcome = String(data.outcome);
      highlightWinningCell();
      note(data.gross_payout > 0
        ? `Roll ${data.outcome}. Paid ${sats(data.gross_payout)} gross.`
        : `Roll ${data.outcome}. No payout this time.`);
      await loadSession();
    }
    async function inspectDispute() {
      const data = await fetch("/api/dispute").then((r) => r.json());
      if (data.error) throw new Error(data.error);
      renderDispute(data);
      note("Loaded recovery options for this round.");
    }
    async function createSignetAddress() {
      const data = await fetch("/api/signet/deposit-address").then((r) => r.json());
      if (data.error) throw new Error(data.error);
      $("signetAddressStatus").textContent = `Casino signet deposit address: ${data.address}`;
      await loadSession();
    }
    async function playRound() {
      if (!canAutoPlay()) return;
      roundRunning = true;
      updatePrimaryAction();
      try {
        setPlayStatus("Checking the bet...");
        await preview();
        setPlayStatus("Locking bets...");
        await proposeRound();
        setPlayStatus("Starting the spin...");
        await playerCommit();
        setPlayStatus("Spinning...");
        await playerReveal();
        setPlayStatus("Paying result...");
        await casinoReveal();
        setPlayStatus("Result paid. Balance and history are updated.");
      } catch (error) {
        setPlayStatus(error.message);
        throw error;
      } finally {
        roundRunning = false;
        await loadSession();
        await preview().catch((error) => note(error.message));
        updatePrimaryAction();
        if ($("rollPill").dataset.outcome) {
          setPlayStatus("Result paid. Balance and history are updated.");
        }
      }
    }
    $("preview").addEventListener("click", () => preview().catch((error) => alert(error.message)));
    $("playRound").addEventListener("click", () => playRound().catch((error) => alert(error.message)));
    $("propose").addEventListener("click", () => proposeRound().catch((error) => alert(error.message)));
    $("commit").addEventListener("click", () => playerCommit().catch((error) => alert(error.message)));
    $("reveal").addEventListener("click", () => playerReveal().catch((error) => alert(error.message)));
    $("casinoReveal").addEventListener("click", () => casinoReveal().catch((error) => alert(error.message)));
    $("dispute").addEventListener("click", () => inspectDispute().catch((error) => alert(error.message)));
    $("signetAddress").addEventListener("click", () => createSignetAddress().catch((error) => alert(error.message)));
    $("undoBet").addEventListener("click", () => undoBet());
    $("clearBets").addEventListener("click", () => clearBets());
    $("repeatBets").addEventListener("click", () => repeatBets());
    $("doubleBets").addEventListener("click", () => doubleBets());
    ["playerBond", "casinoBond"].forEach((id) => {
      $(id).addEventListener("input", () => schedulePreview());
    });
    renderChipRack();
    syncBetUi();
    loadSession().then(preview).catch((error) => alert(error.message));
"#
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn html_names_player_and_casino_roles() {
        let html = index_html();
        assert!(html.contains("Bitcoin Roulette"));
        assert!(html.contains("Place chips, press Play, and get paid automatically."));
        assert!(html.contains("Playable balance"));
        assert!(html.contains("Proof & recovery"));
        assert!(html.contains("Cashier details"));
        assert!(html.contains("Fairness proof"));
        assert!(html.contains("Recovery"));
        assert!(html.contains("Table limits and test settings"));
        assert!(html.contains("fundingKeys"));
        assert!(html.contains("App mode"));
        assert!(html.contains("demo_simulation"));
        assert!(html.contains("feature-gated off"));
        assert!(html.contains("Testnet connection"));
        assert!(html.contains("renderSignetStatus"));
        assert!(html.contains("Create signet address"));
        assert!(html.contains("createSignetAddress"));
        assert!(html.contains("Results"));
        assert!(html.contains("renderLatestResult"));
        assert!(html.contains("settlementProof"));
        assert!(html.contains("winningClass"));
        assert!(html.contains("recentRolls"));
        assert!(html.contains("lastResultStat"));
        assert!(html.contains("winningClass"));
        assert!(html.contains("Roulette"));
        assert!(html.contains("rouletteBoard"));
        assert!(html.contains("chipRack"));
        assert!(html.contains("Bet Slip"));
        assert!(html.contains("betMap"));
        assert!(html.contains("encodedBets"));
        assert!(html.contains("straight:17"));
        assert!(html.contains("doubleBets"));
        assert!(html.contains(">Play<"));
        assert!(html.contains("playRound"));
        assert!(html.contains("developer-only"));
        assert!(html.contains("Advanced round controls"));
        assert!(html.contains("schedulePreview"));
        assert!(html.contains("roundRunning"));
        assert!(html.contains("Enforcement Inventory"));
        assert!(html.contains("settlementLeaves"));
        assert!(html.contains("Settlement class"));
        assert!(html.contains("Solvency Check"));
        assert!(html.contains("renderSolvency"));
        assert!(html.contains("Propose round"));
        assert!(html.contains("Player commit"));
        assert!(html.contains("Casino reveal"));
        assert!(html.contains("secretStatus"));
        assert!(html.contains("sessionStorage"));
        assert!(html.contains("storeSecret"));
        assert!(html.contains("Inspect recovery path"));
        assert!(html.contains("Only needed if the casino stops responding."));
        assert!(html.contains("Round Status"));
        assert!(html.contains("actionHints"));
        assert!(html.contains("Round Timeline"));
        assert!(html.contains("setButtonStates"));
        assert!(html.contains("renderTimeline"));
        assert!(html.contains("Transcript"));
        assert!(html.contains("renderEvents"));
        assert!(html.contains("crypto.subtle.digest"));
        assert!(html.contains("player_preimage"));
    }
}
