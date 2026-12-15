use anchor_lang::prelude::*;
use anchor_spl::{
    associated_token::AssociatedToken,
    token::{self, Mint, Token, TokenAccount},
};
use ephemeral_rollups_sdk::anchor::{action, commit, delegate, ephemeral, vrf, vrf_callback};
use ephemeral_rollups_sdk::cpi::DelegateConfig;
use ephemeral_rollups_sdk::ephem::{CallHandler, MagicIntentBundleBuilder};
use ephemeral_rollups_sdk::vrf::{
    self,
    consts::program_identity_pubkey,
    instructions::{create_request_randomness_ix_const, RequestRandomnessParams},
    types::SerializableAccountMeta,
};
use ephemeral_rollups_sdk::{ActionArgs, ShortAccountMeta};

pub mod error;
pub mod logic;
pub mod price;
pub mod state;

use error::DuelError;
use logic::*;
use price::{feed_for_asset, read_feed_account};
use state::*;

declare_id!("G238HbjUaDVSTtHumZK4KsK97LgHha3fq1h62mmdzXVz");

/// Identity PDA this program signs VRF requests with. Bound to a const so the
/// derivation happens at compile time.
const PROGRAM_IDENTITY: Pubkey = program_identity_pubkey(&crate::ID);

/// `ActionArgs::new` uses escrow index 255.
const ACTION_ESCROW_INDEX: u8 = 255;

#[ephemeral]
#[program]
pub mod ticker_duel {
    use super::*;

    /// Create the play-token mint and the season leaderboard. Devnet passes
    /// `allow_testing = 0`. Local tests pass `1`.
    pub fn initialize(ctx: Context<Initialize>, allow_testing: u8) -> Result<()> {
        require!(allow_testing <= 1, DuelError::TestingLocked);
        let config = &mut ctx.accounts.config;
        config.mint = ctx.accounts.mint.key();
        config.allow_testing = allow_testing;
        config.bump = ctx.bumps.config;
        config.mint_bump = ctx.bumps.mint;
        msg!("Ticker Duel mint {}", config.mint);
        Ok(())
    }

    /// Mint a chunk of devnet play tokens, up to the per-player cap.
    pub fn faucet(ctx: Context<Faucet>) -> Result<()> {
        let stats = &mut ctx.accounts.stats;
        if stats.player == Pubkey::default() {
            stats.player = ctx.accounts.player.key();
        }
        let next = stats
            .faucet_minted
            .checked_add(FAUCET_CHUNK)
            .ok_or(DuelError::Math)?;
        require!(next <= FAUCET_CAP, DuelError::FaucetCap);
        let bump = ctx.accounts.config.bump;
        token::mint_to(
            CpiContext::new_with_signer(
                ctx.accounts.token_program.key(),
                token::MintTo {
                    mint: ctx.accounts.mint.to_account_info(),
                    to: ctx.accounts.player_ata.to_account_info(),
                    authority: ctx.accounts.config.to_account_info(),
                },
                &[&[CONFIG_SEED, &[bump]]],
            ),
            FAUCET_CHUNK,
        )?;
        stats.faucet_minted = next;
        msg!("Faucet {} to {}", FAUCET_CHUNK, stats.player);
        Ok(())
    }

    pub fn create_duel(ctx: Context<CreateDuel>, nonce: u64, stake: u64) -> Result<()> {
        require!(
            (MIN_STAKE..=MAX_STAKE).contains(&stake),
            DuelError::BadStake
        );
        let now = Clock::get()?.unix_timestamp;
        let duel = &mut ctx.accounts.duel;
        duel.nonce = nonce;
        duel.player_a = ctx.accounts.player_a.key();
        duel.player_b = Pubkey::default();
        duel.stake = stake;
        duel.status = STATUS_WAITING;
        duel.bump = ctx.bumps.duel;
        duel.created_ts = now;
        duel.pos_a = SIDE_FLAT;
        duel.pos_b = SIDE_FLAT;

        token::transfer(
            CpiContext::new(
                ctx.accounts.token_program.key(),
                token::Transfer {
                    from: ctx.accounts.player_ata.to_account_info(),
                    to: ctx.accounts.vault.to_account_info(),
                    authority: ctx.accounts.player_a.to_account_info(),
                },
            ),
            stake,
        )?;
        msg!("Duel {} created, stake {}", nonce, stake);
        Ok(())
    }

