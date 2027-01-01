//! A game: who may do what, and what happens then.

use crate::*;
use std::collections::VecDeque;
use std::fmt;
use std::rc::Rc;

/// How many players go on each mission.
pub const TEAM_SIZES: [usize; 5] = [2, 3, 4, 3, 4];
/// Evil wins when this many teams in a row are rejected.
pub const REJECTIONS: usize = 5;
/// The most characters in a message, unless the site says something else.
pub const CHARS: usize = 512;

/// The tables a bot can support: there is one.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Table;

impl fmt::Display for Table {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{PLAYERS} players")
    }
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Action {
    /// As the leader, pick the team for the mission.
    Propose(Seats),
    /// Say something to everyone. Nothing (`""`) is a pass.
    Say(String),
    Approve,
    Reject,
    Succeed,
    /// Only evil players can do this.
    Fail,
    /// As the Shadow, guess who the Oracle is.
    Shoot(usize),
}

/// What `Say` is on the site. The words travel beside it.
pub const SAY: u32 = 74;

impl Action {
    /// Its number on the site.
    pub fn number(&self) -> u32 {
        match self {
            Action::Propose(team) => team.0 as u32,
            Action::Approve => 64,
            Action::Reject => 65,
            Action::Succeed => 66,
            Action::Fail => 67,
            Action::Shoot(seat) => 68 + *seat as u32,
            Action::Say(_) => SAY,
        }
    }
    /// The action with this number. A `Say` comes without its words.
    pub fn from_number(number: u32) -> Option<Action> {
        Some(match number {
            0..64 => Action::Propose(Seats(number as u8)),
            64 => Action::Approve,
            65 => Action::Reject,
            66 => Action::Succeed,
            67 => Action::Fail,
            68..74 => Action::Shoot(number as usize - 68),
            SAY => Action::Say(String::new()),
            _ => return None,
        })
    }
}

/// What the players are doing now.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Phase {
    /// The leader picks a team.
    Propose,
    /// Everyone says something about it, at the same time.
    Talk,
    /// Everyone approves or rejects it, at the same time.
    Vote,
    /// The team plays its cards.
    Mission,
    /// Good has won three missions. The two evil players each say something.
    LastTalk,
    /// The Shadow guesses who the Oracle is.
    Shoot,
    Over,
}

/// How a game ended.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Ending {
    ThreeFailed,
    FiveRejected,
    OracleFound,
    OracleSafe,
}

impl Ending {
    pub fn winner(self) -> Side {
        if self == Ending::OracleSafe { Side::Good } else { Side::Evil }
    }
}

/// One proposed team and what came of it.
#[derive(Clone, PartialEq, Debug)]
pub struct Round {
    /// 1 to 5.
    pub mission: usize,
    /// 1 for the first team proposed for this mission, up to 5.
    pub attempt: usize,
    pub leader: usize,
    pub team: Seats,
    /// What each player said. Nothing is a pass, and it is also nothing until everyone has spoken.
    pub said: [Rc<str>; PLAYERS],
    /// Who approved, once everyone has voted.
    pub approved_by: Option<Seats>,
    /// How many played Fail, once the mission is over. One is enough to fail it.
    pub fails: Option<usize>,
}

impl Round {
    /// Whether the team went on the mission. A tie isn't enough.
    pub fn approved(&self) -> bool {
        self.approved_by.is_some_and(|yes| yes.count() * 2 > PLAYERS)
    }
}

