use std::collections::HashSet;
use std::fmt;
use std::sync::OnceLock;

use serde::de::Error as _;
use serde::{Deserialize, Deserializer, Serialize, Serializer};

use crate::models::{Card, CardDirection, CardSet, Point};

const DEFAULT_CARDS_JSON: &str = include_str!("../cards.json");
const MAX_MOVE_OFFSET: i8 = 4;
const MAX_MOVES_PER_CARD: usize = 24;
const MAX_CARD_NAME_LEN: usize = 24;
const MAX_SET_NAME_LEN: usize = 40;

#[derive(Deserialize)]
struct RawSet {
    id: String,
    name: String,
}

#[derive(Deserialize)]
struct RawCard {
    name: String,
    set: String,
    direction: CardDirection,
    moves: Vec<[i8; 2]>,
    #[serde(default)]
    master_moves: Option<Vec<[i8; 2]>>,
    #[serde(default)]
    opponent_master_moves: Option<Vec<[i8; 2]>>,
}

#[derive(Deserialize)]
struct RawCardFile {
    sets: Vec<RawSet>,
    cards: Vec<RawCard>,
}

struct SetDefinition {
    id: String,
    name: String,
    cards: Vec<Card>,
}

struct CardDefinition {
    name: String,
    set: CardSet,
    direction: CardDirection,
    moves: Vec<Point>,
    master_moves: Option<Vec<Point>>,
    opponent_master_moves: Option<Vec<Point>>,
}

struct Registry {
    sets: Vec<SetDefinition>,
    cards: Vec<CardDefinition>,
}

static REGISTRY: OnceLock<Registry> = OnceLock::new();

fn is_valid_set_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 32
        && id.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
}

fn is_valid_display_name(name: &str, max_len: usize) -> bool {
    !name.is_empty()
        && name.chars().count() <= max_len
        && name.trim() == name
        && !name.chars().any(|c| c.is_control())
}

fn parse_moves(
    card_name: &str,
    label: &str,
    raw_moves: Vec<[i8; 2]>,
    allow_empty: bool,
) -> Result<Vec<Point>, String> {
    let too_few = raw_moves.is_empty() && !allow_empty;
    if too_few || raw_moves.len() > MAX_MOVES_PER_CARD {
        return Err(format!(
            "Card '{}' needs between 1 and {} {}",
            card_name, MAX_MOVES_PER_CARD, label
        ));
    }
    let mut seen_moves = HashSet::new();
    let mut moves = Vec::with_capacity(raw_moves.len());
    for [x, y] in raw_moves {
        let in_range = x.abs() <= MAX_MOVE_OFFSET && y.abs() <= MAX_MOVE_OFFSET;
        if !in_range || (x == 0 && y == 0) {
            return Err(format!("Card '{}' has an invalid move ({}, {})", card_name, x, y));
        }
        if !seen_moves.insert((x, y)) {
            return Err(format!("Card '{}' repeats move ({}, {})", card_name, x, y));
        }
        moves.push(Point { x, y });
    }
    Ok(moves)
}