    pub fn join_duel(ctx: Context<JoinDuel>, nonce: u64) -> Result<()> {
        let stake = ctx.accounts.duel.stake;
        require!(
            ctx.accounts.duel.status == STATUS_WAITING,
            DuelError::BadStatus
        );
        require!(
            ctx.accounts.duel.player_b == Pubkey::default(),
            DuelError::SeatTaken
        );
        require!(
            ctx.accounts.player_b.key() != ctx.accounts.duel.player_a,
            DuelError::SamePlayer
        );
        require!(ctx.accounts.duel.nonce == nonce, DuelError::BadStatus);

        token::transfer(
            CpiContext::new(
                ctx.accounts.token_program.key(),
                token::Transfer {
                    from: ctx.accounts.player_ata.to_account_info(),
                    to: ctx.accounts.vault.to_account_info(),
                    authority: ctx.accounts.player_b.to_account_info(),
                },
            ),
            stake,
        )?;
        let duel = &mut ctx.accounts.duel;
        duel.player_b = ctx.accounts.player_b.key();
        duel.status = STATUS_JOINED;
        msg!("Duel {} joined", nonce);
        Ok(())
    }

    /// Ask MagicBlock VRF for the asset and the twist. Runs on the base layer
    /// before the duel is delegated, so the callback can write the account
    /// while this program still owns it.
    pub fn request_randomness(ctx: Context<RequestRandomness>, client_seed: u8) -> Result<()> {
        let duel = &mut ctx.accounts.duel;
        require!(duel.status == STATUS_JOINED, DuelError::BadStatus);
        require!(
            duel.player_a == ctx.accounts.payer.key() || duel.player_b == ctx.accounts.payer.key(),
            DuelError::NotPlayer
        );
        duel.status = STATUS_PENDING_RANDOM;

        let params = RequestRandomnessParams {
            payer: ctx.accounts.payer.key(),
            oracle_queue: ctx.accounts.oracle_queue.key(),
            callback_program_id: ID,
            callback_discriminator: instruction::ConsumeRandomness::DISCRIMINATOR.to_vec(),
            caller_seed: [client_seed; 32],
            accounts_metas: Some(vec![SerializableAccountMeta {
                pubkey: duel.key(),
                is_signer: false,
                is_writable: true,
            }]),
            callback_args: Some(vec![client_seed]),
            ..Default::default()
        };
        let ix = create_request_randomness_ix_const(params, PROGRAM_IDENTITY);
        ctx.accounts
            .invoke_signed_vrf(&ctx.accounts.payer.to_account_info(), &ix)?;
        msg!("Requested randomness client_seed={}", client_seed);
        Ok(())
    }

    /// VRF callback. Only the scoped VRF identity can sign this.
    pub fn consume_randomness(
        ctx: Context<ConsumeRandomness>,
        randomness: [u8; 32],
        client_seed: u8,
    ) -> Result<()> {
        let duel = &mut ctx.accounts.duel;
        open_from_randomness(duel, randomness)?;
        msg!(
            "client_seed={} asset={} twist={} duration={}",
            client_seed,
            duel.asset,
            duel.twist,
            duel.duration
        );
        Ok(())
    }

    /// Hand the duel account to the ephemeral rollup.
    pub fn delegate(ctx: Context<DelegateDuel>, nonce: u64) -> Result<()> {
        {
            let data = ctx.accounts.pda.try_borrow_data()?;
            let duel = Duel::try_deserialize(&mut &data[..])?;
            require!(duel.status == STATUS_READY, DuelError::BadStatus);
            require!(duel.nonce == nonce, DuelError::BadStatus);
            require!(
                duel.player_a == ctx.accounts.payer.key()
                    || duel.player_b == ctx.accounts.payer.key(),
                DuelError::NotPlayer
            );
        }
        let nonce_bytes = nonce.to_le_bytes();
        ctx.accounts.delegate_pda(
            &ctx.accounts.payer,
            &[DUEL_SEED, nonce_bytes.as_ref()],
            DelegateConfig {
                validator: ctx.remaining_accounts.first().map(|acc| acc.key()),
                ..Default::default()
            },
        )?;
        msg!("Delegated duel {}", nonce);
        Ok(())
    }

