import { getAssociatedTokenAddressSync } from "@solana/spl-token";
import {
  Connection,
  Keypair,
  PublicKey,
  SystemProgram,
  Transaction,
  TransactionInstruction,
} from "@solana/web3.js";

export const PROGRAM_ID = new PublicKey("G238HbjUaDVSTtHumZK4KsK97LgHha3fq1h62mmdzXVz");
export const BASE_URL = "https://api.devnet.solana.com";
export const ER_URL = "https://devnet-as.magicblock.app";
export const ER_WS = "wss://devnet-as.magicblock.app";
export const ER_VALIDATOR = new PublicKey("MAS1Dt9qreoRMQ14YQuhg8UTZMMzDdKhmkZMECCzk57");
export const VRF_QUEUE = new PublicKey("Cuj97ggrhhidhbu39TijNVqE74xvKJ69gDervRUXAxGh");
export const VRF_PROGRAM = new PublicKey("Vrf1RNUjXmQGjmQrQLvJHs9SNkvDJEsRVFPkfSQUwGz");
export const DELEGATION_PROGRAM = new PublicKey("DELeGGvXpWV2fqJUhqcF5ZSYMS4JTLjteaAMARRSaeSh");
export const MAGIC_PROGRAM = new PublicKey("Magic11111111111111111111111111111111111111");
export const MAGIC_CONTEXT = new PublicKey("MagicContext1111111111111111111111111111111");
export const SLOT_HASHES = new PublicKey("SysvarS1otHashes111111111111111111111111111");
export const TOKEN_PROGRAM = new PublicKey("TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA");
export const ATA_PROGRAM = new PublicKey("ATokenGPvbdGVxr1b2hvZbsiqW5xWH25efTNsLJA8knL");

export const FEEDS = [
  new PublicKey("ENYwebBThHzmzwPLAQvCucUTsjyfBSZdD9ViXksS4jPu"),
  new PublicKey("71wtTRDY8Gxgw56bXFt2oc6qeAbTxzStdNiC425Z51sr"),
  new PublicKey("5vaYr1hpv8yrSpu8w3K95x22byYxUJCCNCSYJtqVWPvG"),
  new PublicKey("G2kZYbT2e2qig54RH8FY6G5ihq1QsxTZsNVuAZMV7AW2"),
] as const;

const DISC = {
  initialize: [175, 175, 109, 31, 13, 152, 155, 237],
  faucet: [0, 98, 59, 30, 144, 142, 113, 12],
  createDuel: [49, 28, 93, 11, 75, 242, 69, 165],
  joinDuel: [7, 247, 76, 103, 101, 139, 254, 61],
  requestRandomness: [213, 5, 173, 166, 37, 236, 31, 18],
  delegate: [90, 147, 75, 178, 85, 88, 4, 137],
  arm: [230, 51, 249, 116, 166, 65, 21, 70],
  makeMove: [78, 77, 152, 203, 222, 211, 208, 233],
  settle: [175, 42, 185, 87, 144, 131, 102, 212],
  claim: [62, 198, 214, 193, 213, 159, 108, 210],
  cancel: [232, 219, 223, 41, 219, 236, 220, 190],
  recall: [116, 112, 101, 191, 131, 230, 83, 84],
} as const;

export const STAKE = 10_000_000n;
const FAUCET = "https://faucet.solana.com";

export function baseConnection() {
  return new Connection(BASE_URL, "confirmed");
}

export function erConnection() {
  return new Connection(ER_URL, { commitment: "confirmed", wsEndpoint: ER_WS });
}

function u64(n: bigint) {
  const b = Buffer.alloc(8);
  b.writeBigUInt64LE(n);
  return b;
}

function data(disc: readonly number[], rest?: Buffer) {
  return rest ? Buffer.concat([Buffer.from(disc), rest]) : Buffer.from(disc);
}

function ix(keys: { pubkey: PublicKey; isSigner: boolean; isWritable: boolean }[], bytes: Buffer) {
  return new TransactionInstruction({ programId: PROGRAM_ID, keys, data: bytes });
}

