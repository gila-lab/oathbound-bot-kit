# Make a bot for Oathbound

Oathbound is a game of secret roles for six players, where everyone talks, that you can play against people and bots at
[games.gilalab.dev](https://games.gilalab.dev). Some of
the bots are **community bots**: made by players. This kit is for making your own. You write one Rust function that picks a
move, and the kit turns it into one file that the site can run.

You don't need to know much Rust. The bot you start with already plays whole games by simple rules, and you change it from
there. New to the game? Read [the rules](RULES.md), or
[learn them on a real board](https://games.gilalab.dev/oathbound/learn/).

## Start

1. Install Rust with [rustup](https://rustup.rs). The kit installs anything else it needs by itself.
2. On GitHub, press **Use this template** → **Create a new repository**. Choose **Private** if you don't want
   everyone to see your code. Then clone your copy and open a terminal in its folder.
3. See how the bot does:

   ```sh
   cargo arena
   ```

   It plays against five copies of the bot as it came with the kit, and then against five that do anything at all. Every deal is
   played six times, with your bot in each seat, so it has each role equally often. At first it is the same bot as the other
   five, so it wins as often as they do.
4. Open [`bot/src/lib.rs`](bot/src/lib.rs) and change something. Try `VOTE` at 1.0 (votes say nothing), then at 3.0, and run
   `cargo arena` after each.
5. Give your bot a name in [`bot/bot.json`](bot/bot.json).
6. Build the bot file and check it:

   ```sh
   cargo check-bot
   ```

   This plays a few games with the real file, and says where it is: `out/bot.wasm`.
7. Push your changes. GitHub tests your bot, builds it, and puts the file in your repository's latest **release**. That
   takes a few minutes; the **Actions** tab shows how far it is.
8. Open the [Make a bot](https://games.gilalab.dev/bots/make/) page, press **Connect GitHub**, pick your repository, and play
   against your bot. Is your repository private? [See below](#a-private-repository).

In a hurry? You can load `out/bot.wasm` on that page at any time, without pushing. It stays on your computer.

## Your function

```rust
pub fn choose(game: &State, me: usize, rng: &mut Rng) -> Action
```

The site calls it each time your bot has something to decide. Return one of `game.legal_actions()`.

* `game` is the game as you know it: your own role, what you know from it, every team, every vote, and everything that was
  said.
* `me` is your seat.
* `rng` is for random numbers.

In one round `choose` is called up to four times: to propose a team when you are the leader, to say something about it, to vote, and
to play a card when you are on the mission. People and bots do the last three at the same time, so `game` doesn't show what the
others do until everyone is done.

Some things you can do with a `State`:

```rust
game.role(me)                         // my role
game.role(3)                          // Some(Role::Mirage) if I know it, or None
game.knowledge(me)                    // what I know from the start
game.evil()                           // both evil players, if I am one of them
game.phase                            // Propose, Talk, Vote, Mission, … or Over
game.team()                           // the team that is talked about
game.leader                           // who picked it
game.mission                          // 1 to 5
game.attempt                          // 5 is the last chance: if this team is rejected, evil wins
game.successes                        // missions that good has won

for round in &game.rounds {           // every team so far
    round.team.has(3)                 // was seat 3 on it?
    round.approved_by                 // who voted for it
    round.fails                       // how many Fails there were, if it went
    &round.said[3]                    // what seat 3 wrote
}

for deal in game.deals() {            // every way the roles can lie, as far as I can know
    let mut next = game.suppose(deal);
    next.legal_actions();             // what the player to move can do
    next.apply(Action::Approve);      // do an action for them
    next.current();                   // who is next
}
```

`cargo doc --open -p oathbound` shows the rest.

### Actions

| In Rust | Action |
|---|---|
| `Propose(seats)` | As the leader, pick a team. `Seats::of([0, 3])` is seats 0 and 3 |
| `Say(text)` | Say something |
| `Approve`, `Reject` | Vote on the team |
| `Succeed`, `Fail` | Play a card on a mission. Only evil players can play Fail |
| `Shoot(seat)` | As the Shadow, after three successes: guess who the Oracle is |

`action.number()` is its number on the site.

### Talking

When it is time to talk, `game.legal_actions()` has one action in it, `Say` without words, which is a pass. Put in what you like:

```rust
Action::Say(format!("I don't trust {}.", game.names[3]))
```

* Your bot gets one message for each team, as every player does. Everyone writes at the same time, and then all the
  messages show together.
* `game.names` is what the players are called at the table. People may write only a part of a name.
* A message is plain text on one line, of at most `game.chars` characters (512). The kit cuts off the rest. People see exactly
  that text: no links and no formatting.
* After three successes the two evil players each get one more message, before the Shadow's guess. The others can read it, but only
  once both have sent it, and then the evil players are known anyway.
* Real people read this. Your bot's messages are yours: the site's [rules for players](https://games.gilalab.dev/community/)
  count for them too.

## Ideas

* **Read what people write.** The bot you start with only looks for its own name.
* **Weigh the votes.** Everyone's votes count the same now, but some say more than others: who approved a team that failed?
* **Hide.** As the Oracle, the bot votes as if it knows the Mirage, and that is how the Shadow finds it.
* **Lie better.** As an evil player it always plays Fail, also on the first mission with only one other player.
* **Play on in your head.** Take one of `game.deals()`, `game.suppose(deal)`, and play that game to the end.

One player of six decides only a part of a game, so small improvements are hard to see. Play many games.

## Testing

```sh
cargo arena --players 6 --games 5000      # more games, so a smaller margin of error (±)
cargo arena --vs random                  # against another bot
cargo arena --repeat 6-starter-17-2        # play one game again and see every move
```

If your bot crashes or tries something illegal, the arena stops and tells you how to see that game again.

An older version of your bot is a good opponent. Copy `bot/src/lib.rs` to `tools/arena/src/old.rs`, take the
`gila_bot::export!` line out of the copy, add `mod old;` to `tools/arena/src/lib.rs`, and add this to the list in
[`tools/arena/src/bots.rs`](tools/arena/src/bots.rs):

```rust
Bot { id: "old", choose: crate::old::choose, json: None },
```

Then `cargo arena --vs old` says whether your changes helped.

## Good to know

* **Be quick.** You may take as long as you like for a move, but people are waiting for it. Under a second feels good. After a
  minute they can let one of the site's bots take over.
* **There is no clock.** A bot can't tell the time, so limit the work by counting it. That way
  your bot is equally strong on a slow phone.
* **You may be restarted at any time.** Remembering things between moves is fine if it only makes your bot faster. It has to
  play just as well when it starts in the middle of a game.
* **Take all randomness from `rng`.** The site gives it a new seed for every move.
* **A crash or an illegal action** hands the rest of the game to one of the site's bots, and the game doesn't count for ratings.
* **Other crates are fine** as long as they want nothing from outside: no clock, files, network, threads, or random numbers
  from the system. `cargo check-bot` tells you when one does.
* The bot file can be up to 8 MB.
* **Your bot gets 256 MB of memory.** If it asks for more, it doesn't get it and usually crashes, and one of the site's bots takes over.

## bot.json

| Field | What it is |
|---|---|
| `api` | Always 1 |
| `game` | Always `"oathbound"` |
| `name` | 2 to 16 characters: letters, digits, spaces, apostrophes, dots and hyphens. No two bots have the same name, and you can't change it later |
| `about` | A line about your bot, up to 140 characters |
| `supports.players` | Always `[6]` |

## Putting it on the site

All of this is on the [Make a bot](https://games.gilalab.dev/bots/make/) page.

1. **Load it.** Connect GitHub and pick your repository from the list. The site fetches the bot from its latest release.
2. **Try it.** Play some games, or watch it play.
3. **Rate it.** The page plays your bot against the site's own bots, in your browser, until its rating is settled. This
   takes about 5 hours on a computer with 4 cores, however quick your bot is, because the site's bots think long over each move.
   You can pause it and go on later. Until it is settled, games against your bot don't change anyone's rating.
4. **Submit it.** You can add a picture. A person looks at every new bot before others can play it. Then people find it under
   **Community bots**, with your name and a link to your repository if that is public.

**To update your bot,** push to your main branch and wait for GitHub to build it. Then press **Refresh from GitHub** next to
your bot on the same page. The new version is live at once. The name stays, and the rating is unsettled until you rate the
bot again.

You can change the bot's description, picture and repository there at any time, without a new version.

### When the site can't find your bot

* **No release yet.** Open the **Actions** tab. If the last run is red, open it to see what failed. If there are no runs, press
  the button there that turns Actions on. A release only comes from your main branch.
* **It gets an old version.** A build that fails makes no release, so the one before stays the latest. The **Actions** tab again.
* **Your copy is older than this workflow.** Copy [`.github/workflows/check.yml`](.github/workflows/check.yml) from the kit
  into it.

## A private repository

Every bot on the site has a GitHub repository that you can push to, and yours can be private. On the
[Make a bot](https://games.gilalab.dev/bots/make/) page, connect GitHub and add the site's app to that repository. It can read
the repositories you pick and no others, and it can't change anything. The site then fetches your bot from the latest release, as
it does from a public repository.

**The site's admins can see the code of a bot you submit, also in a private repository.** If you want to publish a bot without
that, [contact us](https://games.gilalab.dev/feedback/) directly.

Also good to know:

* Only you and the site's admins can see the address of a private repository. If a public one turns private, the site takes its
  link away.
* The site sends the compiled file to the browser of anyone who plays your bot. They could copy it and run it elsewhere.
* To take the access away, press **Disconnect** on that page, and remove the app in your GitHub settings under **Applications**.
  Your bot stays on the site, but gets no new versions from there.
* A fork of a public repository is always public. Use **Use this template** to make your copy, not **Fork**.

## What's in here

| Folder | What it is |
|---|---|
| `bot/` | Your bot. The only folder you need to change |
| `oathbound/` | The rules |
| `gila-bot/` | What turns a bot into a file for the site |
| `tools/` | `cargo arena` and `cargo check-bot` |

On every push, [a workflow](.github/workflows/check.yml) tests your bot and builds the file. On your main branch it also makes
a release, named after the commit it was built from.

The kit is under the [MIT licence](LICENSE): do what you like with it.
