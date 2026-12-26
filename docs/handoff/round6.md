# Round 6: the night before the third evening with friends (2026-12-25, 23:40)

Thomas goes to bed and plays again tomorrow. In his words:

1. "you can try to merge in any pull request. We opened up pull requests. We also add quite a few stuff, so get that in and then also continue iterating."
2. "I want to be in this polished. It is nice, but also let me add more content. So try to think of ways to add more content, maybe different kinds of structures, new ones, optimize landscapes, maybe a bit more variety."
3. "maybe a few upgrades to the train that you can make it faster. Maybe that they can get in, that you can upgrade the shields, the windows. Maybe you can also make it wider that you can place more stuff in."
4. "especially work on improving the performance. I feel like oftentimes it was working very greatly, but it had certain parts where it had certain frame drops, like when upgrading and also when in the background something was going on. So in the background, not in the game background, but background of my PC, it was always hampering the performance. So we need to at least double the performance."
5. "also research and implement a good way that I can add an update mechanism for the game, that I can easily push updates to my friends' game versions"

## Where this night ends

One release, v0.4.0, in the morning: pull request 3, the performance, upgrades for the train, new places and more variety in the landscape. Each part is reviewed and tested on its own branch, and what is not ready stays there. After that no new content is begun.

## Parts

Everything is in `proto/merged` and `main`. The branches in the table are only there for the history.

| Part | Branch | State |
| --- | --- | --- |
| Pull request 3 (doors for every car, red edge when it gets cold, larger cursor, jumping over from every car) | merged | on main since 00:47 |
| Performance | feat/performance | a frame costs about half of what it did, see `performance.md` |
| Upgrades for the train | feat/train-upgrades | better wheels, bars and then plates for the windows, more shelves. `content.md` part 1 |
| Places and landscape | feat/places-landscape | Glasshouse, Camp 12 and Pit 4, three kinds of country, weather. `content.md` part 2 |
| The game updates itself | feat/self-update | built and switched off, see below and `../updates.md` |
| Balance for three and four | merged | damage for each is still half of what two take, left like that until he has played it |
| Two worlds that differ once in a while | feat/four-player-connection | was a mistake of the test, not of the game. Corrected |

## What waits for Thomas

- The update needs a public repository with only the finished files, because his friends cannot read the private one. That, the key and the token need his yes. The steps are in `../updates.md`. The first version that can update itself still has to be handed over by hand.
- A wider train was not built. It would touch every wall, every path and every light. More room comes from the shelves for now, and a fifth car is the better next step.
- Whether three and four people have it too easy.

## What nobody could test here

A real Windows PC, a real graphics card, a Mac, and how the upgrades sound.