export function configPda() {
  return PublicKey.findProgramAddressSync([Buffer.from("config")], PROGRAM_ID)[0];
}
export function mintPda() {
  return PublicKey.findProgramAddressSync([Buffer.from("mint")], PROGRAM_ID)[0];
}
export function boardPda() {
  return PublicKey.findProgramAddressSync([Buffer.from("board")], PROGRAM_ID)[0];
}
export function duelPda(nonce: bigint) {
  return PublicKey.findProgramAddressSync([Buffer.from("duel"), u64(nonce)], PROGRAM_ID)[0];
}
export function playerPda(player: PublicKey) {
  return PublicKey.findProgramAddressSync([Buffer.from("player"), player.toBuffer()], PROGRAM_ID)[0];
}
export function programIdentity() {
  return PublicKey.findProgramAddressSync([Buffer.from("identity")], PROGRAM_ID)[0];
}
export function ata(owner: PublicKey, mint: PublicKey) {
  return getAssociatedTokenAddressSync(mint, owner, true);
}

export async function send(
  connection: Connection,
  feePayer: PublicKey,
  ixs: TransactionInstruction[],
  signers: Keypair[],
  signExtra?: (tx: Transaction) => Promise<Transaction>,
) {
  const { blockhash, lastValidBlockHeight } = await connection.getLatestBlockhash("confirmed");
  const tx = new Transaction({ feePayer, blockhash, lastValidBlockHeight });
  tx.add(...ixs);
  if (signExtra) {
    const signed = await signExtra(tx);
    signed.partialSign(...signers);
    const sig = await connection.sendRawTransaction(signed.serialize(), { skipPreflight: true });
    await connection.confirmTransaction({ signature: sig, blockhash, lastValidBlockHeight }, "confirmed");
    return sig;
  }
  tx.sign(...signers);
  const sig = await connection.sendRawTransaction(tx.serialize(), { skipPreflight: true });
  await connection.confirmTransaction({ signature: sig, blockhash, lastValidBlockHeight }, "confirmed");
  return sig;
}

export async function programIsLive(connection: Connection) {
  const info = await connection.getAccountInfo(PROGRAM_ID);
  return info !== null && info.executable;
}

export async function airdrop(connection: Connection, who: PublicKey) {
  const sig = await connection.requestAirdrop(who, 1_000_000_000);
  const latest = await connection.getLatestBlockhash("confirmed");
  await connection.confirmTransaction(
    { signature: sig, blockhash: latest.blockhash, lastValidBlockHeight: latest.lastValidBlockHeight },
    "confirmed",
  );
}

export function faucetUrl(address: string) {
  return `${FAUCET}/?walletAddress=${address}&amount=2&cluster=devnet`;
}

export function initializeIx(payer: PublicKey) {
  return ix(
    [
      { pubkey: payer, isSigner: true, isWritable: true },
      { pubkey: configPda(), isSigner: false, isWritable: true },
      { pubkey: mintPda(), isSigner: false, isWritable: true },
      { pubkey: boardPda(), isSigner: false, isWritable: true },
      { pubkey: TOKEN_PROGRAM, isSigner: false, isWritable: false },
      { pubkey: SystemProgram.programId, isSigner: false, isWritable: false },
    ],
    data(DISC.initialize, Buffer.from([0])),
  );
}

export function faucetIx(player: PublicKey) {
  const mint = mintPda();
  return ix(
    [
      { pubkey: player, isSigner: true, isWritable: true },
      { pubkey: configPda(), isSigner: false, isWritable: true },
      { pubkey: mint, isSigner: false, isWritable: true },
      { pubkey: playerPda(player), isSigner: false, isWritable: true },
      { pubkey: ata(player, mint), isSigner: false, isWritable: true },
      { pubkey: TOKEN_PROGRAM, isSigner: false, isWritable: false },
      { pubkey: ATA_PROGRAM, isSigner: false, isWritable: false },
      { pubkey: SystemProgram.programId, isSigner: false, isWritable: false },
    ],
    data(DISC.faucet),
  );
}