impl Registry {
    fn parse(json: &str) -> Result<Registry, String> {
        let raw: RawCardFile =
            serde_json::from_str(json).map_err(|err| format!("Invalid cards file: {}", err))?;
        if raw.sets.is_empty() {
            return Err("The cards file needs at least one set".to_string());
        }
        let mut sets: Vec<SetDefinition> = Vec::new();
        let mut seen_set_ids = HashSet::new();
        for set in raw.sets {
            if !is_valid_set_id(&set.id) {
                return Err(format!("Invalid set id '{}'", set.id));
            }
            if !is_valid_display_name(&set.name, MAX_SET_NAME_LEN) {
                return Err(format!("Invalid name for set '{}'", set.id));
            }
            if !seen_set_ids.insert(set.id.clone()) {
                return Err(format!("Duplicate set id '{}'", set.id));
            }
            sets.push(SetDefinition {
                id: set.id,
                name: set.name,
                cards: vec![],
            });
        }
        let mut cards: Vec<CardDefinition> = Vec::new();
        let mut seen_names = HashSet::new();
        for (index, raw_card) in raw.cards.into_iter().enumerate() {
            let RawCard {
                name,
                set: set_id,
                direction,
                moves: raw_moves,
                master_moves: raw_master_moves,
                opponent_master_moves: raw_opponent_master_moves,
            } = raw_card;
            if !is_valid_display_name(&name, MAX_CARD_NAME_LEN) {
                return Err(format!("Card #{} has an invalid name '{}'", index + 1, name));
            }
            if !seen_names.insert(name.to_lowercase()) {
                return Err(format!("Duplicate card name '{}'", name));
            }
            let set_index = sets
                .iter()
                .position(|set| set.id == set_id)
                .ok_or_else(|| format!("Card '{}' uses unknown set '{}'", name, set_id))?;
            let moves = parse_moves(&name, "moves", raw_moves, true)?;
            let master_moves = match raw_master_moves {
                Some(raw) => Some(parse_moves(&name, "master moves", raw, true)?),
                None => None,
            };
            let opponent_master_moves = match raw_opponent_master_moves {
                Some(raw) => Some(parse_moves(&name, "opponent master moves", raw, false)?),
                None => None,
            };
            let master_count = master_moves.as_ref().map_or(0, |m| m.len());
            let opponent_count = opponent_master_moves.as_ref().map_or(0, |m| m.len());
            if moves.len() + master_count + opponent_count == 0 {
                return Err(format!("Card '{}' has no moves at all", name));
            }
            sets[set_index].cards.push(Card(index as u32));
            cards.push(CardDefinition {
                name,
                set: CardSet(set_index as u32),
                direction,
                moves,
                master_moves,
                opponent_master_moves,
            });
        }
        if cards.len() < 5 {
            return Err("The cards file needs at least 5 cards".to_string());
        }
        Ok(Registry { sets, cards })
    }
}

fn registry() -> &'static Registry {
    REGISTRY.get_or_init(|| {
        Registry::parse(DEFAULT_CARDS_JSON).expect("built-in cards.json is invalid")
    })
}

pub fn default_cards_json() -> &'static str {
    DEFAULT_CARDS_JSON
}

pub fn load_cards(json: &str) -> Result<(), String> {
    let parsed = Registry::parse(json)?;
    REGISTRY
        .set(parsed)
        .map_err(|_| "Cards were already loaded".to_string())
}

#[cfg(feature = "web")]
mod web_bindings {
    use wasm_bindgen::prelude::*;

    #[wasm_bindgen(js_name = loadCards)]
    pub fn load_cards_js(json: &str) -> Result<(), JsValue> {
        super::load_cards(json).map_err(|err| JsValue::from_str(&err))
    }
}

impl Card {
    fn definition(&self) -> &'static CardDefinition {
        &registry().cards[self.0 as usize]
    }
    pub fn moves(&self) -> Vec<Point> {
        self.definition().moves.clone()
    }
    pub fn master_moves(&self) -> Option<Vec<Point>> {
        self.definition().master_moves.clone()
    }
    pub fn opponent_master_moves(&self) -> Option<Vec<Point>> {
        self.definition().opponent_master_moves.clone()
    }
    pub fn moves_for(&self, is_master: bool) -> Vec<Point> {
        let definition = self.definition();
        match (&definition.master_moves, is_master) {
            (Some(master_moves), true) => master_moves.clone(),
            _ => definition.moves.clone(),
        }
    }
    pub fn direction(&self) -> CardDirection {
        self.definition().direction
    }
    pub fn index(&self) -> u32 {
        self.0
    }
    pub fn name(&self) -> &'static str {
        &self.definition().name
    }
    pub fn set(&self) -> CardSet {
        self.definition().set
    }
    pub fn all() -> Vec<Card> {
        (0..registry().cards.len() as u32).map(Card).collect()
    }
    pub fn into_enum_iter() -> std::vec::IntoIter<Card> {
        Card::all().into_iter()
    }
}

