import { ConnectionProvider, useWallet, WalletProvider } from "@solana/wallet-adapter-react";
import { WalletModalProvider, WalletMultiButton } from "@solana/wallet-adapter-react-ui";
import { PhantomWalletAdapter } from "@solana/wallet-adapter-phantom";
import { SolflareWalletAdapter } from "@solana/wallet-adapter-solflare";
import { Keypair, PublicKey, Transaction } from "@solana/web3.js";
import { useCallback, useEffect, useMemo, useRef, useState, type FC, type ReactNode } from "react";
import "@solana/wallet-adapter-react-ui/styles.css";
import {
  ASSETS,
  BoardRow,
  decodeBoard,
  decodeDuel,
  DuelView,
  emptyKey,
  shortKey,
  SIDES,
  STATUSES,
  tokens,
  TWISTS,
  usdFromRaw,
} from "./codec";
import {
  airdrop,
  armIx,
  BASE_URL,
  baseConnection,
  boardPda,
  cancelIx,
  claimIx,
  configPda,
  createDuelIx,
  delegateIx,
  duelPda,
  erConnection,
  faucetIx,
  faucetUrl,
  FEEDS,
  initializeIx,
  joinDuelIx,
  moveIx,
  programIsLive,
  PROGRAM_ID,
  readFeedPrice,
  recallIx,
  requestRandomnessIx,
  send,
  settleIx,
  tokenBalance,
} from "./chain";

type Phase =
  | "home"
  | "funding"
  | "preparing"
  | "revealing"
  | "delegating"
  | "live"
  | "settling"
  | "done"
  | "blocked";

type TableState = {
  phase: Phase;
  note: string;
  error: string;
  nonce: bigint | null;
  duel: DuelView | null;
  board: BoardRow[];
  balA: bigint;
  balB: bigint;
  livePrice: bigint | null;
  fundA: string;
  fundB: string;
};

const empty: TableState = {
  phase: "home",
  note: "",
  error: "",
  nonce: null,
  duel: null,
  board: [],
  balA: 0n,
  balB: 0n,
  livePrice: null,
  fundA: "",
  fundB: "",
};

function randomNonce() {
  const bytes = new Uint8Array(8);
  crypto.getRandomValues(bytes);
  let n = 0n;
  for (const b of bytes) n = (n << 8n) | BigInt(b);
  return n;
}

const PRACTICE_KEY = "ticker-duel.devnet-practice-keys";
const PRACTICE_DUEL_KEY = "ticker-duel.devnet-practice-duel";

function drawn(status: number) {
  return status === 3 || status === 4 || status === 5;
}

function savePracticeDuel(nonce: bigint) {
  localStorage.setItem(
    PRACTICE_DUEL_KEY,
    JSON.stringify({ label: "devnet practice only", nonce: nonce.toString() }),
  );
}

function loadPracticeDuel(): bigint | null {
  try {
    const raw = localStorage.getItem(PRACTICE_DUEL_KEY);
    if (!raw) return null;
    const saved = JSON.parse(raw) as { nonce?: string };
    if (!saved.nonce) return null;
    return BigInt(saved.nonce);
  } catch {
    localStorage.removeItem(PRACTICE_DUEL_KEY);
    return null;
  }
}

function clearPracticeDuel() {
  localStorage.removeItem(PRACTICE_DUEL_KEY);
}

function practicePair(): { a: Keypair; b: Keypair } {
  try {
    const raw = localStorage.getItem(PRACTICE_KEY);
    if (raw) {
      const saved = JSON.parse(raw) as { a: number[]; b: number[] };
      return {
        a: Keypair.fromSecretKey(Uint8Array.from(saved.a)),
        b: Keypair.fromSecretKey(Uint8Array.from(saved.b)),
      };
    }
  } catch {
    localStorage.removeItem(PRACTICE_KEY);
  }
  const a = Keypair.generate();
  const b = Keypair.generate();
  localStorage.setItem(
    PRACTICE_KEY,
    JSON.stringify({
      label: "devnet practice only",
      a: Array.from(a.secretKey),
      b: Array.from(b.secretKey),
    }),
  );
  return { a, b };
}