export function createDuelIx(player: PublicKey, nonce: bigint, stake = STAKE) {
  const mint = mintPda();
  const duel = duelPda(nonce);
  const rest = Buffer.concat([u64(nonce), u64(stake)]);
  return ix(
    [
      { pubkey: player, isSigner: true, isWritable: true },
      { pubkey: configPda(), isSigner: false, isWritable: false },
      { pubkey: mint, isSigner: false, isWritable: false },
      { pubkey: duel, isSigner: false, isWritable: true },
      { pubkey: ata(duel, mint), isSigner: false, isWritable: true },
      { pubkey: ata(player, mint), isSigner: false, isWritable: true },
      { pubkey: TOKEN_PROGRAM, isSigner: false, isWritable: false },
      { pubkey: ATA_PROGRAM, isSigner: false, isWritable: false },
      { pubkey: SystemProgram.programId, isSigner: false, isWritable: false },
    ],
    data(DISC.createDuel, rest),
  );
}

export function joinDuelIx(player: PublicKey, nonce: bigint) {
  const mint = mintPda();
  const duel = duelPda(nonce);
  return ix(
    [
      { pubkey: player, isSigner: true, isWritable: true },
      { pubkey: configPda(), isSigner: false, isWritable: false },
      { pubkey: mint, isSigner: false, isWritable: false },
      { pubkey: duel, isSigner: false, isWritable: true },
      { pubkey: ata(duel, mint), isSigner: false, isWritable: true },
      { pubkey: ata(player, mint), isSigner: false, isWritable: true },
      { pubkey: TOKEN_PROGRAM, isSigner: false, isWritable: false },
      { pubkey: ATA_PROGRAM, isSigner: false, isWritable: false },
      { pubkey: SystemProgram.programId, isSigner: false, isWritable: false },
    ],
    data(DISC.joinDuel, u64(nonce)),
  );
}

export function requestRandomnessIx(payer: PublicKey, nonce: bigint, clientSeed: number) {
  return ix(
    [
      { pubkey: payer, isSigner: true, isWritable: true },
      { pubkey: duelPda(nonce), isSigner: false, isWritable: true },
      { pubkey: VRF_QUEUE, isSigner: false, isWritable: true },
      { pubkey: programIdentity(), isSigner: false, isWritable: false },
      { pubkey: VRF_PROGRAM, isSigner: false, isWritable: false },
      { pubkey: SLOT_HASHES, isSigner: false, isWritable: false },
      { pubkey: SystemProgram.programId, isSigner: false, isWritable: false },
    ],
    data(DISC.requestRandomness, Buffer.from([clientSeed & 0xff])),
  );
}

export function delegateIx(payer: PublicKey, nonce: bigint) {
  const duel = duelPda(nonce);
  const buffer = PublicKey.findProgramAddressSync(
    [Buffer.from("buffer"), duel.toBuffer()],
    PROGRAM_ID,
  )[0];
  const record = PublicKey.findProgramAddressSync(
    [Buffer.from("delegation"), duel.toBuffer()],
    DELEGATION_PROGRAM,
  )[0];
  const meta = PublicKey.findProgramAddressSync(
    [Buffer.from("delegation-metadata"), duel.toBuffer()],
    DELEGATION_PROGRAM,
  )[0];
  const instruction = ix(
    [
      { pubkey: payer, isSigner: true, isWritable: false },
      { pubkey: buffer, isSigner: false, isWritable: true },
      { pubkey: record, isSigner: false, isWritable: true },
      { pubkey: meta, isSigner: false, isWritable: true },
      { pubkey: duel, isSigner: false, isWritable: true },
      { pubkey: PROGRAM_ID, isSigner: false, isWritable: false },
      { pubkey: DELEGATION_PROGRAM, isSigner: false, isWritable: false },
      { pubkey: SystemProgram.programId, isSigner: false, isWritable: false },
    ],
    data(DISC.delegate, u64(nonce)),
  );
  instruction.keys.push({ pubkey: ER_VALIDATOR, isSigner: false, isWritable: false });
  return instruction;
}

export function armIx(player: PublicKey, nonce: bigint, feed?: PublicKey) {
  const instruction = ix(
    [
      { pubkey: player, isSigner: true, isWritable: false },
      { pubkey: duelPda(nonce), isSigner: false, isWritable: true },
    ],
    data(DISC.arm),
  );
  if (feed) instruction.keys.push({ pubkey: feed, isSigner: false, isWritable: false });
  return instruction;
}

