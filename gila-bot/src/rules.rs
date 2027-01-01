//! Oathbound's rules, as the interface and the tools use them. The rules themselves are in `oathbound/`.

use crate::game::{Game, Setup, Waiting, number, numbers, players_of, setup};
pub use oathbound::{Action, Rng, State, Table};
use oathbound::{CHARS, Knowledge, PLAYERS, Phase, Role, Seats, random_deal};
use serde_json::{Value, json};

/// Where the site finds what a bot says: see [`crate::words`]. It asks after every answer.
#[cfg(target_arch = "wasm32")]
#[unsafe(no_mangle)]
extern "C" fn gila_say() -> *const u8 {
    crate::words()
}

impl crate::game::Table for Table {
    fn players(&self) -> usize {
        PLAYERS
    }
    fn code(&self) -> String {
        PLAYERS.to_string()
    }
    fn read(code: &str) -> Option<Table> {
        (code == "6").then_some(Table)
    }
}

/// What the site would make of a message: one line, without what can't be seen, and cut at the limit.
fn clean(text: &str, chars: usize) -> String {
    let unseen = |c: char| {
        c.is_control()
            || matches!(c, '\u{ad}' | '\u{200b}'..='\u{200f}' | '\u{2028}'..='\u{202e}' | '\u{2060}'..='\u{206f}' | '\u{feff}')
    };
    let text: String = text.chars().map(|c| if c.is_whitespace() { ' ' } else { c }).filter(|&c| !unseen(c)).collect();
    let text = text.split(' ').filter(|word| !word.is_empty()).collect::<Vec<_>>().join(" ");
    text.chars().take(chars).collect::<String>().trim_end().into()
}

fn strings(json: &Setup, key: &str) -> Result<Vec<String>, String> {
    let list = json.get(key).and_then(Value::as_array).ok_or(format!("\"{key}\" isn't a list"))?;
    list.iter().map(|text| text.as_str().map(String::from).ok_or(format!("\"{key}\" has {text} in it"))).collect()
}

fn about(knows: &Knowledge) -> Value {
    json!({ "role": knows.role.name(), "evil": knows.evil, "pair": knows.pair })
}

fn knowledge(me: &Value, seat: usize) -> Option<Knowledge> {
    let other = |seat: &Value| seat.as_u64().map(|seat| seat as usize).filter(|&seat| seat < PLAYERS);
    let role = Role::from_name(me["role"].as_str()?)?;
    let evil = other(&me["evil"]);
    let pair = match me["pair"].as_array() {
        Some(pair) => Some([other(pair.first()?)?, other(pair.get(1)?)?]),
        None => None,
    };
    // Everyone knows what goes with their role.
    let knows = evil.is_some() == matches!(role, Role::Oracle | Role::Shadow | Role::Mirage);
    (knows && pair.is_some() == (role == Role::Sentinel)).then_some(Knowledge { seat, role, evil, pair })
}

impl Game for State {
    const ID: &str = "oathbound";
    const SUPPORTS: &str = r#"{"players":[6]}"#;
    const SECRETS: bool = true;
    const TEAMS: bool = true;
    type Table = Table;
    type Action = Action;

    fn tables(supports: &Value) -> Result<Vec<Table>, String> {
        Ok(players_of(supports, &[PLAYERS])?.into_iter().map(|_| Table).collect())
    }
    fn number(action: Action) -> u32 {
        action.number()
    }

    fn start(setup: &Setup, seat: usize) -> Result<State, String> {
        let (players, leader) = (number(setup, "players")? as usize, number(setup, "leader")? as usize);
        let (names, chars) = (strings(setup, "names")?, number(setup, "chars")? as usize);
        if players != PLAYERS || leader >= PLAYERS || names.len() != PLAYERS {
            return Err("\"players\", \"leader\" and \"names\" don't fit".into());
        }
        // The arena knows everybody's role, and a question has only what the bot knows.
        if let Ok(roles) = numbers::<usize>(setup, "roles") {
            let roles: Option<Vec<Role>> = roles.into_iter().map(|role| Role::ALL.get(role).copied()).collect();
            let roles = roles.and_then(|roles| roles.try_into().ok()).ok_or("\"roles\" isn't six roles")?;
            return Ok(State::new(roles, leader, names, chars));
        }
        let knows = knowledge(&setup["me"], seat).ok_or("\"me\" isn't a role and what it knows")?;
        let cards = numbers::<u32>(setup, "cards")?.into_iter().map(|card| card == Action::Fail.number()).collect();
        let mut game = State::known(knows, cards, leader, names, chars);
        for text in strings(setup, "said")? {
            game.will_hear(&text);
        }
        Ok(game)
    }
    fn waiting(&self) -> Waiting {
        match self.phase {
            Phase::Over => Waiting::Over,
            Phase::Propose | Phase::Shoot => Waiting::For(self.current()),
            _ => Waiting::Together(self.turns().to_vec()),
        }
    }
    fn legal_numbers(&self) -> Vec<u32> {
        self.legal_actions().iter().map(Action::number).collect()
    }
    fn act(&mut self, action: u32) -> Result<(), String> {
        let mut action = Action::from_number(action).ok_or(format!("{action} isn't an action"))?;
        // The cards of a mission come shuffled: you can't know whose Fail it is.
        let card = self.phase == Phase::Mission && matches!(action, Action::Succeed | Action::Fail);
        if !card && !self.legal_actions().contains(&action) {
            return Err(format!("{} isn't legal", action.number()));
        }
        if let Action::Say(text) = &mut action {
            *text = self.take_next_words().ok_or("\"said\" is too short")?;
        }
        self.apply(action);
        Ok(())
    }
    fn go_to(&mut self, seat: usize) {
        self.take_turn_first(seat);
    }