/// A game as one player knows it, or with everybody's role.
#[derive(Clone, PartialEq, Debug)]
pub struct State {
    /// What you know from the start. `None` when somebody runs a game and sees everything.
    pub knows: Option<Knowledge>,
    /// Everybody's role, in a game that somebody runs, or after [`State::suppose`].
    pub roles: Option<Deal>,
    /// What the players are called, as they write it to each other.
    pub names: Vec<String>,
    /// The most characters in a message.
    pub chars: usize,
    pub phase: Phase,
    /// 1 to 5.
    pub mission: usize,
    /// 1 for the first team proposed for this mission, up to 5.
    pub attempt: usize,
    /// Who proposes this team, or proposed it.
    pub leader: usize,
    /// How many missions succeeded and failed.
    pub successes: usize,
    pub failures: usize,
    /// Every team so far. The last one is the one being talked about.
    pub rounds: Vec<Round>,
    /// What the evil players said at the end.
    pub last_words: [Rc<str>; PLAYERS],
    /// Who the Shadow took for the Oracle.
    pub shot: Option<usize>,
    pub ending: Option<Ending>,
    /// Who still has to act, whoever is next first.
    turns: Vec<usize>,
    /// What those who have acted did, until everyone has.
    votes: Seats,
    fails: usize,
    held: [Rc<str>; PLAYERS],
    /// The mission cards each player played, true for Fail. Of the others you only know how many failed, so theirs are empty.
    cards: [Vec<bool>; PLAYERS],
    /// Words that were said before their turn came ([`State::will_hear`]), and all those used so far.
    coming: VecDeque<Rc<str>>,
    texts: Vec<Rc<str>>,
}

fn nothing() -> [Rc<str>; PLAYERS] {
    std::array::from_fn(|_| Rc::from(""))
}

impl State {
    /// A new game in which everybody's role is known.
    pub fn new(roles: Deal, leader: usize, names: Vec<String>, chars: usize) -> State {
        State {
            knows: None,
            roles: Some(roles),
            names,
            chars,
            phase: Phase::Propose,
            mission: 1,
            attempt: 1,
            leader,
            successes: 0,
            failures: 0,
            rounds: Vec::new(),
            last_words: nothing(),
            shot: None,
            ending: None,
            turns: vec![leader],
            votes: Seats::NONE,
            fails: 0,
            held: nothing(),
            cards: Default::default(),
            coming: VecDeque::new(),
            texts: Vec::new(),
        }
    }

    /// A new game as one player knows it. `cards` is what they will play on their missions, true for Fail.
    pub fn known(knows: Knowledge, cards: Vec<bool>, leader: usize, names: Vec<String>, chars: usize) -> State {
        let mut game = State { knows: Some(knows), roles: None, ..State::new(ROLES, leader, names, chars) };
        game.cards[knows.seat] = cards;
        game
    }

    // ----- what you know -----

    /// Whose turn it is. When everyone acts at the same time, that is you first.
    pub fn current(&self) -> usize {
        *self.turns.first().expect("the game is over, or it goes on with roles that you don't know: see `suppose`")
    }
    /// Everyone who still has to act, whoever is next first.
    pub fn turns(&self) -> &[usize] {
        &self.turns
    }
    pub fn is_over(&self) -> bool {
        self.phase == Phase::Over
    }
    /// How many players go on this mission.
    pub fn team_size(&self) -> usize {
        TEAM_SIZES[self.mission - 1]
    }
    /// The team that is talked about, voted on or on its mission.
    pub fn team(&self) -> Option<Seats> {
        matches!(self.phase, Phase::Talk | Phase::Vote | Phase::Mission)
            .then(|| self.rounds[self.rounds.len() - 1].team)
    }
    /// The teams that went on a mission that is over.
    pub fn missions(&self) -> impl Iterator<Item = &Round> {
        self.rounds.iter().filter(|round| round.fails.is_some())
    }
    /// The mission cards a player played, true for Fail, if you know them: your own.
    pub fn cards(&self, seat: usize) -> &[bool] {
        &self.cards[seat]
    }
    /// What `seat` knows from the start, if you may know that.
    pub fn knowledge(&self, seat: usize) -> Option<Knowledge> {
        self.knows.filter(|knows| knows.seat == seat).or(self.roles.map(|roles| Knowledge::of(seat, &roles)))
    }
    /// The role of a player, if you know it.
    pub fn role(&self, seat: usize) -> Option<Role> {
        if let Some(roles) = self.roles {
            return Some(roles[seat]);
        }
        let knows = self.knows?;
        match knows.role {
            role if seat == knows.seat => Some(role),
            Role::Oracle | Role::Shadow if knows.evil == Some(seat) => Some(Role::Mirage),
            Role::Mirage if knows.evil == Some(seat) => Some(Role::Shadow),
            _ => None,
        }
    }
    /// The two evil players, if you know both.
    pub fn evil(&self) -> Option<Seats> {
        let evil = Seats::of((0..PLAYERS).filter(|&seat| self.role(seat).is_some_and(Role::is_evil)));
        (evil.count() == 2).then_some(evil)
    }

