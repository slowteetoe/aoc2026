# Finding the giant X (Day 7, Part 2)

## The puzzle

We have a long list of directions describing where places are. Each place has a short code name and a position made of two numbers: how far across, and how far up or down.

The directions come in three kinds:

| Direction | What it means |
|---|---|
| `A is at 20,30` | We're told exactly where A is. |
| `B is +10,+4 from A` | Start at A, move 10 in the first direction and 4 in the second, and you're at B. |
| `M is between A and B` | M is exactly halfway between A and B. |

In Part 2, we learn that the treasure is buried under a "giant X". It turns out the list contains a place actually named `X`:

```
X is between TW and VJVF
```

So we need to know where `TW` and `VJVF` are.

## Why the obvious approach gets stuck

The natural method is to start with the places we're told exactly, then work out any place whose direction only depends on places we already know, and repeat.

That was enough for Part 1. It isn't enough here. Nothing in the list says directly where `VJVF` is. The list only mentions it while describing *other* places. After a while there is nothing new we can work out this way, even though many places are still unknown.

## The key idea: directions are clues

A direction doesn't only work forwards. It is a clue that links places together.

- "B is 10 across from A" also tells us that A is 10 back from B.
- "M is halfway between A and B" also means that if we know M and A, we can find B.

Sometimes even that isn't enough, and we have to **combine several clues at once**.

## A small example

This example is made up:

1. M is at 20,30.
2. M is halfway between A and B.
3. B is +10,+4 from A.

We know where M is, but neither clue 2 nor clue 3 can find A or B by itself.

Look at the first number only:

- Because M is halfway, **A + B = 40** (twice M).
- From clue 3, **B = A + 10**.

Now swap "B" in the first line for "A + 10":

- A + A + 10 = 40
- A + A = 30
- **A = 15**, which makes **B = 25**

Doing the same with the second number gives A = 28 and B = 32. So A is at `15,28` and B is at `25,32`.

We got rid of one unknown (B) so that only one was left (A).

## Doing it for the whole list

Our list has 791 directions mentioning 897 places, which is far too much to do by hand. A computer can follow the same method, called **Gaussian elimination**:

1. Write every direction as a clue.
2. Pick one place.
3. Choose one clue that mentions it.
4. Use that clue to remove the place from all the other clues.
5. Move on to the next place and repeat.

At the end, some clues mention only one place, so they simply say where it is.

Not every place can be found, because there aren't enough clues about some of them. That doesn't matter, as long as `X` can be found.

## One helpful shortcut hiding in the list

Two of the directions are:

```
TW is -38,+92 from WMJV
SB is -38,+92 from WMJV
```

Both take the same steps from the same starting point, so `TW` and `SB` must be the same spot. This is true even though we don't know where that starting point is. Other clues locate `SB`, which therefore locates `TW`.

## The answer

Solving the clues gives:

| Place | Position |
|---|---|
| `TW` | 14573, 16403 |
| `VJVF` | 14355, 16113 |

`X` is halfway between them:

- First number: (14573 + 14355) ÷ 2 = **14464**
- Second number: (16403 + 16113) ÷ 2 = **16258**

**The X is at `14464,16258`.**
