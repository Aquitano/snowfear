# The opening

About half a minute in the normal game world, the first time a run begins. It plays after the kit page and hands over to the player without a cut. ESC, SPACE, E, Enter or a click skips it. It never plays twice in one session, and never before "Begin two trips in". The beats are in `src/intro.rs`.

| Seconds | What happens |
| --- | --- |
| 0.0 | Outside, beside the engine. The camera drifts back along the train to the car he lives in. The land passes behind it. |
| 3.8 | A click, static and three notes. The report starts over the empty land. |
| 9.5 | The picture goes dark. |
| 10.0 | The same view without the roof. He shovels coal into the stove, with his back to the radio. |
| 14.8 | He says the next line of the report before the radio does. |
| 19.8 | He does it again, and is wrong. |
| 21.8 | He looks up, stands still, and turns round. |
| 23.2 | He walks to the frozen door. The radio is in the car behind it. |
| 29.4 | The player has control where he stands. The goal and the marker point at the route table. |

## Lines to record

The times count from the moment the kit page closes. A recording may run until the next line starts, but `him_01` and `radio_03` should stay apart, and so should `him_02` and `radio_04`.

| Id | Second | Speaker | Line | How |
| --- | --- | --- | --- | --- |
| `radio_01` | 5.2 | Radio | Weather post. Automatic report, nine o'clock. | A recorded official, years old. Even, slightly too friendly. |
| `radio_02` | 11.6 | Radio | Temperature: below the scale. | No weight on it. The machine sees no problem. |
| `him_01` | 14.8 | Him | The relief crew is expected shortly. | Under his breath while he works, in the voice of the announcer. |
| `radio_03` | 16.6 | Radio | The relief crew is expected shortly. | As he did it, or he did it as this. The same pauses. |
| `him_02` | 19.8 | Him | Mast light: out. | The same game, half a word already on the next shovel. |
| `radio_04` | 21.3 | Radio | Mast light: on. | Exactly like every other line. Do not lean on "on". |
| `him_03` | 26.1 | Him | Say that again. | Quiet, close to the door. He knows it will not. |
| `him_04` | 29.4 | Him | Weather post, light on. I'd like to see that. | To himself. Dry, a little pleased. Also heard after a skip. |

Record the radio lines clean. The door and the small speaker belong in the game.

## Why these lines

The red lamp on the mast at the Weather post is lit, and the player sees it from the car when the train arrives there. The post is a good first stop, because the pry bar is in one of its huts. The last line names the post but not as an order, so it stays true if the player goes somewhere else first.

The radio stands in the workshop from the start. Until the heating is mended, it can only be heard through the door.
