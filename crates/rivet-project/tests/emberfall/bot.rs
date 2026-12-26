//! Plays Emberfall from the dice to the end, seeing only what its probe logs.

use std::collections::VecDeque;

use rivet_machine::{Button, Machine, Pad};

/// What the probe logs in every frame, in this order.
#[derive(Clone, Copy, Debug, Default)]
pub struct State {
    view: i32,
    scripted: bool,
    area: i32,
    house: i32,
    x: i32,
    y: i32,
    walking: bool,
    flags: [i32; 2],
    pub party: i32,
    weakest: i32,
    level: i32,
    can_rise: i32,
}

const FIELDS: usize = 13;
const EXPLORE: i32 = 1;
const WORLD: i32 = 0;
const VILLAGE: i32 = 1;
const HOUSE: i32 = 2;
const CAVE: i32 = 3;
const MOUNTAINS: i32 = 4;
const CASTLE: i32 = 5;
const COAST: i32 = 6;
const HAVEN: i32 = 7;

/// How many flags the probe logs in one number.
const FLAGS: usize = 30;

// Flags by their place in `Flag`, in `src/actions.rv`.
pub const MET_ELDER: usize = 0;
pub const BANDIT_BEATEN: usize = 2;
pub const GATE_OPEN: usize = 3;
pub const WYRM_BEATEN: usize = 4;
pub const FLAME_BACK: usize = 5;
pub const CHEST_KEY: usize = 9;
pub const MET_CAPTAIN: usize = 12;
pub const SENTRY_BEATEN: usize = 15;
pub const CHIEF_BEATEN: usize = 16;
pub const TRUST_WON: usize = 17;
pub const QUEST_GIVEN: usize = 18;
pub const NEWS_HEARD: usize = 19;
pub const HAS_BOAT: usize = 20;
pub const MET_KEEPER: usize = 21;
pub const WATCH_BEATEN: usize = 46;

/// A cell to stand on, in an area; for houses with the number of the house.
#[derive(Clone, Copy, Debug)]
pub struct Place(pub i32, pub i32, pub i32, pub i32);

pub const ELDER: Place = Place(HOUSE, 0, 6, 7);
pub const RANGER: Place = Place(HOUSE, 3, 7, 9);
pub const CAPTAIN: Place = Place(VILLAGE, 0, 21, 8);
pub const BRAZIER: Place = Place(VILLAGE, 0, 21, 15);
pub const KING: Place = Place(CASTLE, 0, 14, 7);
const SHRINE: Place = Place(WORLD, 0, 30, 17);
pub const MEADOW: Place = Place(WORLD, 0, 27, 20);
pub const BANDIT: Place = Place(WORLD, 0, 41, 26);
const PIER: Place = Place(WORLD, 0, 23, 49);
const BEACH: Place = Place(COAST, 0, 9, 21);
pub const WATCH: Place = Place(MOUNTAINS, 0, 32, 23);
pub const HERMIT: Place = Place(MOUNTAINS, 0, 14, 21);
pub const SENTRIES: Place = Place(MOUNTAINS, 0, 18, 14);
pub const CHIEF: Place = Place(MOUNTAINS, 0, 18, 8);
pub const KEY: Place = Place(CAVE, 0, 17, 12);
pub const GATE: Place = Place(CAVE, 0, 24, 19);
pub const WYRM: Place = Place(CAVE, 0, 31, 8);
pub const KEEPER: Place = Place(HAVEN, 0, 17, 13);

/// The doors of the houses in the city.
const DOORS: [(i32, i32); 6] = [(5, 7), (38, 7), (5, 16), (5, 30), (38, 16), (38, 30)];
// The other ways out of an area, as cells to step on.
const CITY_GATE: (i32, i32) = (21, 37);
const CASTLE_GATE: (i32, i32) = (21, 6);
const CASTLE_DOOR: (i32, i32) = (14, 29);
const MOUNTAIN_FOOT: (i32, i32) = (22, 43);
const CAVE_STAIRS: (i32, i32) = (22, 39);
const SALTMERE: (i32, i32) = (21, 13);
const SALTMERE_GATE: (i32, i32) = (15, 25);
// Those of the open land.
const CITY: (i32, i32) = (18, 24);
const CAVE_MOUTH: (i32, i32) = (69, 12);
const PASS: (i32, i32) = (23, 3);