impl From<u32> for Card {
    fn from(idx: u32) -> Self {
        if (idx as usize) < registry().cards.len() {
            Card(idx)
        } else {
            panic!("invalid index for card")
        }
    }
}

impl fmt::Display for Card {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.name())
    }
}

impl fmt::Debug for Card {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.name())
    }
}

impl Serialize for Card {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.name())
    }
}

impl<'de> Deserialize<'de> for Card {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let name = String::deserialize(deserializer)?;
        registry()
            .cards
            .iter()
            .position(|card| card.name == name)
            .map(|index| Card(index as u32))
            .ok_or_else(|| D::Error::custom(format!("unknown card '{}'", name)))
    }
}

impl CardSet {
    fn definition(&self) -> &'static SetDefinition {
        &registry().sets[self.0 as usize]
    }
    pub fn cards(&self) -> Vec<Card> {
        self.definition().cards.clone()
    }
    pub fn id(&self) -> &'static str {
        &self.definition().id
    }
    pub fn all() -> Vec<CardSet> {
        (0..registry().sets.len() as u32).map(CardSet).collect()
    }
    pub fn into_enum_iter() -> std::vec::IntoIter<CardSet> {
        CardSet::all().into_iter()
    }
}

impl fmt::Display for CardSet {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.definition().name)
    }
}

impl fmt::Debug for CardSet {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.id())
    }
}

impl Serialize for CardSet {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.id())
    }
}

impl<'de> Deserialize<'de> for CardSet {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let id = String::deserialize(deserializer)?;
        registry()
            .sets
            .iter()
            .position(|set| set.id == id)
            .map(|index| CardSet(index as u32))
            .ok_or_else(|| D::Error::custom(format!("unknown card set '{}'", id)))
    }
}

#[cfg(test)]
#[allow(non_upper_case_globals)]
impl Card {
    pub const Boar: Card = Card(0);
    pub const Crab: Card = Card(1);
    pub const Elephant: Card = Card(2);
    pub const Dragon: Card = Card(3);
    pub const Monkey: Card = Card(4);
    pub const Tiger: Card = Card(5);
    pub const Crane: Card = Card(6);
    pub const Mantis: Card = Card(7);
    pub const Eel: Card = Card(8);
    pub const Cobra: Card = Card(9);
    pub const Frog: Card = Card(10);
    pub const Rabbit: Card = Card(11);
    pub const Goose: Card = Card(12);
    pub const Rooster: Card = Card(13);
    pub const Horse: Card = Card(14);
    pub const Ox: Card = Card(15);
    pub const Giraffe: Card = Card(16);
    pub const Kirin: Card = Card(17);
    pub const Phoenix: Card = Card(18);
    pub const Turtle: Card = Card(19);
    pub const Bear: Card = Card(20);
    pub const Panda: Card = Card(21);
    pub const Dog: Card = Card(22);
    pub const Fox: Card = Card(23);
    pub const Iguana: Card = Card(24);
    pub const Tanuki: Card = Card(25);
    pub const Rat: Card = Card(26);
    pub const Mouse: Card = Card(27);
    pub const Otter: Card = Card(28);
    pub const Sable: Card = Card(29);
    pub const Viper: Card = Card(30);
    pub const SeaSnake: Card = Card(31);
    pub const Sheep: Card = Card(32);
    pub const Goat: Card = Card(33);
    pub const Lobster: Card = Card(34);
    pub const Steer: Card = Card(35);
    pub const Centipede: Card = Card(36);
    pub const Hornet: Card = Card(37);
    pub const Serow: Card = Card(38);
    pub const Cat: Card = Card(39);
    pub const Nessie: Card = Card(40);
    pub const Butterfly: Card = Card(41);
    pub const Moth: Card = Card(42);
}

