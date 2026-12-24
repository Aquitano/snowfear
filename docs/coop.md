# Two on the train

These notes give away how co-op works, like the playtest notes do for the rest. They say what the two players do for each other and why, so the rules can be argued with.

## The idea

Alone, the game asks whether you trust your own memory. With two it should ask whether you trust each other's. So the second player is more than extra hands. Every rule below is there because it makes someone say either "come here, I need you" or "are you sure that is yours?"

The players are Amber and Teal, after the bands around their arms. Who they are changes with every run: the game deals each of them one of nine survivors, never the same one twice, and nobody who was there in the run before. They share the train and everything stored in it. Warmth, frostbite, bag, belt and upgrades belong to each of them alone.

## Outside

Close together you lose a third less warmth. Far apart you search twice as much. Neither is always right, and choosing is what a trip is about.

At zero warmth you fall and your bag spills. You can still crawl, and if the door is near you might make it. Otherwise the other one has 35 seconds to come and pull you up, which costs them 12 of their own warmth. A fire can beside you stops that clock while it burns. After that you are lost and the train may leave. After the next tunnel you stand by the door with 40 warmth. Nobody opened it, and something else came along with you. If neither of you can get up any more, the run is over.

Strangers behave differently too. Alone, one grabs you and stumbles back. With two it holds on, and the cold runs into you until your partner hits it. A flare at your feet also makes it let go. If nobody does anything, it costs about what a grab costs alone, and you get a moment before the next one can take hold. There is one more of them at every stop from the second trip on.

If your belt is out of something and the other one stands next to you with some left, your key for it takes one from theirs. Dropping a sack next to somebody with room in the bag hands it over.

The first time you come to a stop there is a sledge with two ropes, later about every other time. It brings home as much as half a bag to a full one, and takes no room in yours. One person can move it, but no faster than somebody crawls, and by day that takes up to a third of their warmth. Two make good time and lose less than a tenth. Swinging at something means letting go of the rope first.

The train leaves when everybody who can still be waited for is back. The first one in can empty the bag, warm up and go out again, but not set the points for the next stop. The storm does not care who is inside: it comes 100 seconds after the first step into the snow, and while it blows, more strangers keep walking in.

## Aboard

A thing belongs to whoever built it or put it up. Only the owner knows the detail that gives a copy away, and the other one just reads "Only Teal knows what to look for". So nobody can clear the train alone with the look key. What both of you can still do is watch the car lurch, because a copy follows late whoever owns it. Destroy something real and its owner is the one who gets colder, which is worth an argument.

This is an answer to the test "two cars, one tunnel" in the [design notes](design.md). It asks whether people need each other's observations. Without ownership one player can walk over, press E and decide.

Nothing moves to a place within reach of a person while a tunnel passes. Two people in two cars leave it less room.

When it stops hiding, the lights come back and there are three of you. It looks like one of the two, down to the band around the arm. Its breath does not show, and the first hit takes the disguise off it. Hit your friend instead and they only stagger.

Time skips when both are at the bunk, and not before.

## Numbers

The train needs twice as much of everything, starts with twice as much coal, and most of what comes aboard takes twice as much. Furniture and upgrades cost what they cost alone but an upgrade fits one person, so somebody has to go without for a while. All of this follows the size of the crew, and with a crew of one every number is what it was.

## Two computers

Each player has their own window and sees what is around them, not what is around the other one. When the other one is out of your sight, their name stands at the edge of the screen on the way to them. What only one of you notices is said on that screen alone.

Everybody has their own pages. One of you can read the route table or the workbench while the other one goes on. The page closes when the other one falls or is grabbed, because then you are needed. The world only stands still when both of you pause.

Both computers run the whole game and tell each other nothing but the keys. A step of the game happens when both know what the other one does in it. So a rule that works alone works for two, and nobody has to write network code for it. There are four things to keep in mind when you add one:

- It has to run in the `Step` schedule and take its time from there, never from the frame.
- It reads `Controls`, never the keyboard, and draws its lots from `Run::rng`.
- It must not depend on the order in which a query gives its entities, because that is different on the two computers. Where it takes the first one that fits or draws a lot for each, sort them with `by_place` first.
- It must not depend on the player at this computer. `Own` is for the picture, the sound and the interface.

If the two worlds become different all the same, both notice within a second or two and stop. The test `two_computers_stay_in_the_same_world` looks for that with random keys, different frame rates and a slow line.

To try it on one computer, open the game twice. Without the internet it needs a relay of its own: `SNOWFEAR_RELAYS` names the address of a list of relays in the form tailcat uses, and only the host needs it.

A key counts a few steps after it was pressed, so that it has reached the other side by then. The game measures the way when you connect. It is 3 steps at least, which is a twentieth of a second.

## What to watch for

- Do they say whose thing it is out loud, or does each one check in silence?
- Does anyone pick up the sledge on the first trip without being told?
- Who goes back when one falls, and do they argue about it?
- Do they split up after the first time a stranger holds one of them?
- Do they notice that there are three, and how?
- Do they talk about where they are, now that they cannot see each other?
- Does a hit feel late?

## What is not in here

What the game has for one player only: the opening, the passenger, and the mouse in the world. The opening shows one man on his own. The passenger has rules for one player so far. The mouse walks and points at things on one computer, and the other one only hears about keys. Pages can be used with the mouse by both.

Playing from a browser. There tailcat only works through the relays, and its Rust version does not publish that part yet.

Coming back into a run. If one of you closes the window, the run is over for both.

More than two. The rules follow the size of the crew, but much of the code knows only "me" and "the other one", and there are two arm bands.