    /// Start the clock. Call this on the rollup after delegation.
    pub fn arm(ctx: Context<Arm>) -> Result<()> {
        let now = Clock::get()?.unix_timestamp;
        let player = ctx.accounts.player.key();
        let feed = ctx.remaining_accounts.first();
        let duel = &mut ctx.accounts.duel;
        require!(duel.status == STATUS_READY, DuelError::BadStatus);
        require!(
            duel.player_a == player || duel.player_b == player,
            DuelError::NotPlayer
        );
        duel.start_ts = now;
        duel.end_ts = now.saturating_add(duel.duration);
        duel.status = STATUS_LIVE;
        lock_price(duel, feed, now);
        msg!(
            "Armed source={} price={} ends={}",
            duel.price_source,
            duel.last_price,
            duel.end_ts
        );
        Ok(())
    }

    /// Long, short, or flat. Scored against Pyth when the feed is fresh,
    /// otherwise against the recorded tape.
    pub fn make_move(ctx: Context<MakeMove>, side: u8) -> Result<()> {
        let now = Clock::get()?.unix_timestamp;
        let player = ctx.accounts.player.key();
        let feed = ctx.remaining_accounts.first();
        let duel = &mut ctx.accounts.duel;
        require!(duel.status == STATUS_LIVE, DuelError::NotLive);
        require!(now < duel.end_ts, DuelError::RoundClosed);
        let price = quoted_price(duel, feed, now);
        if duel.price_source == SRC_PYTH {
            duel.last_price = price;
        }
        let is_a = player == duel.player_a;
        let is_b = player == duel.player_b;
        if !is_a && !is_b {
            return err!(DuelError::NotPlayer);
        }
        apply_side(&mut *duel, is_a, side, price)?;
        msg!("Move side={} price={} pnl_a={} pnl_b={}", side, price, duel.pnl_a, duel.pnl_b);
        Ok(())
    }

    /// Final score, then commit and undelegate. A post-commit action posts the
    /// leaderboard. Token payout is `claim`, which also posts if the action
    /// did not.
    pub fn settle(ctx: Context<Settle>) -> Result<()> {
        let now = Clock::get()?.unix_timestamp;
        let feed = ctx.remaining_accounts.first();
        let (board, stats_a, stats_b, player_a, player_b) = {
            let duel = &mut ctx.accounts.duel;
            require!(duel.status == STATUS_LIVE, DuelError::BadStatus);
            require!(now >= duel.end_ts, DuelError::RoundOpen);
            let price = settlement_price(duel, feed, now);
            finish(duel, price)?;
            msg!(
                "Settled winner={} pnl_a={} pnl_b={} price={}",
                duel.winner,
                duel.pnl_a,
                duel.pnl_b,
                price
            );
            let (board, _) = Pubkey::find_program_address(&[BOARD_SEED], &crate::ID);
            let (stats_a, _) =
                Pubkey::find_program_address(&[PLAYER_SEED, duel.player_a.as_ref()], &crate::ID);
            let (stats_b, _) =
                Pubkey::find_program_address(&[PLAYER_SEED, duel.player_b.as_ref()], &crate::ID);
            (board, stats_a, stats_b, duel.player_a, duel.player_b)
        };
        ctx.accounts.duel.exit(&crate::ID)?;

        let instruction_data =
            anchor_lang::InstructionData::data(&crate::instruction::UpdateLeaderboard {});
        let action = CallHandler {
            destination_program: crate::ID,
            accounts: vec![
                ShortAccountMeta {
                    pubkey: board.to_bytes().into(),
                    is_writable: true,
                },
                ShortAccountMeta {
                    pubkey: ctx.accounts.duel.key().to_bytes().into(),
                    is_writable: true,
                },
                ShortAccountMeta {
                    pubkey: stats_a.to_bytes().into(),
                    is_writable: true,
                },
                ShortAccountMeta {
                    pubkey: stats_b.to_bytes().into(),
                    is_writable: true,
                },
                ShortAccountMeta {
                    pubkey: player_a.to_bytes().into(),
                    is_writable: false,
                },
                ShortAccountMeta {
                    pubkey: player_b.to_bytes().into(),
                    is_writable: false,
                },
            ],
            args: ActionArgs::new(instruction_data),
            escrow_authority: ctx.accounts.payer.to_account_info(),
            compute_units: 400_000,
        };

        MagicIntentBundleBuilder::new(
            ctx.accounts.payer.to_account_info(),
            ctx.accounts.magic_context.to_account_info(),
            ctx.accounts.magic_program.to_account_info(),
        )
        .commit_and_undelegate(&[ctx.accounts.duel.to_account_info()])
        .add_post_commit_actions([action])
        .build_and_invoke()?;
        Ok(())
    }