async function ensureWorld(payer: Keypair) {
  const base = baseConnection();
  const config = await base.getAccountInfo(configPda());
  if (config) return;
  await send(base, payer.publicKey, [initializeIx(payer.publicKey)], [payer]);
}

export function App() {
  const wallets = useMemo(
    () => [new PhantomWalletAdapter(), new SolflareWalletAdapter()],
    [],
  );
  // The adapter packages ship their own React type definitions. Cast so this
  // file typechecks against the app's React 18 types.
  const SolanaConnection = ConnectionProvider as unknown as FC<{
    endpoint: string;
    children: ReactNode;
  }>;
  const SolanaWallets = WalletProvider as unknown as FC<{
    wallets: typeof wallets;
    autoConnect?: boolean;
    children: ReactNode;
  }>;
  const SolanaModal = WalletModalProvider as unknown as FC<{ children: ReactNode }>;
  return (
    <SolanaConnection endpoint={BASE_URL}>
      <SolanaWallets wallets={wallets} autoConnect>
        <SolanaModal>
          <Shell />
        </SolanaModal>
      </SolanaWallets>
    </SolanaConnection>
  );
}

function Shell() {
  const [mode, setMode] = useState<"pick" | "demo" | "wallet">("pick");
  return (
    <main>
      <header className="top">
        <div className="brand">
          <span className="mark" aria-hidden>
            TD
          </span>
          <div>
            <p className="eyebrow">Solana devnet · play tokens only</p>
            <h1>Ticker Duel</h1>
          </div>
        </div>
        <WalletMultiButton />
      </header>
      {mode === "pick" && <Intro onDemo={() => setMode("demo")} onWallet={() => setMode("wallet")} />}
      {mode === "demo" && <DemoTable onBack={() => setMode("pick")} />}
      {mode === "wallet" && <WalletTable onBack={() => setMode("pick")} />}
      <footer>
        <p>
          Berry Creative LLC. Devnet only. DUEL tokens are a play mint with no real value and
          cannot be cashed out.
        </p>
      </footer>
    </main>
  );
}

function Intro({ onDemo, onWallet }: { onDemo: () => void; onWallet: () => void }) {
  return (
    <section className="hero">
      <p className="lede">
        Two traders. One minute. A random asset, a random twist, and a tape that neither of you
        picked. Best simulated P&amp;L takes the pot.
      </p>
      <div className="hero-actions">
        <button className="primary" onClick={onDemo}>
          Practice duel
        </button>
        <button className="ghost" onClick={onWallet}>
          Use my wallet
        </button>
      </div>
      <ol className="steps">
        <li>Lock an equal stake of devnet play tokens.</li>
        <li>MagicBlock VRF draws the asset and a twist.</li>
        <li>The duel moves to an ephemeral rollup for fast, zero-fee clicks.</li>
        <li>Settle, come home to Solana, and the winner takes the pot.</li>
      </ol>
    </section>
  );
}