#[cfg(test)]
#[allow(non_upper_case_globals)]
impl CardSet {
    pub const Base: CardSet = CardSet(0);
    pub const SenseiPath: CardSet = CardSet(1);
    pub const PromotionalPack: CardSet = CardSet(2);
}

#[cfg(test)]
mod registry_tests {
    use super::*;

    const SETS: &str = r#""sets":[{"id":"A","name":"Set A"},{"id":"WayOfTheWind","name":"Way of the Wind"}]"#;

    fn file_with_cards(cards: &str) -> String {
        format!("{{{},\"cards\":[{}]}}", SETS, cards)
    }

    fn card(name: &str, set: &str, moves: &str) -> String {
        format!(r#"{{"name":"{}","set":"{}","direction":"Balanced","moves":{}}}"#, name, set, moves)
    }

    fn five_cards() -> Vec<String> {
        (1..=5).map(|i| card(&format!("C{}", i), "A", "[[0,-1]]")).collect()
    }

    #[test]
    fn default_file_has_expected_contents() {
        let registry = Registry::parse(DEFAULT_CARDS_JSON).unwrap();
        assert_eq!(registry.cards.len(), 43);
        assert_eq!(registry.sets.len(), 3);
    }

    #[test]
    fn custom_set_and_card_are_accepted() {
        let mut cards = five_cards();
        cards.push(card("Gale", "WayOfTheWind", "[[2,-2],[-2,-2],[0,1]]"));
        let registry = Registry::parse(&file_with_cards(&cards.join(","))).unwrap();
        assert_eq!(registry.sets[1].cards.len(), 1);
        assert_eq!(registry.cards[5].moves.len(), 3);
    }

    #[test]
    fn rejects_duplicate_names_ignoring_case() {
        let mut cards = five_cards();
        cards.push(card("c1", "A", "[[0,-1]]"));
        assert!(Registry::parse(&file_with_cards(&cards.join(","))).is_err());
    }

    #[test]
    fn rejects_unknown_set() {
        let mut cards = five_cards();
        cards.push(card("Gale", "Missing", "[[0,-1]]"));
        assert!(Registry::parse(&file_with_cards(&cards.join(","))).is_err());
    }

    #[test]
    fn rejects_bad_moves() {
        for moves in ["[]", "[[0,0]]", "[[5,0]]", "[[1,1],[1,1]]"] {
            let mut cards = five_cards();
            cards.push(card("Gale", "A", moves));
            assert!(Registry::parse(&file_with_cards(&cards.join(","))).is_err(), "{}", moves);
        }
    }

    #[test]
    fn rejects_too_few_cards() {
        let cards = five_cards()[..4].join(",");
        assert!(Registry::parse(&file_with_cards(&cards)).is_err());
    }

    #[test]
    fn opponent_master_card_with_no_master_moves_is_accepted() {
        let mut cards = five_cards();
        cards.push(
            r#"{"name":"Mind","set":"A","direction":"Balanced","moves":[[0,-1]],"master_moves":[],"opponent_master_moves":[[0,1]]}"#
                .to_string(),
        );
        let registry = Registry::parse(&file_with_cards(&cards.join(","))).unwrap();
        let mind = &registry.cards[5];
        assert_eq!(mind.master_moves.as_ref().map(|m| m.len()), Some(0));
        assert_eq!(mind.opponent_master_moves.as_ref().map(|m| m.len()), Some(1));
    }

    #[test]
    fn rejects_empty_opponent_master_moves_and_cards_without_any_moves() {
        for body in [
            r#"{"name":"X","set":"A","direction":"Balanced","moves":[[0,-1]],"opponent_master_moves":[]}"#,
            r#"{"name":"X","set":"A","direction":"Balanced","moves":[],"master_moves":[]}"#,
        ] {
            let mut cards = five_cards();
            cards.push(body.to_string());
            assert!(Registry::parse(&file_with_cards(&cards.join(","))).is_err(), "{}", body);
        }
    }
}