    /// Pay the pot and post the leaderboard. Safe to call if the post-commit
    /// action already posted the score.
    pub fn claim(ctx: Context<Claim>) -> Result<()> {
        require!(
            ctx.accounts.duel.status == STATUS_SETTLED,
            DuelError::BadStatus
        );
        pay_pot(&ctx)?;
        post_if_needed(
            &mut ctx.accounts.duel,
            &mut ctx.accounts.leaderboard,
            &mut ctx.accounts.stats_a,
            &mut ctx.accounts.stats_b,
        )?;
        Ok(())
    }

    /// Refund a duel that never went live.
    pub fn cancel(ctx: Context<Cancel>, nonce: u64) -> Result<()> {
        let now = Clock::get()?.unix_timestamp;
        let player = ctx.accounts.player.key();
        let stake = ctx.accounts.duel.stake;
        let bump = ctx.accounts.duel.bump;
        let player_a = ctx.accounts.duel.player_a;
        let player_b = ctx.accounts.duel.player_b;
        let status = ctx.accounts.duel.status;
        let created_ts = ctx.accounts.duel.created_ts;
        require!(ctx.accounts.duel.nonce == nonce, DuelError::BadStatus);
        require!(player == player_a || player == player_b, DuelError::NotPlayer);
        match status {
            STATUS_WAITING => {
                require!(player == player_a, DuelError::NotPlayer);
            }
            STATUS_JOINED | STATUS_PENDING_RANDOM => {
                require!(
                    now >= created_ts.saturating_add(RANDOM_TIMEOUT_SECS),
                    DuelError::CannotCancel
                );
            }
            STATUS_READY => {
                require!(
                    now >= created_ts.saturating_add(READY_TIMEOUT_SECS),
                    DuelError::CannotCancel
                );
            }
            _ => return err!(DuelError::CannotCancel),
        }
        let joined = player_b != Pubkey::default() && status != STATUS_WAITING;
        ctx.accounts.duel.status = STATUS_CANCELLED;
        let nonce_bytes = nonce.to_le_bytes();
        let bump_seed = [bump];
        let seeds: &[&[u8]] = &[DUEL_SEED, nonce_bytes.as_ref(), &bump_seed];
        token::transfer(
            CpiContext::new_with_signer(
                ctx.accounts.token_program.key(),
                token::Transfer {
                    from: ctx.accounts.vault.to_account_info(),
                    to: ctx.accounts.ata_a.to_account_info(),
                    authority: ctx.accounts.duel.to_account_info(),
                },
                &[seeds],
            ),
            stake,
        )?;
        if joined {
            let expected = anchor_spl::associated_token::get_associated_token_address(
                &player_b,
                &ctx.accounts.mint.key(),
            );
            require_keys_eq!(ctx.accounts.ata_b.key(), expected, DuelError::NotPlayer);
            token::transfer(
                CpiContext::new_with_signer(
                    ctx.accounts.token_program.key(),
                    token::Transfer {
                        from: ctx.accounts.vault.to_account_info(),
                        to: ctx.accounts.ata_b.to_account_info(),
                        authority: ctx.accounts.duel.to_account_info(),
                    },
                    &[seeds],
                ),
                stake,
            )?;
        }
        msg!("Cancelled duel {}", nonce);
        Ok(())
    }

