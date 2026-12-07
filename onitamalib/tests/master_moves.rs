use std::sync::Once;

use onitamalib::{load_cards, Board, Card, GameState, Move, Player, Point};

const CARDS: &str = r#"{
  "sets":[{"id":"S","name":"Test"}],
  "cards":[
    {"name":"Split","set":"S","direction":"Balanced","moves":[[0,-1]],"master_moves":[[2,0],[-2,0]]},
    {"name":"Plain","set":"S","direction":"Balanced","moves":[[1,-1]]},
    {"name":"F1","set":"S","direction":"Balanced","moves":[[0,1]]},
    {"name":"F2","set":"S","direction":"Balanced","moves":[[0,1]]},
    {"name":"F3","set":"S","direction":"Balanced","moves":[[0,1]]},
    {"name":"Mind","set":"S","direction":"Balanced","moves":[[0,-1]],"master_moves":[],"opponent_master_moves":[[0,1]]}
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

fn pt(x: i8, y: i8) -> Point {
    Point { x, y }
}

fn mind_board(turn: Player) -> Board {
    let mut board = board(turn);
    board.red_hand = [card("Mind"), card("Plain")];
    board.blue_hand = [card("Mind"), card("Plain")];
    board.spare_card = card("F3");
    board.blue_pawns = [Some(pt(4, 0)), None, None, None];
    board.red_pawns = [Some(pt(0, 4)), None, None, None];
    board
}

fn mind_move(src: Point, dst: Point) -> Move {
    Move::Move { card: card("Mind"), src, dst }
}

#[test]
fn can_move_the_opponents_master_toward_yourself() {
    use_test_cards();
    let board = mind_board(Player::Red);
    let result = board.try_move(mind_move(pt(2, 0), pt(2, 1))).unwrap();
    match result {
        GameState::Playing { board: after } => {
            assert_eq!(after.blue_king, pt(2, 1));
            assert_eq!(after.red_king, pt(2, 4));
            assert_eq!(after.turn, Player::Blue);
            assert_eq!(after.spare_card, card("Mind"));
            assert!(after.red_hand.contains(&card("F3")));
        }
        other => panic!("expected a playing board, got {:?}", other),
    }
}

#[test]
fn own_master_has_no_moves_with_a_student_and_opponent_card() {
    use_test_cards();
    let board = mind_board(Player::Red);
    assert!(board.try_move(mind_move(pt(2, 4), pt(2, 3))).is_err());
    assert!(board.try_move(mind_move(pt(0, 4), pt(0, 3))).is_ok());
    let legal = board.legal_moves();
    assert!(legal.contains(&mind_move(pt(2, 0), pt(2, 1))));
    assert!(legal.contains(&mind_move(pt(0, 4), pt(0, 3))));
    assert!(!legal.contains(&mind_move(pt(2, 4), pt(2, 3))));
}

#[test]
fn controlled_master_cannot_use_other_patterns_or_land_on_its_own_pieces() {
    use_test_cards();
    let mut board = mind_board(Player::Red);
    assert!(board.try_move(mind_move(pt(2, 0), pt(1, 0))).is_err());
    assert!(board.try_move(mind_move(pt(2, 0), pt(2, -1))).is_err());
    board.blue_pawns = [Some(pt(2, 1)), None, None, None];
    assert!(board.try_move(mind_move(pt(2, 0), pt(2, 1))).is_err());
}

#[test]
fn controlled_master_captures_the_controllers_pieces() {
    use_test_cards();
    let mut board = mind_board(Player::Red);
    board.blue_king = pt(2, 2);
    board.red_pawns = [Some(pt(2, 3)), Some(pt(0, 4)), None, None];
    match board.try_move(mind_move(pt(2, 2), pt(2, 3))).unwrap() {
        GameState::Playing { board: after } => {
            assert_eq!(after.blue_king, pt(2, 3));
            assert_eq!(after.red_pawns, [None, Some(pt(0, 4)), None, None]);
        }
        other => panic!("expected a playing board, got {:?}", other),
    }
}

#[test]
fn controlled_master_capturing_your_master_loses_you_the_game() {
    use_test_cards();
    let mut board = mind_board(Player::Red);
    board.blue_king = pt(2, 3);
    match board.try_move(mind_move(pt(2, 3), pt(2, 4))).unwrap() {
        GameState::Finished { winner, .. } => assert_eq!(winner, Player::Blue),
        other => panic!("expected the game to finish, got {:?}", other),
    }
}

#[test]
fn controlled_master_reaching_your_temple_wins_for_its_owner() {
    use_test_cards();
    let mut board = mind_board(Player::Red);
    board.red_king = pt(3, 4);
    board.blue_king = pt(2, 3);
    match board.try_move(mind_move(pt(2, 3), pt(2, 4))).unwrap() {
        GameState::Finished { winner, .. } => assert_eq!(winner, Player::Blue),
        other => panic!("expected the game to finish, got {:?}", other),
    }
}

#[test]
fn blue_controls_the_red_master_mirrored() {
    use_test_cards();
    let board = mind_board(Player::Blue);
    assert!(board.try_move(mind_move(pt(2, 4), pt(2, 3))).is_ok());
    assert!(board.try_move(mind_move(pt(2, 4), pt(2, 5))).is_err());
    assert!(board.legal_moves().contains(&mind_move(pt(2, 4), pt(2, 3))));
}

#[test]
fn opponent_master_moves_count_as_a_legal_move() {
    use_test_cards();
    let mut board = mind_board(Player::Red);
    board.red_pawns = [None, None, None, None];
    board.red_king = pt(2, 4);
    board.red_hand = [card("Mind"), card("F1")];
    assert!(board.can_move());
    let discard = Move::Discard { card: card("Mind") };
    assert!(board.try_move(discard).is_err());
}