export function moveIx(player: PublicKey, nonce: bigint, side: number, feed?: PublicKey) {
  const instruction = ix(
    [
      { pubkey: player, isSigner: true, isWritable: false },
      { pubkey: duelPda(nonce), isSigner: false, isWritable: true },
    ],
    data(DISC.makeMove, Buffer.from([side])),
  );
  if (feed) instruction.keys.push({ pubkey: feed, isSigner: false, isWritable: false });
  return instruction;
}

export function settleIx(payer: PublicKey, nonce: bigint, feed?: PublicKey) {
  const instruction = ix(
    [
      { pubkey: payer, isSigner: true, isWritable: true },
      { pubkey: duelPda(nonce), isSigner: false, isWritable: true },
      { pubkey: MAGIC_PROGRAM, isSigner: false, isWritable: false },
      { pubkey: MAGIC_CONTEXT, isSigner: false, isWritable: true },
    ],
    data(DISC.settle),
  );
  if (feed) instruction.keys.push({ pubkey: feed, isSigner: false, isWritable: false });
  return instruction;
}

export function claimIx(payer: PublicKey, nonce: bigint, playerA: PublicKey, playerB: PublicKey) {
  const mint = mintPda();
  const duel = duelPda(nonce);
  return ix(
    [
      { pubkey: payer, isSigner: true, isWritable: true },
      { pubkey: configPda(), isSigner: false, isWritable: false },
      { pubkey: boardPda(), isSigner: false, isWritable: true },
      { pubkey: duel, isSigner: false, isWritable: true },
      { pubkey: ata(duel, mint), isSigner: false, isWritable: true },
      { pubkey: ata(playerA, mint), isSigner: false, isWritable: true },
      { pubkey: ata(playerB, mint), isSigner: false, isWritable: true },
      { pubkey: playerPda(playerA), isSigner: false, isWritable: true },
      { pubkey: playerPda(playerB), isSigner: false, isWritable: true },
      { pubkey: mint, isSigner: false, isWritable: false },
      { pubkey: TOKEN_PROGRAM, isSigner: false, isWritable: false },
      { pubkey: SystemProgram.programId, isSigner: false, isWritable: false },
    ],
    data(DISC.claim),
  );
}

export function cancelIx(player: PublicKey, nonce: bigint, playerA: PublicKey, playerB: PublicKey) {
  const mint = mintPda();
  const duel = duelPda(nonce);
  return ix(
    [
      { pubkey: player, isSigner: true, isWritable: false },
      { pubkey: configPda(), isSigner: false, isWritable: false },
      { pubkey: duel, isSigner: false, isWritable: true },
      { pubkey: ata(duel, mint), isSigner: false, isWritable: true },
      { pubkey: ata(playerA, mint), isSigner: false, isWritable: true },
      { pubkey: ata(playerB, mint), isSigner: false, isWritable: true },
      { pubkey: mint, isSigner: false, isWritable: false },
      { pubkey: TOKEN_PROGRAM, isSigner: false, isWritable: false },
    ],
    data(DISC.cancel, u64(nonce)),
  );
}

export function recallIx(player: PublicKey, nonce: bigint) {
  return ix(
    [
      { pubkey: player, isSigner: true, isWritable: true },
      { pubkey: duelPda(nonce), isSigner: false, isWritable: true },
      { pubkey: MAGIC_PROGRAM, isSigner: false, isWritable: false },
      { pubkey: MAGIC_CONTEXT, isSigner: false, isWritable: true },
    ],
    data(DISC.recall),
  );
}

export async function tokenBalance(connection: Connection, owner: PublicKey) {
  const mint = mintPda();
  const account = ata(owner, mint);
  const info = await connection.getAccountInfo(account);
  if (!info || info.data.length < 72) return 0n;
  return info.data.readBigUInt64LE(64);
}

export function readFeedPrice(data: Uint8Array, nowSec: number): bigint | null {
  if (data.length < 101) return null;
  const view = new DataView(data.buffer, data.byteOffset, data.byteLength);
  const price = view.getBigInt64(73, true);
  const publish = view.getBigInt64(93, true);
  if (price <= 0n) return null;
  const age = BigInt(nowSec) - publish;
  if (age > 30n || age < -15n) return null;
  return price;
}