    /// Every way the roles can lie, as far as you can know: it fits what you know from the start, and no mission had more
    /// Fails than evil players.
    pub fn deals(&self) -> Vec<Deal> {
        let fits = |deal: &Deal| {
            let Some(knows) = self.knows else { return self.roles.is_none_or(|roles| roles == *deal) };
            let others = Seats::evil(deal).without(knows.seat);
            let mut mine = self.cards[knows.seat].iter().copied();
            Knowledge::of(knows.seat, deal) == knows
                && self.missions().all(|round| {
                    let my_fail = round.team.has(knows.seat) && mine.next() == Some(true);
                    round.fails.unwrap_or(0).saturating_sub(my_fail as usize) <= round.team.both(others).count()
                })
        };
        every_deal().into_iter().filter(fits).collect()
    }
    /// Every way the roles can lie for somebody who only sees what everyone sees.
    pub fn deals_for_others(&self) -> Vec<Deal> {
        let fits = |deal: &Deal| {
            let evil = Seats::evil(deal);
            self.missions().all(|round| round.fails.unwrap_or(0) <= round.team.both(evil).count())
        };
        every_deal().into_iter().filter(fits).collect()
    }
    /// The same game with these roles, so that you can play it on to the end.
    pub fn suppose(&self, deal: Deal) -> State {
        State { roles: Some(deal), ..self.clone() }
    }

    // ----- doing things -----

    /// What the player to move may do. When it is time to talk there is only the pass: say what you like instead.
    pub fn legal_actions(&self) -> Vec<Action> {
        match self.phase {
            Phase::Propose => {
                let size = self.team_size();
                (0..64).map(Seats).filter(|team| team.count() == size).map(Action::Propose).collect()
            }
            Phase::Talk | Phase::LastTalk => vec![Action::Say(String::new())],
            Phase::Vote => vec![Action::Approve, Action::Reject],
            Phase::Mission if self.role(self.current()).is_some_and(|role| !role.is_evil()) => vec![Action::Succeed],
            Phase::Mission => vec![Action::Succeed, Action::Fail],
            Phase::Shoot => {
                let good = |&seat: &usize| self.role(seat).is_none_or(|role| !role.is_evil());
                (0..PLAYERS).filter(good).map(Action::Shoot).collect()
            }
            Phase::Over => Vec::new(),
        }
    }

