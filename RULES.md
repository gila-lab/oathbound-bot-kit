# The rules of Oathbound

Six players, four good and two evil. The evil players know each other; the Oracle knows one of them.

* **Good wins** when three missions succeed and the Shadow then doesn't find the Oracle.
* **Evil wins** when three missions fail, when five teams in a row are rejected, or when the Shadow finds the Oracle.

Learn it on a real board at [games.gilalab.dev](https://games.gilalab.dev/oathbound/learn/).

## The roles

| Role | Side | Knows |
|---|---|---|
| Oracle | Good | Who the Mirage is, but not who the Shadow is |
| Sentinel | Good | Two players: one is the Oracle and the other the Mirage, but not which |
| Loyalist (two players) | Good | Nothing |
| Shadow | Evil | Who the Mirage is |
| Mirage | Evil | Who the Shadow is |

In `game.knowledge(me)`, `evil` is the player that the Oracle, the Shadow or the Mirage knows, and `pair` is the Sentinel's two players.

## A round

1. **Propose.** The leader picks a team for the mission. The five missions have teams of 2, 3, 4, 3 and 4 players. The leader may be on
   the team or not.
2. **Talk.** Everyone writes one message about the team, or passes. All the messages show together.
3. **Vote.** Everyone approves or rejects the team in secret, and then the votes show. The team goes if more players approve
   than reject. Three against three isn't enough.
4. **Mission.** If the team goes, each player on it plays one card face down. Good players can only play Success; evil players may play
   Fail. One Fail is enough for the mission to fail. The cards are shuffled, so only the number of Fails shows.

If the team is rejected, the next player clockwise (the next seat, and after seat 5 seat 0) is the leader and proposes a team for the
same mission. After five rejected teams in a row evil wins. After a mission the next player is the leader too, and the count of rejected
teams starts again.

## The end

The game ends as soon as three missions have failed: evil wins.

When three missions have succeeded, the two evil players each write one more message, at the same time. Then the Shadow picks one of
the four good players. If that is the Oracle, evil wins. If not, good wins.

All the good players win or lose together, and so do the evil ones.

## Numbers

Seats are 0 to 5. These are the numbers of the actions on the site, in `events` and `legal`:

| Number | Action |
|---|---|
| 0 to 63 | A team: 1 for seat 0, 2 for seat 1, 4 for seat 2, 8, 16 and 32, added up |
| 64, 65 | Approve, reject |
| 66, 67 | Success, Fail |
| 68 to 73 | The Shadow's guess: 68 + the seat |
| 74 | Say something. The words are in `said`, in the same order |

What players do at the same time is in `events` in this order: messages and votes from the leader on, clockwise, and the last
messages by seat. A mission's cards come with the Fails first, because nobody knows whose they are.