    /// Base-layer action scheduled by `settle`.
    pub fn update_leaderboard(ctx: Context<UpdateLeaderboard>) -> Result<()> {
        let mut data = ctx.accounts.duel.try_borrow_mut_data()?;
        let mut duel = Duel::try_deserialize(&mut &data[..])?;
        require!(duel.status == STATUS_SETTLED, DuelError::BadStatus);
        if duel.posted == 1 {
            return Ok(());
        }
        let (expect_a, _) =
            Pubkey::find_program_address(&[PLAYER_SEED, duel.player_a.as_ref()], &crate::ID);
        let (expect_b, _) =
            Pubkey::find_program_address(&[PLAYER_SEED, duel.player_b.as_ref()], &crate::ID);
        require_keys_eq!(ctx.accounts.stats_a.key(), expect_a, DuelError::NotPlayer);
        require_keys_eq!(ctx.accounts.stats_b.key(), expect_b, DuelError::NotPlayer);
        require_keys_eq!(ctx.accounts.player_a.key(), duel.player_a, DuelError::NotPlayer);
        require_keys_eq!(ctx.accounts.player_b.key(), duel.player_b, DuelError::NotPlayer);
        post_result(
            &duel,
            &mut ctx.accounts.leaderboard,
            &mut ctx.accounts.stats_a,
            &mut ctx.accounts.stats_b,
        );
        duel.posted = 1;
        let mut cursor = &mut data[..];
        duel.try_serialize(&mut cursor)?;
        msg!("Leaderboard posted");
        Ok(())
    }

    /// Same round open as the VRF callback, for the local test validator.
    /// Compiled only with `--features testing`, and only if initialize set the flag.
    #[cfg(feature = "testing")]
    pub fn testing_open_round(ctx: Context<TestingRound>, randomness: [u8; 32]) -> Result<()> {
        require!(ctx.accounts.config.allow_testing == 1, DuelError::TestingLocked);
        let duel = &mut ctx.accounts.duel;
        require!(
            duel.player_a == ctx.accounts.player.key()
                || duel.player_b == ctx.accounts.player.key(),
            DuelError::NotPlayer
        );
        require!(duel.status == STATUS_JOINED, DuelError::BadStatus);
        duel.status = STATUS_PENDING_RANDOM;
        open_from_randomness(duel, randomness)?;
        Ok(())
    }

    /// Settle without the rollup commit, for the local test validator.
    #[cfg(feature = "testing")]
    pub fn testing_settle(ctx: Context<TestingRound>) -> Result<()> {
        require!(ctx.accounts.config.allow_testing == 1, DuelError::TestingLocked);
        let duel = &mut ctx.accounts.duel;
        require!(duel.status == STATUS_LIVE, DuelError::BadStatus);
        let price = if duel.price_source == SRC_PYTH {
            duel.last_price
        } else {
            duel.tape[TAPE_LEN - 1]
        };
        finish(duel, price)?;
        Ok(())
    }
}

fn lock_price(duel: &mut Duel, feed: Option<&AccountInfo>, now: i64) {
    if let Some(expected) = feed_for_asset(duel.asset) {
        if let Some(info) = feed {
            if let Some(px) = read_feed_account(info, expected, now) {
                duel.price_source = SRC_PYTH;
                duel.last_price = px;
                return;
            }
        }
    }
    duel.price_source = SRC_TAPE;
    duel.last_price = duel.tape[0];
}

fn quoted_price(duel: &Duel, feed: Option<&AccountInfo>, now: i64) -> i64 {
    if duel.price_source == SRC_PYTH {
        if let Some(expected) = feed_for_asset(duel.asset) {
            if let Some(info) = feed {
                if let Some(px) = read_feed_account(info, expected, now) {
                    return px;
                }
            }
        }
        return duel.last_price;
    }
    tape_price(&duel.tape, duel.start_ts, now, duel.duration)
}