pub struct Bot {
    machine: Box<dyn Machine>,
    pub state: State,
    cells: Vec<i32>,
    width: i32,
    frames: u32,
    limit: u32,
}

impl Bot {
    pub fn new(machine: Box<dyn Machine>, limit: u32) -> Self {
        Self {
            machine,
            state: State::default(),
            cells: Vec::new(),
            width: 1,
            frames: 0,
            limit,
        }
    }

    /// Switches the machine off and on; only its save memory stays.
    pub fn reset(&mut self) {
        self.machine.reset();
        self.state = State::default();
        self.cells.clear();
    }

    /// The save memory, if the game has written to it since this was last asked.
    pub fn take_save(&mut self) -> Option<Vec<u8>> {
        self.machine.take_save()
    }

    pub fn has(&self, flag: usize) -> bool {
        self.state.flags[flag / FLAGS] >> (flag % FLAGS) & 1 != 0
    }

    fn step(&mut self, button: Option<Button>) {
        let mut pad = Pad(0);
        if let Some(button) = button {
            pad.set(button, true);
        }
        self.machine.step([pad, Pad(0)]).expect("it runs");
        self.machine.take_audio(&mut Vec::new());
        self.frames += 1;
        assert!(self.frames < self.limit, "stuck in {:?}", self.state);
        let lines = self.machine.take_log();
        let number = |line: &String| line.parse::<i32>().expect("a number");
        let values: Vec<i32> = lines.iter().map(number).collect();
        if let Some(end) = values.iter().rposition(|v| *v == -1000) {
            self.width = values[end - 1];
            let dozens = values[..end - 1].iter();
            self.cells = dozens
                .flat_map(|v| (0..12).rev().map(move |i| v >> (i * 2) & 3))
                .collect();
        }
        if let Some(from) = values.len().checked_sub(FIELDS) {
            self.state = read(&values[from..]);
        }
    }

    pub fn wait(&mut self, frames: u32) {
        for _ in 0..frames {
            self.step(None);
        }
    }

    pub fn tap(&mut self, button: Button) {
        for _ in 0..3 {
            self.step(Some(button));
        }
        for _ in 0..5 {
            self.step(None);
        }
    }

    /// Whether the player can walk now.
    fn free(&self) -> bool {
        self.state.view == EXPLORE && !self.state.scripted && !self.state.walking
    }

    /// Reads messages, says yes, and strikes the first foe.
    pub fn go_on(&mut self) {
        while !self.free() {
            if self.state.scripted {
                self.tap(Button::A);
            } else {
                self.step(None);
            }
        }
    }

    /// Walks to a place, through doors and fights. Says whether it is there.
    pub fn visit(&mut self, place: Place) {
        self.go_on();
        while !self.is_at(place) {
            let goal = self.next_goal(place);
            let button = self.way_to(goal);
            assert!(button.is_some(), "no way to {goal:?} from {:?}", self.state);
            self.step(button);
            self.go_on();
        }
    }

    /// Visits a place and acts there, upwards unless it is the bandit.
    pub fn act_at(&mut self, place: Place, towards: Button) {
        self.visit(place);
        self.tap(towards);
        self.go_on();
        if self.is_at(place) {
            self.tap(Button::A);
            self.go_on();
        }
    }

    /// Goes to a place above which somebody has to be beaten, until they are.
    pub fn fight_at(&mut self, place: Place, beaten: usize) {
        while !self.has(beaten) {
            self.train();
            self.act_at(place, Button::Up);
        }
    }

    /// Boards the boat at the pier and steers it east, until the party stands on the
    /// other land.
    pub fn sail_away(&mut self) {
        self.visit(PIER);
        self.hold(Button::Down, |bot| bot.state.y > PIER.3);
        self.hold(Button::Right, |bot| bot.state.area == COAST);
        self.hold(Button::Right, |bot| bot.can_reach(SALTMERE.0, SALTMERE.1));
    }

    /// Boards the boat where it was left, beside the other land, and steers it home.
    pub fn sail_home(&mut self) {
        self.visit(BEACH);
        self.hold(Button::Left, |bot| bot.state.area == WORLD);
    }

