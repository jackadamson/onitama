use crate::models::{Board, Move, Player};
use rand::prelude::*;

impl Board {
    pub fn legal_moves(&self) -> Vec<Move> {
        let mut moves = vec![];
        let pieces = self.player_pieces();
        let king = *self.player_king();
        for card in self.player_hand() {
            for src in self.player_pieces().iter().filter_map(|p| *p) {
                for offset in card.moves_for(src == king) {
                    let offset = match self.turn {
                        Player::Red => offset,
                        Player::Blue => -offset,
                    };
                    let dst = src + offset;
                    if dst.in_bounds() && !pieces.contains(&Some(dst)) {
                        moves.push(Move::Move {
                            card: *card,
                            src,
                            dst,
                        });
                    }
                }
            }
        }
        let opponent_king = *self.opponent_king();
        let own_side_of_opponent = self.opponent_pieces();
        for card in self.player_hand() {
            for offset in card.opponent_master_moves().unwrap_or_default() {
                let offset = match self.turn {
                    Player::Red => offset,
                    Player::Blue => -offset,
                };
                let dst = opponent_king + offset;
                if dst.in_bounds() && !own_side_of_opponent.contains(&Some(dst)) {
                    moves.push(Move::Move {
                        card: *card,
                        src: opponent_king,
                        dst,
                    });
                }
            }
        }
        if !moves.is_empty() {
            let opponent_pieces = self.opponent_pieces();
            let key = |game_move: &Move| match game_move {
                Move::Move { dst, .. } => match opponent_pieces.contains(&Some(*dst)) {
                    true => 0,
                    false => 1,
                },
                Move::Discard { .. } => 0,
            };
            moves.sort_by_cached_key(key);
            moves
        } else {
            // No moves, have to discard
            self.player_hand()
                .iter()
                .map(|card| Move::Discard { card: *card })
                .collect()
        }
    }
    pub fn random_legal_move<R: Rng>(&self, rng: &mut R) -> Move {
        let mut cards = *self.player_hand();
        cards.shuffle(rng);
        let mut player_pieces = self.player_pieces();
        player_pieces.shuffle(rng);
        let king = *self.player_king();
        for card in cards {
            for src in player_pieces.iter().filter_map(|p| *p) {
                let mut moves = card.moves_for(src == king);
                moves.shuffle(rng);
                for offset in moves.iter() {
                    let offset = match self.turn {
                        Player::Red => *offset,
                        Player::Blue => -*offset,
                    };
                    let dst = src + offset;
                    if dst.in_bounds() && !player_pieces.contains(&Some(dst)) {
                        return Move::Move { card, src, dst };
                    }
                }
            }
        }
        let opponent_pieces = self.opponent_pieces();
        let opponent_king = *self.opponent_king();
        for card in cards {
            let mut moves = card.opponent_master_moves().unwrap_or_default();
            moves.shuffle(rng);
            for offset in moves {
                let offset = match self.turn {
                    Player::Red => offset,
                    Player::Blue => -offset,
                };
                let dst = opponent_king + offset;
                if dst.in_bounds() && !opponent_pieces.contains(&Some(dst)) {
                    return Move::Move {
                        card,
                        src: opponent_king,
                        dst,
                    };
                }
            }
        }
        Move::Discard { card: cards[0] }
    }
}