fn settlement_price(duel: &Duel, feed: Option<&AccountInfo>, now: i64) -> i64 {
    if duel.price_source == SRC_PYTH {
        if let Some(expected) = feed_for_asset(duel.asset) {
            if let Some(info) = feed {
                if let Some(px) = read_feed_account(info, expected, now) {
                    return px;
                }
            }
        }
        return duel.last_price;
    }
    duel.tape[TAPE_LEN - 1]
}

fn pay_pot(ctx: &Context<Claim>) -> Result<()> {
    let duel = &ctx.accounts.duel;
    if duel.paid == 1 {
        return Ok(());
    }
    let stake = duel.stake;
    let nonce_bytes = duel.nonce.to_le_bytes();
    let bump = duel.bump;
    let seeds: &[&[u8]] = &[DUEL_SEED, nonce_bytes.as_ref(), &[bump]];
    let pot = stake.checked_mul(2).ok_or(DuelError::Math)?;
    if duel.winner == Pubkey::default() {
        transfer_from_vault(ctx, &ctx.accounts.ata_a, stake, seeds)?;
        transfer_from_vault(ctx, &ctx.accounts.ata_b, stake, seeds)?;
    } else if duel.winner == duel.player_a {
        transfer_from_vault(ctx, &ctx.accounts.ata_a, pot, seeds)?;
    } else {
        transfer_from_vault(ctx, &ctx.accounts.ata_b, pot, seeds)?;
    }
    Ok(())
}

fn transfer_from_vault<'info>(
    ctx: &Context<Claim<'info>>,
    to: &Account<'info, TokenAccount>,
    amount: u64,
    seeds: &[&[u8]],
) -> Result<()> {
    token::transfer(
        CpiContext::new_with_signer(
            ctx.accounts.token_program.key(),
            token::Transfer {
                from: ctx.accounts.vault.to_account_info(),
                to: to.to_account_info(),
                authority: ctx.accounts.duel.to_account_info(),
            },
            &[seeds],
        ),
        amount,
    )
}

fn post_if_needed(
    duel: &mut Duel,
    board: &mut Leaderboard,
    stats_a: &mut PlayerStats,
    stats_b: &mut PlayerStats,
) -> Result<()> {
    if duel.posted == 0 {
        post_result(duel, board, stats_a, stats_b);
        duel.posted = 1;
    }
    if duel.paid == 0 {
        duel.paid = 1;
    }
    Ok(())
}

#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(mut)]
    pub payer: Signer<'info>,
    #[account(
        init,
        payer = payer,
        space = 8 + Config::SPACE,
        seeds = [CONFIG_SEED],
        bump
    )]
    pub config: Account<'info, Config>,
    #[account(
        init,
        payer = payer,
        mint::decimals = DECIMALS,
        mint::authority = config,
        mint::freeze_authority = config,
        seeds = [MINT_SEED],
        bump
    )]
    pub mint: Account<'info, Mint>,
    #[account(
        init,
        payer = payer,
        space = 8 + Leaderboard::SPACE,
        seeds = [BOARD_SEED],
        bump
    )]
    pub leaderboard: Account<'info, Leaderboard>,
    pub token_program: Program<'info, Token>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
pub struct Faucet<'info> {
    #[account(mut)]
    pub player: Signer<'info>,
    #[account(mut, seeds = [CONFIG_SEED], bump = config.bump)]
    pub config: Account<'info, Config>,
    #[account(mut, address = config.mint)]
    pub mint: Account<'info, Mint>,
    #[account(
        init_if_needed,
        payer = player,
        space = 8 + PlayerStats::SPACE,
        seeds = [PLAYER_SEED, player.key().as_ref()],
        bump
    )]
    pub stats: Account<'info, PlayerStats>,
    #[account(
        init_if_needed,
        payer = player,
        associated_token::mint = mint,
        associated_token::authority = player
    )]
    pub player_ata: Account<'info, TokenAccount>,
    pub token_program: Program<'info, Token>,
    pub associated_token_program: Program<'info, AssociatedToken>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
