use anchor_lang::prelude::*;

#[error_code]
pub enum DuelError {
    #[msg("Stake is outside the allowed range")]
    BadStake,
    #[msg("That action does not match the duel status")]
    BadStatus,
    #[msg("Only a player in this duel can do that")]
    NotPlayer,
    #[msg("You cannot join your own duel")]
    SamePlayer,
    #[msg("The seat is already taken")]
    SeatTaken,
    #[msg("Position must be flat, long, or short")]
    BadSide,
    #[msg("The round has not started")]
    NotLive,
    #[msg("The round is over")]
    RoundClosed,
    #[msg("The round is still running")]
    RoundOpen,
    #[msg("This duel is not ready to cancel")]
    CannotCancel,
    #[msg("Arm and recall run only after the duel is delegated")]
    NotDelegated,
    #[msg("Play tokens for this player are capped")]
    FaucetCap,
    #[msg("Testing instructions are not enabled on this deployment")]
    TestingLocked,
    #[msg("The price feed does not match the round asset")]
    WrongFeed,
    #[msg("Math overflow")]
    Math,
    #[msg("This result was already posted")]
    AlreadyPosted,
    #[msg("This pot was already paid")]
    AlreadyPaid,
}
