# Pictures

## Pictures of people

Nine of the thirteen people are painted from `survivors/reference.png`, which was made with an AI image generator. The fisher, the diver, the nurse and the conductor are not in it: the same painter draws them, and only the pixels of their faces are set by hand (`figures/paint/by_hand`).

People come from `figures`: one sheet for each of them, pictures of what they hold, and `figures.json` with the hand points and the names of the files. `by_person` in it has the hands and weapons of one person and comes before those for everybody. `figures/paint` paints all of it. A run picks its person from the `people` that the notes name. One whose sheet is missing is left out, and one whose sheet cannot be read looks like the lineman. One pixel of a picture is one pixel of the world. The people are painted twice as large and halved by `small.py`, and the faces and marks are then set by hand from the drawings in `by_hand`.

A sheet has 19 columns (8 for the legs, 10 for the upper body, 1 lying dead), further ones if the notes give a `carry_walk` for the arms while walking, and 5 rows (down, down-right, right, up-right, up). The game mirrors the other three directions.

## Pictures of what people have earned

`figures/wears` has a sheet for each person with each cape and each thing for the head, laid over the cells of the people, and `wears.json` with the names of the frames. `figures/paint/wears.py` draws them, and `figures/paint/make_wears.py` puts them on everybody and cuts them where an arm or the head is in front. What hangs behind the legs has rows of its own. `cloth.png` is the same cape spread out flat, outside and inside, which the view through one's own eyes hangs on a body. What is on the head is modelled there in `src/art/bodies/hats.rs`. When you draw another person, run `make.py`, then `make_strangers.py double driver`, then `make_wears.py`, each with the name behind it where it takes one.

## Pictures of things

Everything on the pages, the cards, in the corner and in the quick slots comes from `icons`. `icons/paint.py` paints it: things are 24 by 24 pixels, weapons 48 by 24. They are shown at whole multiples only, so a place for one has to have its size.

## Pictures of what comes at you

This gives away what you will meet. `figures/strangers` has one sheet for each creature and `strangers.json` with its cell, the place of its feet, and the frames of everything it does. The game draws any frame the notes name, so a longer walk or another wind-up needs no change in the code. `double` and `driver` hold the sheets of the people in another state, laid out like the originals. `figures/paint/make_strangers.py` paints all of them.