#[instruction(nonce: u64)]
pub struct CreateDuel<'info> {
    #[account(mut)]
    pub player_a: Signer<'info>,
    #[account(seeds = [CONFIG_SEED], bump = config.bump)]
    pub config: Account<'info, Config>,
    #[account(address = config.mint)]
    pub mint: Account<'info, Mint>,
    #[account(
        init,
        payer = player_a,
        space = 8 + Duel::SPACE,
        seeds = [DUEL_SEED, &nonce.to_le_bytes()],
        bump
    )]
    pub duel: Account<'info, Duel>,
    #[account(
        init,
        payer = player_a,
        associated_token::mint = mint,
        associated_token::authority = duel
    )]
    pub vault: Account<'info, TokenAccount>,
    #[account(
        mut,
        associated_token::mint = mint,
        associated_token::authority = player_a
    )]
    pub player_ata: Account<'info, TokenAccount>,
    pub token_program: Program<'info, Token>,
    pub associated_token_program: Program<'info, AssociatedToken>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
#[instruction(nonce: u64)]
pub struct JoinDuel<'info> {
    #[account(mut)]
    pub player_b: Signer<'info>,
    #[account(seeds = [CONFIG_SEED], bump = config.bump)]
    pub config: Account<'info, Config>,
    #[account(address = config.mint)]
    pub mint: Account<'info, Mint>,
    #[account(
        mut,
        seeds = [DUEL_SEED, &nonce.to_le_bytes()],
        bump = duel.bump
    )]
    pub duel: Account<'info, Duel>,
    #[account(
        mut,
        associated_token::mint = mint,
        associated_token::authority = duel
    )]
    pub vault: Account<'info, TokenAccount>,
    #[account(
        mut,
        associated_token::mint = mint,
        associated_token::authority = player_b
    )]
    pub player_ata: Account<'info, TokenAccount>,
    pub token_program: Program<'info, Token>,
    pub associated_token_program: Program<'info, AssociatedToken>,
    pub system_program: Program<'info, System>,
}

#[vrf]
#[derive(Accounts)]
pub struct RequestRandomness<'info> {
    #[account(mut)]
    pub payer: Signer<'info>,
    #[account(mut)]
    pub duel: Account<'info, Duel>,
    /// CHECK: MagicBlock oracle queue. Constrained to the SDK's known queues.
    #[account(
        mut,
        constraint = oracle_queue.key() == vrf::consts::DEFAULT_QUEUE
            || oracle_queue.key() == vrf::consts::DEFAULT_TEST_QUEUE
            || oracle_queue.key() == vrf::consts::DEFAULT_EPHEMERAL_QUEUE
            || oracle_queue.key() == vrf::consts::DEFAULT_EPHEMERAL_TEST_QUEUE
            @ DuelError::BadStatus
    )]
    pub oracle_queue: UncheckedAccount<'info>,
}

#[vrf_callback]
#[derive(Accounts)]
pub struct ConsumeRandomness<'info> {
    #[account(mut)]
    pub duel: Account<'info, Duel>,
}

#[delegate]
#[derive(Accounts)]
#[instruction(nonce: u64)]
pub struct DelegateDuel<'info> {
    pub payer: Signer<'info>,
    /// CHECK: duel account. Ownership moves to the delegation program.
    #[account(mut, del, seeds = [DUEL_SEED, &nonce.to_le_bytes()], bump)]
    pub pda: UncheckedAccount<'info>,
}

#[derive(Accounts)]
pub struct Arm<'info> {
    pub player: Signer<'info>,
    #[account(mut)]
    pub duel: Account<'info, Duel>,
}

#[derive(Accounts)]
pub struct MakeMove<'info> {
    pub player: Signer<'info>,
    #[account(mut)]
    pub duel: Account<'info, Duel>,
}

#[commit]
#[derive(Accounts)]
pub struct Settle<'info> {
    #[account(mut)]
    pub payer: Signer<'info>,
    #[account(mut)]
    pub duel: Account<'info, Duel>,
}

