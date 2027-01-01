//! Who is who, and what each role knows.

use crate::Rng;
use std::fmt;

/// A game has always six players.
pub const PLAYERS: usize = 6;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Side {
    Good,
    Evil,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Role {
    /// Good. Knows that the Mirage is evil, but not who the Shadow is.
    Oracle,
    /// Good. Knows that of two players one is the Oracle and the other the Mirage, but not which.
    Sentinel,
    /// Good, and knows nothing. There are two.
    Loyalist,
    /// Evil. Knows the Mirage, and has one guess at the Oracle when good has won three missions.
    Shadow,
    /// Evil. Knows the Shadow.
    Mirage,
}

impl Role {
    pub const ALL: [Role; 5] = [Role::Oracle, Role::Sentinel, Role::Loyalist, Role::Shadow, Role::Mirage];

    pub fn side(self) -> Side {
        if matches!(self, Role::Shadow | Role::Mirage) { Side::Evil } else { Side::Good }
    }
    pub fn is_evil(self) -> bool {
        self.side() == Side::Evil
    }
    /// As in a question: "oracle".
    pub fn name(self) -> &'static str {
        match self {
            Role::Oracle => "oracle",
            Role::Sentinel => "sentinel",
            Role::Loyalist => "loyalist",
            Role::Shadow => "shadow",
            Role::Mirage => "mirage",
        }
    }
    pub fn from_name(name: &str) -> Option<Role> {
        Role::ALL.into_iter().find(|role| role.name() == name)
    }
}

/// The role in each seat.
pub type Deal = [Role; PLAYERS];

/// The six roles of every game.
pub const ROLES: Deal = [Role::Oracle, Role::Sentinel, Role::Loyalist, Role::Loyalist, Role::Shadow, Role::Mirage];

/// All 360 ways to give out the roles.
pub fn every_deal() -> Vec<Deal> {
    fn give(seat: usize, deal: &mut Deal, left: &mut [u8; 5], all: &mut Vec<Deal>) {
        if seat == PLAYERS {
            return all.push(*deal);
        }
        for role in Role::ALL {
            if left[role as usize] > 0 {
                left[role as usize] -= 1;
                deal[seat] = role;
                give(seat + 1, deal, left, all);
                left[role as usize] += 1;
            }
        }
    }
    let mut all = Vec::with_capacity(360);
    give(0, &mut [Role::Loyalist; PLAYERS], &mut [1, 1, 2, 1, 1], &mut all);
    all
}

/// The roles, shuffled.
pub fn random_deal(rng: &mut Rng) -> Deal {
    let mut deal = ROLES;
    for last in (1..PLAYERS).rev() {
        deal.swap(last, rng.below(last + 1));
    }
    deal
}

/// What a player knows from the start.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Knowledge {
    pub seat: usize,
    pub role: Role,
    /// Another player who is evil for certain: the Mirage for the Oracle, and the partner for the evil players.
    pub evil: Option<usize>,
    /// For the Sentinel: one of these is the Oracle and the other the Mirage.
    pub pair: Option<[usize; 2]>,
}

impl Knowledge {
    pub fn of(seat: usize, deal: &Deal) -> Knowledge {
        let find = |role| deal.iter().position(|&r| r == role).expect("every role is dealt");
        let evil = match deal[seat] {
            Role::Oracle | Role::Shadow => Some(find(Role::Mirage)),
            Role::Mirage => Some(find(Role::Shadow)),
            _ => None,
        };
        let (oracle, mirage) = (find(Role::Oracle), find(Role::Mirage));
        let pair = (deal[seat] == Role::Sentinel).then(|| [oracle.min(mirage), oracle.max(mirage)]);
        Knowledge { seat, role: deal[seat], evil, pair }
    }
}

/// Some of the players, such as a mission's team.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct Seats(pub u8);

impl Seats {
    pub const NONE: Seats = Seats(0);
    pub const ALL: Seats = Seats((1 << PLAYERS) - 1);

    pub fn of(seats: impl IntoIterator<Item = usize>) -> Seats {
        seats.into_iter().fold(Seats::NONE, Seats::with)
    }
    pub fn has(self, seat: usize) -> bool {
        self.0 >> seat & 1 == 1
    }
    pub fn with(self, seat: usize) -> Seats {
        Seats(self.0 | 1 << seat)
    }
    pub fn without(self, seat: usize) -> Seats {
        Seats(self.0 & !(1 << seat))
    }
    pub fn count(self) -> usize {
        self.0.count_ones() as usize
    }
    /// The seats in it, from low to high.
    pub fn each(self) -> impl Iterator<Item = usize> {
        (0..PLAYERS).filter(move |&seat| self.has(seat))
    }
    /// The evil players of a deal.
    pub fn evil(deal: &Deal) -> Seats {
        Seats::of((0..PLAYERS).filter(|&seat| deal[seat].is_evil()))
    }
    /// Who is in both.
    pub fn both(self, other: Seats) -> Seats {
        Seats(self.0 & other.0)
    }
}

impl fmt::Debug for Seats {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.debug_set().entries(self.each()).finish()
    }
}