function DemoTable({ onBack }: { onBack: () => void }) {
  const [state, setState] = useState<TableState>({ ...empty, phase: "funding" });
  const keys = useRef<{ a: Keypair; b: Keypair } | null>(null);
  const poll = useRef<number | null>(null);

  const patch = useCallback((partial: Partial<TableState>) => {
    setState((prev) => ({ ...prev, ...partial }));
  }, []);

  const refresh = useCallback(async (nonce: bigint, a: PublicKey, b: PublicKey) => {
    const base = baseConnection();
    const er = erConnection();
    const duelKey = duelPda(nonce);
    const erInfo = await er.getAccountInfo(duelKey);
    const baseInfo = await base.getAccountInfo(duelKey);
    const raw = erInfo?.data ?? baseInfo?.data;
    const duel = raw ? decodeDuel(new Uint8Array(raw)) : null;
    const boardInfo = await base.getAccountInfo(boardPda());
    const board = boardInfo ? decodeBoard(new Uint8Array(boardInfo.data)) : [];
    let livePrice: bigint | null = null;
    if (duel && duel.priceSource === 1 && FEEDS[duel.asset]) {
      const feed = await er.getAccountInfo(FEEDS[duel.asset]);
      if (feed) livePrice = readFeedPrice(new Uint8Array(feed.data), Math.floor(Date.now() / 1000));
    }
    const [balA, balB] = await Promise.all([
      tokenBalance(base, a).catch(() => 0n),
      tokenBalance(base, b).catch(() => 0n),
    ]);
    patch({ duel, board, livePrice, balA, balB });
    return duel;
  }, [patch]);

  useEffect(() => {
    const { a, b } = practicePair();
    keys.current = { a, b };
    let cancelled = false;

    (async () => {
      const base = baseConnection();
      patch({
        fundA: a.publicKey.toBase58(),
        fundB: b.publicKey.toBase58(),
        note: "Checking the program, then asking devnet for a little SOL.",
      });
      if (!(await programIsLive(base))) {
        patch({
          phase: "blocked",
          error:
            "The program is not on devnet yet. A person needs to fund a deployer wallet at faucet.solana.com and run scripts/deploy-devnet.sh. The faucet asks for a captcha, so this page cannot do that step.",
        });
        return;
      }
      const saved = loadPracticeDuel();
      if (saved !== null) {
        const existing = await base.getAccountInfo(duelPda(saved));
        const status = existing && existing.data.length > 88 ? existing.data[88] : null;
        if (existing && status !== null && status !== 5 && status !== 6) {
          if (cancelled) return;
          const duel = await refresh(saved, a.publicKey, b.publicKey);
          const live = duel?.status === 4;
          patch({
            phase: live ? "live" : "revealing",
            nonce: saved,
            note: live
              ? "Restored the live practice round in this browser."
              : "Restored the practice table in this browser. Refund returns the play tokens if the round never went live.",
          });
          if (live) {
            poll.current = window.setInterval(() => {
              refresh(saved, a.publicKey, b.publicKey).catch(() => undefined);
            }, 1500);
          }
          return;
        }
        clearPracticeDuel();
      }
      try {
        await airdrop(base, a.publicKey);
        await airdrop(base, b.publicKey);
      } catch {
        patch({
          phase: "funding",
          error:
            "Devnet would not airdrop SOL. Open the faucet links, fund both practice wallets, then press Check balances.",
        });
        return;
      }
      if (cancelled) return;
      await runSetup(a, b);
    })().catch((err: unknown) => {
      patch({ phase: "blocked", error: err instanceof Error ? err.message : String(err) });
    });

    return () => {
      cancelled = true;
      if (poll.current) window.clearInterval(poll.current);
    };
    // keys are created once for this mount
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);

  async function runSetup(a: Keypair, b: Keypair) {
    const base = baseConnection();
    const er = erConnection();
    patch({ phase: "preparing", error: "", note: "Minting play tokens and opening the table." });
    await ensureWorld(a);
    await send(base, a.publicKey, [faucetIx(a.publicKey)], [a]);
    await send(base, b.publicKey, [faucetIx(b.publicKey)], [b]);
    const nonce = randomNonce();
    savePracticeDuel(nonce);
    await send(base, a.publicKey, [createDuelIx(a.publicKey, nonce)], [a]);
    await send(base, b.publicKey, [joinDuelIx(b.publicKey, nonce)], [b]);
    patch({ phase: "revealing", nonce, note: "VRF is drawing the asset and the twist." });
    const seed = crypto.getRandomValues(new Uint8Array(1))[0];
    await send(base, a.publicKey, [requestRandomnessIx(a.publicKey, nonce, seed)], [a]);
    const ready = await waitFor(async () => {
      const duel = await refresh(nonce, a.publicKey, b.publicKey);
      if (duel?.status === 6) throw new Error("This duel was cancelled.");
      return duel && drawn(duel.status) ? duel : null;
    }, 40_000);
    if (!ready) throw new Error("The VRF callback did not land in time. Try the practice duel again.");
    patch({ phase: "delegating", note: "Handing the round to the Asia ephemeral rollup." });
    await send(base, a.publicKey, [delegateIx(a.publicKey, nonce)], [a]);
    await sleep(2500);
    const feed = FEEDS[ready.asset];
    await send(er, a.publicKey, [armIx(a.publicKey, nonce, feed)], [a]);
    patch({ phase: "live", note: "You are on the rollup. Click long, short, or flat for either seat." });
    await refresh(nonce, a.publicKey, b.publicKey);
    poll.current = window.setInterval(() => {
      refresh(nonce, a.publicKey, b.publicKey).catch(() => undefined);
    }, 1500);
  }

  async function resumeAfterFunding() {
    const pair = keys.current;
    if (!pair) return;
    const base = baseConnection();
    const [lamA, lamB] = await Promise.all([
      base.getBalance(pair.a.publicKey),
      base.getBalance(pair.b.publicKey),
    ]);
    if (lamA < 50_000_000 || lamB < 50_000_000) {
      patch({ error: "Both wallets still need at least 0.05 SOL." });
      return;
    }
    patch({ error: "", phase: "preparing" });
    try {
      await runSetup(pair.a, pair.b);
    } catch (err) {
      patch({ phase: "blocked", error: err instanceof Error ? err.message : String(err) });
    }
  }

  async function play(which: "a" | "b", side: number) {
    const pair = keys.current;
    if (!pair || state.nonce === null || !state.duel) return;
    const kp = which === "a" ? pair.a : pair.b;
    const feed = state.duel.priceSource === 1 ? FEEDS[state.duel.asset] : undefined;
    try {
      await send(erConnection(), kp.publicKey, [moveIx(kp.publicKey, state.nonce, side, feed)], [kp]);
      await refresh(state.nonce, pair.a.publicKey, pair.b.publicKey);
    } catch (err) {
      patch({ error: err instanceof Error ? err.message : String(err) });
    }
  }

  async function refund() {
    const pair = keys.current;
    if (!pair || state.nonce === null || !state.duel) return;
    const base = baseConnection();
    const duelKey = duelPda(state.nonce);
    try {
      const info = await base.getAccountInfo(duelKey);
      const delegated =
        info !== null &&
        info.owner.toBase58() === "DELeGGvXpWV2fqJUhqcF5ZSYMS4JTLjteaAMARRSaeSh";
      if (delegated) {
        patch({ note: "Bringing the unstarted round back from the rollup." });
        await send(
          erConnection(),
          pair.a.publicKey,
          [recallIx(pair.a.publicKey, state.nonce)],
          [pair.a],
        );
        const back = await waitFor(async () => {
          const again = await base.getAccountInfo(duelKey);
          return again && again.owner.equals(PROGRAM_ID) ? true : null;
        }, 60_000);
        if (!back) throw new Error("The round is still on the rollup. Try the refund again.");
      }
      await send(
        base,
        pair.a.publicKey,
        [cancelIx(pair.a.publicKey, state.nonce, state.duel.playerA, state.duel.playerB)],
        [pair.a],
      );
      await refresh(state.nonce, pair.a.publicKey, pair.b.publicKey);
      clearPracticeDuel();
      patch({ phase: "done", note: "Stakes refunded. These are devnet practice tokens." });
    } catch (err) {
      patch({ error: err instanceof Error ? err.message : String(err) });
    }
  }

  async function finish() {
    const pair = keys.current;
    if (!pair || state.nonce === null || !state.duel) return;
    patch({ phase: "settling", note: "Committing the round back to Solana." });
    if (poll.current) window.clearInterval(poll.current);
    const feed = state.duel.priceSource === 1 ? FEEDS[state.duel.asset] : undefined;
    try {
      await send(
        erConnection(),
        pair.a.publicKey,
        [settleIx(pair.a.publicKey, state.nonce, feed)],
        [pair.a],
      );
      const settled = await waitFor(async () => {
        const duel = await refresh(state.nonce!, pair.a.publicKey, pair.b.publicKey);
        return duel && duel.status === 5 ? duel : null;
      }, 60_000);
      if (!settled) throw new Error("The commit has not landed on devnet yet. Press Claim in a moment.");
      await send(
        baseConnection(),
        pair.a.publicKey,
        [claimIx(pair.a.publicKey, state.nonce, settled.playerA, settled.playerB)],
        [pair.a],
      );
      await refresh(state.nonce, pair.a.publicKey, pair.b.publicKey);
      clearPracticeDuel();
      patch({ phase: "done", note: "Pot paid. The season board is updated." });
    } catch (err) {
      patch({ phase: "live", error: err instanceof Error ? err.message : String(err) });
    }
  }

  return (
    <section>
      <button className="texty" onClick={onBack}>
        Back
      </button>
      <p className="meta">Devnet practice wallets and the open table stay in this browser. They are not mainnet keys.</p>
      <Pit
        state={state}
        onMove={play}
        onSettle={() => finish()}
        onCancel={() => refund()}
        onRecheck={() => resumeAfterFunding()}
      />
    </section>
  );
}

function WalletTable({ onBack }: { onBack: () => void }) {
  const wallet = useWallet();
  const [state, setState] = useState<TableState>(empty);
  const [joinNonce, setJoinNonce] = useState("");
  const [seat, setSeat] = useState<"a" | "b">("a");
  const patch = useCallback((partial: Partial<TableState>) => {
    setState((prev) => ({ ...prev, ...partial }));
  }, []);

  async function withWallet(ixs: Parameters<typeof send>[2], connection = baseConnection()) {
    if (!wallet.publicKey || !wallet.signTransaction) throw new Error("Connect a devnet wallet first.");
    const payer = wallet.publicKey;
    await send(connection, payer, ixs, [], async (tx: Transaction) => {
      return wallet.signTransaction!(tx);
    });
  }

  async function prepare() {
    if (!wallet.publicKey) return;
    const base = baseConnection();
    if (!(await programIsLive(base))) {
      patch({
        phase: "blocked",
        error: "The program is not on devnet yet. See the README deploy steps.",
      });
      return;
    }
    patch({ phase: "preparing", error: "", note: "Minting play tokens to your wallet." });
    try {
      const config = await base.getAccountInfo(configPda());
      if (!config) await withWallet([initializeIx(wallet.publicKey)]);
      await withWallet([faucetIx(wallet.publicKey)]);
      const bal = await tokenBalance(base, wallet.publicKey);
      patch({ phase: "home", balA: bal, note: "You have play tokens. Create a table or join one." });
    } catch (err) {
      patch({ phase: "blocked", error: err instanceof Error ? err.message : String(err) });
    }
  }

  async function create() {
    if (!wallet.publicKey) return;
    const nonce = randomNonce();
    patch({ phase: "preparing", nonce, note: "Creating the duel. Share the code." });
    try {
      await withWallet([createDuelIx(wallet.publicKey, nonce)]);
      setSeat("a");
      patch({
        phase: "revealing",
        note: "Waiting for a second player. They join with this code, then you can draw.",
      });
      const info = await baseConnection().getAccountInfo(duelPda(nonce));
      if (info) patch({ duel: decodeDuel(new Uint8Array(info.data)) });
    } catch (err) {
      patch({ error: err instanceof Error ? err.message : String(err) });
    }
  }

  async function join() {
    if (!wallet.publicKey) return;
    let nonce: bigint;
    try {
      nonce = BigInt(joinNonce.trim());
    } catch {
      patch({ error: "The duel code is a number." });
      return;
    }
    try {
      await withWallet([joinDuelIx(wallet.publicKey, nonce)]);
      setSeat("b");
      const info = await baseConnection().getAccountInfo(duelPda(nonce));
      patch({
        phase: "revealing",
        nonce,
        note: "You are in. Either player can draw the round.",
        duel: info ? decodeDuel(new Uint8Array(info.data)) : null,
      });
    } catch (err) {
      patch({ error: err instanceof Error ? err.message : String(err) });
    }
  }

  async function draw() {
    if (!wallet.publicKey || state.nonce === null) return;
    const seed = crypto.getRandomValues(new Uint8Array(1))[0];
    try {
      await withWallet([requestRandomnessIx(wallet.publicKey, state.nonce, seed)]);
      patch({ note: "Waiting for the VRF callback." });
      const ready = await waitFor(async () => {
        const info = await baseConnection().getAccountInfo(duelPda(state.nonce!));
        if (!info) return null;
        const duel = decodeDuel(new Uint8Array(info.data));
        if (duel.status === 6) throw new Error("This duel was cancelled.");
        return drawn(duel.status) ? duel : null;
      }, 40_000);
      if (!ready) {
        patch({ error: "The draw has not landed yet. Press Draw twist again in a moment." });
        return;
      }
      patch({ duel: ready, note: `${ASSETS[ready.asset] ?? "Asset"} is drawn. Delegate and arm when you are both here.` });
    } catch (err) {
      patch({ error: err instanceof Error ? err.message : String(err) });
    }
  }

  async function delegateAndArm() {
    if (!wallet.publicKey || state.nonce === null || !state.duel) return;
    const er = erConnection();
    try {
      await withWallet([delegateIx(wallet.publicKey, state.nonce)]);
      await sleep(2500);
      const info = await baseConnection().getAccountInfo(duelPda(state.nonce));
      const drawn = info ? decodeDuel(new Uint8Array(info.data)) : state.duel;
      const feed = FEEDS[drawn.asset];
      if (!feed) throw new Error("The round has no asset yet. Wait for the draw, then arm.");
      await withWallet([armIx(wallet.publicKey, state.nonce, feed)], er);
      const live = await er.getAccountInfo(duelPda(state.nonce));
      patch({
        phase: "live",
        duel: live ? decodeDuel(new Uint8Array(live.data)) : drawn,
        note: "Round is live on the rollup.",
      });
    } catch (err) {
      patch({ error: err instanceof Error ? err.message : String(err) });
    }
  }

  async function play(side: number) {
    if (!wallet.publicKey || state.nonce === null) return;
    const feed = state.duel && state.duel.priceSource === 1 ? FEEDS[state.duel.asset] : undefined;
    try {
      await withWallet([moveIx(wallet.publicKey, state.nonce, side, feed)], erConnection());
      const info = await erConnection().getAccountInfo(duelPda(state.nonce));
      if (info) patch({ duel: decodeDuel(new Uint8Array(info.data)) });
    } catch (err) {
      patch({ error: err instanceof Error ? err.message : String(err) });
    }
  }

  async function refundWallet() {
    if (!wallet.publicKey || state.nonce === null || !state.duel) return;
    const base = baseConnection();
    const duelKey = duelPda(state.nonce);
    try {
      const info = await base.getAccountInfo(duelKey);
      const delegated =
        info !== null &&
        info.owner.toBase58() === "DELeGGvXpWV2fqJUhqcF5ZSYMS4JTLjteaAMARRSaeSh";
      if (delegated) {
        await withWallet([recallIx(wallet.publicKey, state.nonce)], erConnection());
        const back = await waitFor(async () => {
          const again = await base.getAccountInfo(duelKey);
          return again && again.owner.equals(PROGRAM_ID) ? true : null;
        }, 60_000);
        if (!back) throw new Error("The round is still on the rollup. Try the refund again.");
      }
      await withWallet([
        cancelIx(wallet.publicKey, state.nonce, state.duel.playerA, state.duel.playerB),
      ]);
      const after = await base.getAccountInfo(duelKey);
      patch({
        phase: "done",
        note: "Refund sent.",
        duel: after ? decodeDuel(new Uint8Array(after.data)) : state.duel,
      });
    } catch (err) {
      patch({ error: err instanceof Error ? err.message : String(err) });
    }
  }

  async function finish() {
    if (!wallet.publicKey || state.nonce === null || !state.duel) return;
    const feed = state.duel.priceSource === 1 ? FEEDS[state.duel.asset] : undefined;
    try {
      await withWallet([settleIx(wallet.publicKey, state.nonce, feed)], erConnection());
      patch({ note: "Settle sent. When the account is back on devnet, claim the pot." });
    } catch (err) {
      patch({ error: err instanceof Error ? err.message : String(err) });
    }
  }

  async function claim() {
    if (!wallet.publicKey || state.nonce === null || !state.duel) return;
    try {
      await withWallet([
        claimIx(wallet.publicKey, state.nonce, state.duel.playerA, state.duel.playerB),
      ]);
      patch({ phase: "done", note: "Claimed." });
    } catch (err) {
      patch({ error: err instanceof Error ? err.message : String(err) });
    }
  }

  return (
    <section>
      <button className="texty" onClick={onBack}>
        Back
      </button>
      <div className="wallet-tools">
        <button onClick={prepare}>Get play tokens</button>
        <button onClick={create}>Create duel</button>
        <label>
          Join code
          <input value={joinNonce} onChange={(e) => setJoinNonce(e.target.value)} inputMode="numeric" />
        </label>
        <button onClick={join}>Join</button>
        <button onClick={draw}>Draw twist</button>
        <button onClick={delegateAndArm}>Delegate and arm</button>
        <button onClick={claim}>Claim</button>
        <button onClick={refundWallet}>Refund</button>
      </div>
      {state.nonce !== null && <p className="code">Duel code {state.nonce.toString()}</p>}
      <p className="note">{state.note}</p>
      {state.error && <p className="error">{state.error}</p>}
      {state.duel && (
        <Pit
          state={{ ...state, phase: state.phase === "home" ? "live" : state.phase }}
          onMove={(_seat, side) => {
            void _seat;
            play(side);
          }}
          onSettle={finish}
          onCancel={() => refundWallet()}
          singleSeat={seat}
        />
      )}
    </section>
  );
}

function Pit({
  state,
  onMove,
  onSettle,
  onCancel,
  onRecheck,
  singleSeat,
}: {
  state: TableState;
  onMove: (who: "a" | "b", side: number) => void;
  onSettle: () => void;
  onCancel?: () => void;
  onRecheck?: () => void;
  singleSeat?: "a" | "b";
}) {
  const duel = state.duel;
  const [now, setNow] = useState(() => Math.floor(Date.now() / 1000));
  useEffect(() => {
    const id = window.setInterval(() => setNow(Math.floor(Date.now() / 1000)), 250);
    return () => window.clearInterval(id);
  }, []);
  const end = duel ? Number(duel.endTs) : 0;
  const left = duel && duel.status === 4 ? Math.max(0, end - now) : null;
  const canSettle = left === 0;

  return (
    <div className="pit">
      <p className="note">{state.note}</p>
      {state.error && <p className="error">{state.error}</p>}
      {state.phase === "funding" && state.fundA && (
        <div className="fund">
          <p>Fund both practice wallets with devnet SOL, then check again.</p>
          <p>
            <a href={faucetUrl(state.fundA)} target="_blank" rel="noreferrer">
              Faucet for seat A
            </a>
            <span className="mono">{state.fundA}</span>
          </p>
          <p>
            <a href={faucetUrl(state.fundB)} target="_blank" rel="noreferrer">
              Faucet for seat B
            </a>
            <span className="mono">{state.fundB}</span>
          </p>
          {onRecheck && (
            <button className="primary" onClick={onRecheck}>
              Check balances
            </button>
          )}
        </div>
      )}
      {state.phase === "blocked" && (
        <p className="mono small">Program {PROGRAM_ID.toBase58()}</p>
      )}
      {duel && (
        <>
          <div className="board-top">
            <div>
              <p className="eyebrow">{STATUSES[duel.status] ?? "Unknown"}</p>
              <h2>
                {duel.status === 6
                  ? "Cancelled"
                  : drawn(duel.status)
                    ? ASSETS[duel.asset] ?? "Asset"
                    : "Drawing"}
                {duel.status !== 6 && <span> / USD</span>}
              </h2>
            </div>
            <div className="clock" data-hot={left !== null && left <= 10}>
              {left === null ? "—" : formatClock(left)}
            </div>
            {drawn(duel.status) && <Twist name={TWISTS[duel.twist] ?? "Twist"} />}
          </div>
          <Tape duel={duel} now={now} livePrice={state.livePrice} />
          <div className="seats">
            <Seat
              label="Seat A"
              who={duel.playerA}
              pos={duel.posA}
              pnl={duel.pnlA}
              moves={duel.movesA}
              balance={state.balA}
              winner={duel.status === 5 && duel.winner.equals(duel.playerA)}
              onMove={singleSeat && singleSeat !== "a" ? undefined : (side) => onMove("a", side)}
              live={state.phase === "live" || duel.status === 4}
            />
            <Seat
              label="Seat B"
              who={duel.playerB}
              pos={duel.posB}
              pnl={duel.pnlB}
              moves={duel.movesB}
              balance={state.balB}
              winner={duel.status === 5 && duel.winner.equals(duel.playerB)}
              onMove={singleSeat && singleSeat !== "b" ? undefined : (side) => onMove("b", side)}
              live={state.phase === "live" || duel.status === 4}
            />
          </div>
          {state.phase === "live" && (
            <button className="primary" disabled={!canSettle} onClick={onSettle}>
              {canSettle ? "Settle and pay the pot" : "Settle unlocks at 0:00"}
            </button>
          )}
          {onCancel && duel.status < 4 && (
            <button onClick={onCancel}>Refund play tokens</button>
          )}
          {duel.status === 5 && (
            <p className="result">
              {emptyKey(duel.winner)
                ? "Tie. Both stakes go home."
                : `${shortKey(duel.winner)} takes the pot.`}
            </p>
          )}
          {duel.status === 6 && <p className="result">Cancelled. The play-token stakes were refunded.</p>}
          <p className="source">
            {duel.priceSource === 1
              ? "Scoring against the MagicBlock Pyth Lazer feed on the rollup."
              : duel.priceSource === 2
                ? "Pyth was not fresh, so this round uses the recorded tape committed with the VRF draw."
                : "Price source locks when the round arms."}
          </p>
        </>
      )}
      {state.board.length > 0 && (
        <div className="ladder">
          <h3>Season board</h3>
          <ol>
            {state.board.map((row) => (
              <li key={row.player.toBase58()}>
                <span>{shortKey(row.player)}</span>
                <span>
                  {row.wins} wins · {row.duels} duels
                </span>
                <span className="mono">{row.netPnl.toString()}</span>
              </li>
            ))}
          </ol>
        </div>
      )}
    </div>
  );
}

function Seat({
  label,
  who,
  pos,
  pnl,
  moves,
  balance,
  winner,
  onMove,
  live,
}: {
  label: string;
  who: PublicKey;
  pos: number;
  pnl: bigint;
  moves: number;
  balance: bigint;
  winner: boolean;
  onMove?: (side: number) => void;
  live: boolean;
}) {
  return (
    <article className={winner ? "seat win" : "seat"}>
      <header>
        <h3>{label}</h3>
        <span className="mono">{emptyKey(who) ? "open" : shortKey(who)}</span>
      </header>
      <p className="pnl">{pnl.toString()}</p>
      <p className="meta">
        {SIDES[pos] ?? "Flat"} · {moves} moves · {tokens(balance)} DUEL
      </p>
      {onMove && live && (
        <div className="moves">
          <button onClick={() => onMove(1)}>Long</button>
          <button onClick={() => onMove(0)}>Flat</button>
          <button onClick={() => onMove(2)}>Short</button>
        </div>
      )}
    </article>
  );
}

function Twist({ name }: { name: string }) {
  return <div className="stamp">{name}</div>;
}

function Tape({
  duel,
  now,
  livePrice,
}: {
  duel: DuelView;
  now: number;
  livePrice: bigint | null;
}) {
  const width = 520;
  const height = 120;
  const values = duel.tape.map((n) => Number(n));
  const min = Math.min(...values);
  const max = Math.max(...values);
  const span = Math.max(1, max - min);
  const points = values
    .map((v, i) => {
      const x = (i / (values.length - 1)) * width;
      const y = height - ((v - min) / span) * (height - 16) - 8;
      return `${x},${y}`;
    })
    .join(" ");
  const elapsed = duel.startTs > 0n ? Math.min(Number(duel.duration), Math.max(0, now - Number(duel.startTs))) : 0;
  const cursor = duel.duration > 0n ? (elapsed / Number(duel.duration)) * width : 0;
  const label =
    duel.priceSource === 1 && livePrice !== null
      ? `$${usdFromRaw(livePrice)}`
      : duel.priceSource === 2
        ? `${duel.lastPrice.toString()} ticks`
        : "waiting";
  return (
    <figure className="tape">
      <svg viewBox={`0 0 ${width} ${height}`} role="img" aria-label="Round price path">
        <polyline points={points} />
        {duel.status === 4 && <line x1={cursor} x2={cursor} y1={0} y2={height} />}
      </svg>
      <figcaption>{label}</figcaption>
    </figure>
  );
}

function formatClock(seconds: number) {
  const m = Math.floor(seconds / 60);
  const s = seconds % 60;
  return `${m}:${s.toString().padStart(2, "0")}`;
}

function sleep(ms: number) {
  return new Promise((resolve) => setTimeout(resolve, ms));
}

async function waitFor<T>(fn: () => Promise<T | null>, ms: number): Promise<T | null> {
  const start = Date.now();
  while (Date.now() - start < ms) {
    const value = await fn();
    if (value) return value;
    await sleep(1500);
  }
  return null;
}
