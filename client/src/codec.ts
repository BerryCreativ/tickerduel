import { PublicKey } from "@solana/web3.js";

export const ASSETS = ["SOL", "BTC", "ETH", "JUP"] as const;
export const TWISTS = ["Clean tape", "2× round", "Reverse round", "Sudden death"] as const;
export const SIDES = ["Flat", "Long", "Short"] as const;
export const STATUSES = [
  "Waiting",
  "Joined",
  "Drawing",
  "Ready",
  "Live",
  "Settled",
  "Cancelled",
] as const;

export type DuelView = {
  nonce: bigint;
  playerA: PublicKey;
  playerB: PublicKey;
  stake: bigint;
  status: number;
  asset: number;
  twist: number;
  priceSource: number;
  posA: number;
  posB: number;
  posted: number;
  paid: number;
  movesA: number;
  movesB: number;
  createdTs: bigint;
  startTs: bigint;
  endTs: bigint;
  duration: bigint;
  pnlA: bigint;
  pnlB: bigint;
  lastPrice: bigint;
  winner: PublicKey;
  tape: bigint[];
};

export type BoardRow = {
  player: PublicKey;
  wins: number;
  duels: number;
  netPnl: bigint;
};

class Reader {
  private view: DataView;
  private o = 8;

  constructor(data: Uint8Array) {
    this.view = new DataView(data.buffer, data.byteOffset, data.byteLength);
  }

  u8() {
    const v = this.view.getUint8(this.o);
    this.o += 1;
    return v;
  }

  u32() {
    const v = this.view.getUint32(this.o, true);
    this.o += 4;
    return v;
  }

  u64() {
    const v = this.view.getBigUint64(this.o, true);
    this.o += 8;
    return v;
  }

  i64() {
    const v = this.view.getBigInt64(this.o, true);
    this.o += 8;
    return v;
  }

  pubkey() {
    const bytes = new Uint8Array(this.view.buffer, this.view.byteOffset + this.o, 32);
    this.o += 32;
    return new PublicKey(bytes);
  }
}

export function decodeDuel(data: Uint8Array): DuelView {
  const r = new Reader(data);
  const nonce = r.u64();
  const playerA = r.pubkey();
  const playerB = r.pubkey();
  const stake = r.u64();
  const status = r.u8();
  const asset = r.u8();
  const twist = r.u8();
  const priceSource = r.u8();
  const posA = r.u8();
  const posB = r.u8();
  r.u8();
  const posted = r.u8();
  const paid = r.u8();
  const movesA = r.u32();
  const movesB = r.u32();
  const createdTs = r.i64();
  const startTs = r.i64();
  const endTs = r.i64();
  const duration = r.i64();
  r.i64();
  r.i64();
  const pnlA = r.i64();
  const pnlB = r.i64();
  const lastPrice = r.i64();
  const winner = r.pubkey();
  const tape: bigint[] = [];
  for (let i = 0; i < 13; i++) tape.push(r.i64());
  return {
    nonce,
    playerA,
    playerB,
    stake,
    status,
    asset,
    twist,
    priceSource,
    posA,
    posB,
    posted,
    paid,
    movesA,
    movesB,
    createdTs,
    startTs,
    endTs,
    duration,
    pnlA,
    pnlB,
    lastPrice,
    winner,
    tape,
  };
}

export function decodeBoard(data: Uint8Array): BoardRow[] {
  const r = new Reader(data);
  const rows: BoardRow[] = [];
  for (let i = 0; i < 8; i++) {
    const player = r.pubkey();
    const wins = r.u32();
    const duels = r.u32();
    const netPnl = r.i64();
    if (!player.equals(PublicKey.default)) {
      rows.push({ player, wins, duels, netPnl });
    }
  }
  return rows;
}

export function tokens(raw: bigint | number): string {
  const n = Number(raw) / 1_000_000;
  return n.toLocaleString(undefined, { maximumFractionDigits: 2 });
}

export function usdFromRaw(raw: bigint): string {
  const n = Number(raw) / 1e8;
  if (!Number.isFinite(n)) return "—";
  return n.toLocaleString(undefined, { maximumFractionDigits: 2 });
}

export function shortKey(key: PublicKey): string {
  const s = key.toBase58();
  return `${s.slice(0, 4)}…${s.slice(-4)}`;
}

export function emptyKey(key: PublicKey): boolean {
  return key.equals(PublicKey.default);
}