    fn words(action: &Action) -> Option<String> {
        if let Action::Say(text) = action { Some(clean(text, CHARS)) } else { None }
    }
    fn hear(&mut self, words: &str) -> Result<(), String> {
        let length = words.chars().count();
        if length > self.chars {
            return Err(format!("said something of {length} characters, and the most is {}", self.chars));
        }
        self.will_hear(words);
        Ok(())
    }

    fn deal(_table: Table, rng: &mut Rng) -> Setup {
        setup(json!({
            "players": PLAYERS,
            "leader": rng.below(PLAYERS),
            "chars": CHARS,
            "names": (0..PLAYERS).map(|seat| format!("Seat {seat}")).collect::<Vec<_>>(),
            "roles": random_deal(rng).map(|role| role as usize),
        }))
    }
    fn told(&self, setup: &Setup, events: &[u32], seat: usize) -> (Setup, Vec<u32>) {
        let (mut setup, mut events) = (setup.clone(), events.to_vec());
        setup.remove("roles");
        let cards = self.cards(seat).iter().map(|&fail| if fail { Action::Fail } else { Action::Succeed });
        setup.insert("cards".into(), json!(cards.map(|card| card.number()).collect::<Vec<_>>()));
        setup.insert("me".into(), about(&self.knowledge(seat).expect("the arena knows everything")));
        setup.insert("said".into(), json!(self.texts().iter().map(|text| &**text).collect::<Vec<_>>()));
        // Of a mission's cards only the number of Fails is known.
        let is_card = |event: u32| event == Action::Succeed.number() || event == Action::Fail.number();
        for cards in events.chunk_by_mut(|&a, &b| is_card(a) && is_card(b)) {
            cards.sort_by(|a, b| b.cmp(a));
        }
        (setup, events)
    }
    /// The winners and then the others, each by seat.
    fn places(&self) -> Vec<usize> {
        let (mut places, others): (Vec<usize>, Vec<usize>) = (0..PLAYERS).partition(|&seat| State::won(self, seat));
        places.extend(others);
        places
    }
    fn won(&self, seat: usize) -> bool {
        State::won(self, seat)
    }
    fn seen_by(&self, seat: usize) -> Value {
        let seats = |seats: Seats| seats.each().collect::<Vec<_>>();
        let texts = |said: &[std::rc::Rc<str>]| said.iter().map(|text| text.to_string()).collect::<Vec<_>>();
        let rounds = self.rounds.iter().map(|round| {
            json!({
                "mission": round.mission,
                "attempt": round.attempt,
                "leader": round.leader,
                "team": seats(round.team),
                "said": texts(&round.said),
                "approved": round.approved_by.map(seats),
                "fails": round.fails,
            })
        });
        json!({
            "me": self.knowledge(seat).map(|knows| about(&knows)),
            "cards": self.cards(seat),
            "phase": format!("{:?}", self.phase),
            "leader": self.leader,
            "mission": self.mission,
            "attempt": self.attempt,
            "won": [self.successes, self.failures],
            "team": self.team().map(seats),
            "rounds": rounds.collect::<Vec<_>>(),
            "lastWords": texts(&self.last_words),
            "shot": self.shot,
            "ending": self.ending.map(|ending| format!("{ending:?}")),
            "roles": self.roles.filter(|_| self.is_over()).map(|roles| roles.map(Role::name)),
        })
    }

    fn chapter(&self) -> Option<String> {
        Some(match self.phase {
            Phase::LastTalk | Phase::Shoot => "The Shadow's guess".into(),
            _ => format!("Mission {}, team {}", self.mission, self.attempt),
        })
    }
    fn describe(&self, name: &dyn Fn(usize) -> String) -> String {
        let mut text = format!("  Missions won: {} by good, {} by evil\n", self.successes, self.failures);
        for seat in 0..PLAYERS {
            let role = self.role(seat).map_or(String::new(), |role| format!(" {}", role.name()));
            let team = self.team().is_some_and(|team| team.has(seat));
            let leads = if self.leader == seat { ", leads" } else { "" };
            text +=
                &format!("  Seat {seat} ({}){role}{leads}{}\n", name(seat), if team { ", on the team" } else { "" });
        }
        text
    }
    fn action_text(&self, action: u32) -> String {
        match Action::from_number(action) {
            Some(Action::Propose(team)) => format!("the team {team:?}"),
            Some(Action::Approve) => "approve".into(),
            Some(Action::Reject) => "reject".into(),
            Some(Action::Succeed) => "Success".into(),
            Some(Action::Fail) => "Fail".into(),
            Some(Action::Shoot(seat)) => format!("seat {seat} is the Oracle"),
            Some(Action::Say(_)) => match self.next_words() {
                Some("") => "pass".into(),
                Some(words) => format!("\"{words}\""),
                None => "say something".into(),
            },
            None => format!("no such action: {action}"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cleans_messages() {
        assert_eq!(clean("  Hello\n\tyou\u{200b}  all ", 512), "Hello you all");
        assert_eq!(clean("éé é", 3), "éé");
        assert_eq!(clean("", 512), "");
    }
}