    /// Keeps going one way, saying yes on it.
    fn hold(&mut self, button: Button, done: impl Fn(&Self) -> bool) {
        while !done(self) {
            self.step(Some(button));
            self.go_on();
        }
    }

    /// The cell where the leader is.
    pub fn cell(&self) -> (i32, i32) {
        (self.state.x, self.state.y)
    }

    /// Whether nothing is between the party and a cell of this area.
    pub fn can_reach(&self, x: i32, y: i32) -> bool {
        self.way_to((x, y)).is_some()
    }

    pub fn is_at(&self, Place(area, house, x, y): Place) -> bool {
        let here = &self.state;
        (here.area, here.x, here.y) == (area, x, y) && (area != HOUSE || here.house == house)
    }

    /// The cell of this area that is on the way to a place. From the city one gets to
    /// the houses and the castle, and from the open land to all else.
    fn next_goal(&self, Place(area, house, x, y): Place) -> (i32, i32) {
        let here = &self.state;
        match (here.area, area) {
            (HOUSE, HOUSE) if here.house == house => (x, y),
            (HOUSE, _) => (6, 11),
            (from, to) if from == to => (x, y),
            (VILLAGE, HOUSE) => DOORS[house as usize],
            (VILLAGE, CASTLE) => CASTLE_GATE,
            (VILLAGE, _) => CITY_GATE,
            (CASTLE, _) => CASTLE_DOOR,
            (CAVE, _) => CAVE_STAIRS,
            (COAST, _) => SALTMERE,
            (HAVEN, _) => SALTMERE_GATE,
            (MOUNTAINS, _) => MOUNTAIN_FOOT,
            (_, CAVE) => CAVE_MOUTH,
            (_, MOUNTAINS) => PASS,
            _ => CITY,
        }
    }

    /// The first step of a shortest way that touches no other script.
    fn way_to(&self, goal: (i32, i32)) -> Option<Button> {
        let steps = [
            (0, 1, Button::Up),
            (0, -1, Button::Down),
            (1, 0, Button::Left),
            (-1, 0, Button::Right),
        ];
        let mut seen = vec![false; self.cells.len()];
        let mut next = VecDeque::from([goal]);
        // From the goal back, so the step that finds the leader is the first.
        while let Some((x, y)) = next.pop_front() {
            for (dx, dy, button) in steps {
                let (x, y) = (x + dx, y + dy);
                if (x, y) == (self.state.x, self.state.y) {
                    return Some(button);
                }
                let at = (y * self.width + x) as usize;
                let inside = x >= 0 && x < self.width && y >= 0 && at < self.cells.len();
                if inside && self.cells[at] == 1 && !seen[at] {
                    seen[at] = true;
                    next.push_back((x, y));
                }
            }
        }
        None
    }

    /// Spends experience in the menu, one level at a time.
    pub fn train(&mut self) {
        while self.state.can_rise >= 0 {
            let who = self.state.can_rise;
            self.tap(Button::Start);
            self.tap(Button::Up);
            self.tap(Button::A);
            for _ in 0..who {
                self.tap(Button::Down);
            }
            self.tap(Button::A);
            for _ in 0..12 {
                self.tap(Button::Left);
            }
            // Might, and body every other time.
            if self.state.level % 2 == 0 {
                self.tap(Button::Down);
                self.tap(Button::Down);
            }
            self.tap(Button::A);
            while !self.free() {
                self.tap(Button::B);
            }
        }
    }

    /// Fights in the meadow by the shrine until everyone has a level.
    pub fn grind(&mut self, level: i32) {
        while self.state.level < level {
            self.visit(MEADOW);
            self.visit(SHRINE);
            if self.state.weakest < 60 {
                self.act_at(SHRINE, Button::Up);
            }
            self.train();
        }
        self.act_at(SHRINE, Button::Up);
    }
}

fn read(values: &[i32]) -> State {
    State {
        view: values[0],
        scripted: values[1] != 0,
        area: values[2],
        house: values[3],
        x: values[4],
        y: values[5],
        walking: values[6] != 0,
        flags: [values[7], values[8]],
        party: values[9],
        weakest: values[10],
        level: values[11],
        can_rise: values[12],
    }
}