#[derive(Accounts)]
pub struct Claim<'info> {
    #[account(mut)]
    pub payer: Signer<'info>,
    #[account(mut, seeds = [BOARD_SEED], bump)]
    pub leaderboard: Box<Account<'info, Leaderboard>>,
    #[account(
        mut,
        seeds = [DUEL_SEED, &duel.nonce.to_le_bytes()],
        bump = duel.bump
    )]
    pub duel: Box<Account<'info, Duel>>,
    #[account(
        mut,
        associated_token::mint = mint,
        associated_token::authority = duel
    )]
    pub vault: Box<Account<'info, TokenAccount>>,
    #[account(
        mut,
        associated_token::mint = mint,
        associated_token::authority = duel.player_a
    )]
    pub ata_a: Box<Account<'info, TokenAccount>>,
    #[account(
        mut,
        associated_token::mint = mint,
        associated_token::authority = duel.player_b
    )]
    pub ata_b: Box<Account<'info, TokenAccount>>,
    #[account(
        init_if_needed,
        payer = payer,
        space = 8 + PlayerStats::SPACE,
        seeds = [PLAYER_SEED, duel.player_a.as_ref()],
        bump
    )]
    pub stats_a: Box<Account<'info, PlayerStats>>,
    #[account(
        init_if_needed,
        payer = payer,
        space = 8 + PlayerStats::SPACE,
        seeds = [PLAYER_SEED, duel.player_b.as_ref()],
        bump
    )]
    pub stats_b: Box<Account<'info, PlayerStats>>,
    pub mint: Box<Account<'info, Mint>>,
    pub token_program: Program<'info, Token>,
    pub system_program: Program<'info, System>,
}

#[derive(Accounts)]
#[instruction(nonce: u64)]
pub struct Cancel<'info> {
    pub player: Signer<'info>,
    #[account(
        mut,
        seeds = [DUEL_SEED, &nonce.to_le_bytes()],
        bump = duel.bump
    )]
    pub duel: Account<'info, Duel>,
    #[account(
        mut,
        associated_token::mint = mint,
        associated_token::authority = duel
    )]
    pub vault: Account<'info, TokenAccount>,
    #[account(
        mut,
        associated_token::mint = mint,
        associated_token::authority = duel.player_a
    )]
    pub ata_a: Account<'info, TokenAccount>,
    /// CHECK: Player B's token account. Unused when the seat is still empty.
    #[account(mut)]
    pub ata_b: UncheckedAccount<'info>,
    pub mint: Account<'info, Mint>,
    pub token_program: Program<'info, Token>,
}

#[action]
#[derive(Accounts)]
pub struct UpdateLeaderboard<'info> {
    #[account(mut, seeds = [BOARD_SEED], bump)]
    pub leaderboard: Account<'info, Leaderboard>,
    /// CHECK: May be owned by this program or, briefly, the delegation program.
    #[account(mut)]
    pub duel: UncheckedAccount<'info>,
    #[account(mut)]
    pub stats_a: Account<'info, PlayerStats>,
    #[account(mut)]
    pub stats_b: Account<'info, PlayerStats>,
    /// CHECK: Must match the player stored on the duel.
    pub player_a: UncheckedAccount<'info>,
    /// CHECK: Must match the player stored on the duel.
    pub player_b: UncheckedAccount<'info>,
    /// CHECK: The program that scheduled the action. Passed by the delegation program.
    #[account(address = crate::ID)]
    pub source_program: UncheckedAccount<'info>,
    /// CHECK: Fee payer that scheduled the action.
    pub escrow_auth: UncheckedAccount<'info>,
    /// CHECK: Magic escrow PDA. Only the delegation program can sign it.
    #[account(
        signer,
        address = ephemeral_rollups_sdk::pda::ephemeral_balance_pda_from_payer(
            &escrow_auth.key(),
            ACTION_ESCROW_INDEX,
        )
    )]
    pub escrow: UncheckedAccount<'info>,
}

#[cfg(feature = "testing")]
#[derive(Accounts)]
pub struct TestingRound<'info> {
    pub player: Signer<'info>,
    #[account(seeds = [CONFIG_SEED], bump = config.bump)]
    pub config: Account<'info, Config>,
    #[account(mut)]
    pub duel: Account<'info, Duel>,
}
