import { readFileSync } from "node:fs";
import { Connection, Keypair, PublicKey, SystemProgram, Transaction, TransactionInstruction } from "@solana/web3.js";

const PROGRAM_ID = new PublicKey("G238HbjUaDVSTtHumZK4KsK97LgHha3fq1h62mmdzXVz");
const TOKEN_PROGRAM = new PublicKey("TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA");
const url = process.env.SOLANA_CLUSTER || "https://api.devnet.solana.com";
const walletPath = process.env.ANCHOR_WALLET || `${process.env.HOME}/.config/solana/id.json`;

const secret = Uint8Array.from(JSON.parse(readFileSync(walletPath, "utf8")));
const payer = Keypair.fromSecretKey(secret);
const connection = new Connection(url, "confirmed");

function pda(seed) {
  return PublicKey.findProgramAddressSync([Buffer.from(seed)], PROGRAM_ID)[0];
}

const config = pda("config");
const existing = await connection.getAccountInfo(config);
if (existing) {
  console.log("Already initialized", config.toBase58());
  process.exit(0);
}

const ix = new TransactionInstruction({
  programId: PROGRAM_ID,
  keys: [
    { pubkey: payer.publicKey, isSigner: true, isWritable: true },
    { pubkey: config, isSigner: false, isWritable: true },
    { pubkey: pda("mint"), isSigner: false, isWritable: true },
    { pubkey: pda("board"), isSigner: false, isWritable: true },
    { pubkey: TOKEN_PROGRAM, isSigner: false, isWritable: false },
    { pubkey: SystemProgram.programId, isSigner: false, isWritable: false },
  ],
  data: Buffer.from([175, 175, 109, 31, 13, 152, 155, 237, 0]),
});

const { blockhash, lastValidBlockHeight } = await connection.getLatestBlockhash("confirmed");
const tx = new Transaction({ feePayer: payer.publicKey, blockhash, lastValidBlockHeight }).add(ix);
tx.sign(payer);
const sig = await connection.sendRawTransaction(tx.serialize(), { skipPreflight: true });
await connection.confirmTransaction({ signature: sig, blockhash, lastValidBlockHeight }, "confirmed");
console.log("Initialized", sig);
console.log("Mint", pda("mint").toBase58());
