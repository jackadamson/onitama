use std::sync::Once;

use onitamalib::{load_cards, Board, Card, Move, Player, Point};

const CARDS: &str = r#"{
  "sets":[{"id":"S","name":"Test"}],
  "cards":[
    {"name":"Split","set":"S","direction":"Balanced","moves":[[0,-1]],"master_moves":[[2,0],[-2,0]]},
    {"name":"Plain","set":"S","direction":"Balanced","moves":[[1,-1]]},
    {"name":"F1","set":"S","direction":"Balanced","moves":[[0,1]]},
    {"name":"F2","set":"S","direction":"Balanced","moves":[[0,1]]},
    {"name":"F3","set":"S","direction":"Balanced","moves":[[0,1]]}
  ]}"#;

static LOAD: Once = Once::new();

fn use_test_cards() {
    LOAD.call_once(|| load_cards(CARDS).unwrap());
}

fn card(name: &str) -> Card {
    Card::all().into_iter().find(|c| c.name() == name).unwrap()
}

fn board(turn: Player) -> Board {
    Board {
        blue_king: Point { x: 2, y: 0 },
        blue_pawns: [Some(Point { x: 4, y: 0 }), None, None, None],
        blue_hand: [card("F1"), card("F2")],
        red_king: Point { x: 2, y: 4 },
        red_pawns: [Some(Point { x: 0, y: 4 }), None, None, None],
        red_hand: [card("Split"), card("Plain")],
        spare_card: card("F3"),
        turn,
    }
}

#[test]
fn master_and_student_use_their_own_moves() {
    use_test_cards();
    let split = card("Split");
    assert_eq!(split.moves(), vec![Point { x: 0, y: -1 }]);
    assert_eq!(split.master_moves().unwrap().len(), 2);
    assert_eq!(card("Plain").master_moves(), None);

    let board = board(Player::Red);
    let student_forward = Move::Move { card: split, src: Point { x: 0, y: 4 }, dst: Point { x: 0, y: 3 } };
    let master_forward = Move::Move { card: split, src: Point { x: 2, y: 4 }, dst: Point { x: 2, y: 3 } };
    let master_sideways = Move::Move { card: split, src: Point { x: 2, y: 4 }, dst: Point { x: 4, y: 4 } };
    let student_sideways = Move::Move { card: split, src: Point { x: 0, y: 4 }, dst: Point { x: 2, y: 4 } };
    assert!(board.try_move(student_forward).is_ok());
    assert!(board.try_move(master_forward).is_err());
    assert!(board.try_move(master_sideways).is_ok());
    assert!(board.try_move(student_sideways).is_err());

    let legal = board.legal_moves();
    assert!(legal.contains(&student_forward));
    assert!(legal.contains(&master_sideways));
    assert!(!legal.contains(&master_forward));
    assert!(!legal.contains(&student_sideways));
}

#[test]
fn blue_master_moves_are_mirrored_like_other_moves() {
    use_test_cards();
    let split = card("Split");
    let mut board = board(Player::Blue);
    board.blue_hand = [split, card("Plain")];
    let student_forward = Move::Move { card: split, src: Point { x: 4, y: 0 }, dst: Point { x: 4, y: 1 } };
    let master_sideways = Move::Move { card: split, src: Point { x: 2, y: 0 }, dst: Point { x: 0, y: 0 } };
    assert!(board.try_move(student_forward).is_ok());
    assert!(board.try_move(master_sideways).is_ok());
}