    /// Do an action for the player to move ([`State::current`]). When everyone acts at the same time, nothing shows until
    /// the last of them has.
    pub fn apply(&mut self, action: Action) {
        let seat = self.current();
        self.turns.remove(0);
        match action {
            Action::Propose(team) => {
                let (mission, attempt, leader) = (self.mission, self.attempt, self.leader);
                let round = Round { mission, attempt, leader, team, said: nothing(), approved_by: None, fails: None };
                self.rounds.push(round);
                self.start(Phase::Talk, self.round_the_table());
            }
            Action::Say(text) => {
                let text: Rc<str> = text.into();
                self.held[seat] = text.clone();
                self.texts.push(text);
                if self.turns.is_empty() {
                    let said = std::mem::replace(&mut self.held, nothing());
                    if self.phase == Phase::LastTalk {
                        self.last_words = said;
                        let shadow = (0..PLAYERS).find(|&seat| self.role(seat) == Some(Role::Shadow));
                        self.start(Phase::Shoot, shadow.into_iter().collect());
                    } else {
                        self.round().said = said;
                        self.start(Phase::Vote, self.round_the_table());
                    }
                }
            }
            Action::Approve | Action::Reject => {
                if action == Action::Approve {
                    self.votes = self.votes.with(seat);
                }
                if self.turns.is_empty() {
                    self.round().approved_by = Some(std::mem::take(&mut self.votes));
                    self.after_vote();
                }
            }
            Action::Succeed | Action::Fail => {
                let fail = action == Action::Fail;
                self.fails += fail as usize;
                if self.knows.is_none() {
                    self.cards[seat].push(fail);
                }
                if self.turns.is_empty() {
                    let fails = std::mem::take(&mut self.fails);
                    self.round().fails = Some(fails);
                    self.after_mission(fails > 0);
                }
            }
            Action::Shoot(target) => {
                self.shot = Some(target);
                let found = self.role(target) == Some(Role::Oracle);
                self.end(if found { Ending::OracleFound } else { Ending::OracleSafe });
            }
        }
    }

    /// This is what will be said next. For those who run a game and do actions by their number.
    pub fn will_hear(&mut self, text: &str) {
        self.coming.push_back(text.into());
    }
    /// The words of the next `Say`, if they are known already.
    pub fn next_words(&self) -> Option<&str> {
        self.coming.front().map(|text| &**text)
    }
    pub fn take_next_words(&mut self) -> Option<String> {
        self.coming.pop_front().map(|text| text.to_string())
    }
    /// Everything said so far, in the order of the `Say`s.
    pub fn texts(&self) -> &[Rc<str>] {
        &self.texts
    }
    /// When several players act at the same time, put `seat` first.
    pub fn take_turn_first(&mut self, seat: usize) {
        if let Some(at) = self.turns.iter().position(|&other| other == seat) {
            self.turns[..=at].rotate_right(1);
        }
    }

    fn round(&mut self) -> &mut Round {
        self.rounds.last_mut().expect("a team was proposed")
    }
    fn round_the_table(&self) -> Vec<usize> {
        (0..PLAYERS).map(|i| (self.leader + i) % PLAYERS).collect()
    }
    fn start(&mut self, phase: Phase, turns: Vec<usize>) {
        self.phase = phase;
        self.turns = turns;
    }
    fn end(&mut self, ending: Ending) {
        self.ending = Some(ending);
        self.start(Phase::Over, Vec::new());
    }

    fn after_vote(&mut self) {
        let round = self.round();
        if round.approved() {
            let team = round.team.each().collect();
            return self.start(Phase::Mission, team);
        }
        if self.attempt == REJECTIONS {
            return self.end(Ending::FiveRejected);
        }
        self.attempt += 1;
        self.next_leader();
    }

    fn after_mission(&mut self, failed: bool) {
        if failed {
            self.failures += 1;
        } else {
            self.successes += 1;
        }
        if self.failures == 3 {
            return self.end(Ending::ThreeFailed);
        }
        if self.successes == 3 {
            return self.start(Phase::LastTalk, self.evil().map_or(Vec::new(), |evil| evil.each().collect()));
        }
        self.mission += 1;
        self.attempt = 1;
        self.next_leader();
    }

    fn next_leader(&mut self) {
        self.leader = (self.leader + 1) % PLAYERS;
        self.start(Phase::Propose, vec![self.leader]);
    }

    /// Whether `seat` is on the side that won.
    pub fn won(&self, seat: usize) -> bool {
        self.ending.is_some_and(|ending| self.role(seat).map(Role::side) == Some(ending.winner()))
    }
}
