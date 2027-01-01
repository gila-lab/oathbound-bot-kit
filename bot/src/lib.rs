//! Your bot. The site calls [`choose`] whenever it has something to decide.
//!
//! It starts out counting: of all the ways the roles can lie, in how many is a player evil? It votes and picks teams by that,
//! and says whom it suspects. Change anything you like, but keep the `gila_bot::export!` line and the first line of `choose`:
//! the site needs those.

use oathbound::*;

gila_bot::export!(choose);

/// How much likelier a player is to be good when they voted as a good player would, and evil when they voted as an evil one.
const VOTE: f64 = 1.5;

/// Decide what to do. Return one of `game.legal_actions()`, or `Action::Say` with your own words when it is time to talk.
///
/// * `game`: the game as you know it.
/// * `me`: your seat. `game.role(me)` is your role.
/// * `rng`: random numbers, if you want any.
pub fn choose(game: &State, me: usize, rng: &mut Rng) -> Action {
    let evil = game.role(me).is_some_and(Role::is_evil);
    // As an evil player I know who is evil, so I look at the game as the others do.
    let suspicion = if evil { suspicion(game, &game.deals_for_others()) } else { suspicion(game, &game.deals()) };
    let partner = game.knowledge(me).filter(|_| evil).and_then(|knows| knows.evil);
    match game.phase {
        // Me, and those who look best. My partner can stay at home: one Fail is enough.
        Phase::Propose => Action::Propose(best_team(game.team_size(), me, &suspicion, partner, rng)),
        Phase::Talk | Phase::LastTalk => Action::Say(words(game, me, &suspicion, partner)),
        Phase::Vote => {
            let team = game.team().expect("there is a team to vote on");
            let good_enough = if evil {
                team.has(me) || partner.is_some_and(|partner| team.has(partner))
            } else {
                // Nearly as good as the team I would pick. After a fifth rejection evil wins.
                let mine = best_team(team.count(), me, &suspicion, None, rng);
                risk(team, me, &suspicion) <= risk(mine, me, &suspicion) + 0.2 || game.attempt == REJECTIONS
            };
            if good_enough { Action::Approve } else { Action::Reject }
        }
        Phase::Mission => {
            // With both of us on the team, one Fail looks less bad than two.
            let team = game.team().expect("somebody is on the mission");
            let partner_does = partner.is_some_and(|partner| team.has(partner) && partner < me);
            if evil && !partner_does { Action::Fail } else { Action::Succeed }
        }
        // The Oracle knows the Mirage, and votes like it.
        Phase::Shoot => best(game.legal_actions(), |action| match action {
            Action::Shoot(seat) => knew(game, *seat) + rng.unit() / 10.0,
            _ => 0.0,
        }),
        Phase::Over => unreachable!("nobody is asked after the end"),
    }
}

/// How likely each player is to be evil, from 0 to 1, if the roles lie in one of these ways.
fn suspicion(game: &State, deals: &[Deal]) -> [f64; PLAYERS] {
    let (mut all, mut evil) = (0.0, [0.0; PLAYERS]);
    for deal in deals {
        let weight = likely(game, deal);
        all += weight;
        for seat in Seats::evil(deal).each() {
            evil[seat] += weight;
        }
    }
    evil.map(|evil| evil / all)
}

/// How well these roles explain the votes. Evil players like a team with an evil player on it, and good ones don't.
fn likely(game: &State, deal: &Deal) -> f64 {
    let evil = Seats::evil(deal);
    let mut weight = 1.0;
    for round in &game.rounds {
        // The last team is often approved because it has to be.
        let Some(yes) = round.approved_by.filter(|_| round.attempt < REJECTIONS) else { continue };
        let bad = round.team.both(evil).count() > 0;
        for seat in evil.each() {
            weight *= if yes.has(seat) == bad { VOTE } else { 1.0 / VOTE };
        }
    }
    weight
}

/// The suspicion of everyone else on a team together.
fn risk(team: Seats, me: usize, suspicion: &[f64; PLAYERS]) -> f64 {
    team.without(me).each().map(|seat| suspicion[seat]).sum()
}

/// Me, and the others I suspect least.
fn best_team(size: usize, me: usize, suspicion: &[f64; PLAYERS], not: Option<usize>, rng: &mut Rng) -> Seats {
    let luck: [f64; PLAYERS] = std::array::from_fn(|_| rng.unit() / 1000.0);
    let mut others: Vec<usize> = (0..PLAYERS).filter(|&seat| seat != me && Some(seat) != not).collect();
    others.sort_by(|&a, &b| (suspicion[a] + luck[a]).total_cmp(&(suspicion[b] + luck[b])));
    Seats::of(others.into_iter().take(size - 1)).with(me)
}

/// How often this player voted as if they knew the Mirage.
fn knew(game: &State, seat: usize) -> f64 {
    let mirage = (0..PLAYERS).find(|&other| game.role(other) == Some(Role::Mirage));
    let Some(mirage) = mirage else { return 0.0 };
    let votes = game.rounds.iter().filter_map(|round| Some((round, round.approved_by?)));
    votes.map(|(round, yes)| if yes.has(seat) != round.team.has(mirage) { 1.0 } else { -1.0 }).sum()
}

/// Something to say about the team. An empty text is a pass.
fn words(game: &State, me: usize, suspicion: &[f64; PLAYERS], partner: Option<usize>) -> String {
    let Some(team) = game.team() else {
        // Only my partner and I are talking now.
        return "I think the Oracle voted against us more than anyone.".into();
    };
    // Did somebody write about me last time?
    let about_me = game.rounds.iter().rev().nth(1).and_then(|round| {
        let named = |&seat: &usize| seat != me && round.said[seat].contains(&game.names[me]);
        (0..PLAYERS).find(named)
    });
    let others = (0..PLAYERS).filter(|&seat| seat != me && Some(seat) != partner);
    let suspect = others.max_by(|&a, &b| suspicion[a].total_cmp(&suspicion[b])).expect("there are others");
    let name = &game.names[suspect];
    if suspicion[suspect] > 0.5 && team.has(suspect) {
        format!("I don't want {name} on this team.")
    } else if let Some(other) = about_me {
        format!("{}, I'm good. Look at how I voted.", game.names[other])
    } else if suspicion[suspect] > 0.5 {
        format!("This is better than a team with {name}.")
    } else {
        String::new()
    }
}

/// The action with the highest value.
fn best(legal: Vec<Action>, mut value: impl FnMut(&Action) -> f64) -> Action {
    let values = legal.into_iter().map(|action| (value(&action), action));
    values.reduce(|best, next| if next.0 > best.0 { next } else { best }).expect("there is always something to do").1
}
