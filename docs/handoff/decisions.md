# What the owner decided and said

## snowfear-design-decisions

Thomas's decisions after playing the combined build (2026-12-23):

- Cars are attached from the start and opened by big projects. Cars that are not heated are too cold to stay in. No finding and coupling of cars.
- Few materials for now.
- Attachment comes from how you built the train, how you decorate it, and random things you find, such as pictures and memorabilia.
- The first anomaly is random and should surprise him, for replay value.
- Late game: copycats that behave like real people, and more dramatic anomalies.
- Creatures: harder to kill, more brutal, with blood, closer to Snowpiercer and snowpunk.
- If all players die, the whole playthrough starts over.
- The bell line is removed. Key list off the title page. Much less text, "more triple A". Prompts only when in range. Voice lines come later.
- He likes the art style. The survivor's face needed an overhaul.

**Why:** the loop did not feel motivating, creatures were no challenge, and anomalies were not introduced.
**How to apply:** these win over docs/design.md where they differ. Do not tell him the full list of anomalies, because he wants to be surprised.

## snowfear-progression-direction

After playing the "build your own train" loop (2026-12-23) Thomas felt no motivation: furniture alone is not rewarding, he wants progression like Ark (base, fabricator, more crafting), Minecraft, Terraria, Starbound.

- He prefers upgrading machines ("A"), and wants several playable versions to compare, each as one HTML file.
- He picked "One Boiler" to build first: you can build more than you can power.
- Going only forward between unknown stops "can also be nice".
- People moving in feels "a bit weird": he does not understand how they are still alive or whether they match the setting. Mutants posing as people is still a nice idea.
- He tests by hand himself and does not want long manual verification from me.
- After One Boiler (2026-12-24): shovelling coal by hand and time pressure outside are motivating, but he did not understand pressure. He wants more Ark: kills drop things, level ups, recipes, placing a blueprint and filling it by clicking with a big sound, workbench to guns to ammunition to attachments, combat with a second train alongside, and later, harder-hitting horror anomalies. The world stays brutal.
- He asked for three free prototypes (one Astra, two Opus) with little context, to compare with One Boiler 2.

**Why:** the loop needs a reason to keep playing before details are tuned.
**How to apply:** upgrades must change what the player can do outside, not raise a number. See [[snowfear-design-decisions]].

## snowfear-prototype-verdict

- Base he liked best: Opus 2 (`proto/wild-opus-a`): other train alongside as a boss fight with loot, upgrades, feeding the fire, horn as pressure. But it should come now and then, not all the time, and boarders knock too often.
- From Fable (`proto/wild-fable`): blueprint glows blue until finished, shooting, loot flying in. Missing there: fear of the cold.
- From Opus 3 (`proto/wild-opus-b`): chopping wood that gives more with each blow. Not good: everything of the inventory visible at once, all doors open at the start.
- From Boiler 2: route page, switching machines off to save coal, burning hotter to escape, risk of explosion. "Steam in 15 s" was not understood, and "Next: forge" leads him too much. He prefers a recipe page.
- Wanted everywhere: cold limits time outside and upgrades lengthen it, a pack that opens, several weapons with upgrades, fewer keys, building and shooting never on the same button, no walking by holding the mouse.
- Darkness only in a real tunnel the train visibly enters. Purpose of flares unclear to him. Anomalies come later.
- The painted survivors look very bad: they need to be pixelled in every direction, holding the weapon. He wants Astra to do that.

**Why:** these are his reactions after playing, and they decide what goes into `proto/merged`.
**How to apply:** see [[snowfear-progression-direction]] and [[snowfear-design-decisions]].

## snowfear-first-main-playtest

- Likes: level-ups, putting pieces in, the micro-interactions, the second train, corpses that stay, the look of people and creatures, that the train stops without coal.
- Controls: everything on E feels wrong. He wants shooting, hitting, searching on left click and building maybe on E. Earlier he disliked shooting by accident while building, so the pointer has to decide.
- People and creatures are too finely drawn for the world. Trim them to the world's pixel size and keep their character. Icons are mixed in quality.
- The intro was very bad. Crafting is confusing: the recipe page pins a gun, but making it needs the workbench's own page. He could not place a found chair and kept clicking.
- Building should be more rewarding, like the earlier prototype with rising sounds. Loot thrown onto the floor on coming home looks wrong.
- Shotgun and turret make fights too easy, the second train should punish more.
- Direction he leans to, not yet decided: cold instead of locked doors keeps you out of the later cars, creatures climb in when the train stays too long, a costly way to drive off at once, a slim chance without coal, later long places (mine, laboratory) with warm spots, shutting and listening at doors.

**Why:** first reaction of a person to the real version.
**How to apply:** see [[snowfear-current-versions]] and [[snowfear-prototype-verdict]].

**Decided the same evening:** yes to all four: cold as the lock of the cars, creatures climb in when the train stays too long, driving off at once for double coal without choosing the stop, burning own furniture and machines when the coal is gone. To be built after he has played the version with the new controls. Later the character himself should say that the furniture has to burn, so that players do not just give up. Plan: `/home/dev/.t3/worktrees/snowfear/play/next-round.md`.

## astra-makes-art-and-sound

Thomas wants the look of `assets/survivors/reference.png`, iterated by several agents side by side (Astra, Opus), with only the best result used. On 2026-12-24 he rejected every figure made so far: "always worse than the original".

He believes Astra can generate images and sound here. Checked on 2026-12-24: it cannot. The Codex skill `imagegen` is installed, but the `image_gen` tool is missing in its sessions, which run through his own proxy provider. No sound tool exists either, and the MCP server `executor` is not logged in. Only Thomas can change that.

**Why:** two rounds of briefs were wasted on tools that were not there.
**How to apply:** first ask Astra in a one-line task whether `image_gen` works. If yes, use it with the reference as input. Codex children cannot write git data or build here, so commit their files for them. See [[snowfear-prototype-verdict]].

