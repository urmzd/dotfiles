# Picture

## Look before you cut

- Keep contact sheets under 2300 pixels wide, or the picture you read is shrunk.
- To find a contact, view seven frames in a row, zoomed in.
- View the finished film the same way, with labels in film time.

## Framing

| Key | Meaning |
|---|---|
| `cam` | `[x, y, zoom]`, or keyframes `[[source frame, x, y, zoom], ...]`. Zoom 1 fills the frame |
| `push` | Slow move in, as zoom for each second. `0.03` is enough |
| `step` | `1` is real speed. `0.5` holds each real frame twice |
| `body` | `[hip x, hip y, torso]` in source pixels. With `lock` at the top of the file, bodies keep one place and one size over a row of cuts |
| `band` | `[x0, x1, y0, y1, top]` from 0 to 1. Shows two people who stand far apart, and runs out into the dark |

- Follow the action with keyframes tied to source frames, so a new time keeps the framing.
- For a vertical film, zoom until the two people fill the width.
- Watch the corners for logos, a scoreboard and faces of strangers.

## One look

Set the levels for each shot, not for each frame, or the picture pumps.

| `look` | Use |
|---|---|
| `ink` | Two tones. Makes phones, broadcasts and drawings match |
| `heat` | The one accent. It must mean one thing, for example "this hurts" |
| `colour` | Full colour. Keep it for the payoff |
| `raw` | Finished titles |

`warm` with `[[time, amount], ...]` lets heat grow inside a shot. To make a
light rise, lower its brightness first and colour it after. It then goes from
red to gold to white, as a real sunrise does.

## Hits

`hit` and `on` put one source frame on one film time. `hits` adds more contacts
in the same shot. `flash` is full on the contact and gone in 0.3 s. `punch` is a
5 percent jump in size. Do not shake the camera.

## Lettering

| Key | Meaning |
|---|---|
| `small` | A thin line that leads in: `[[word, time], ...]` |
| `big` | One or more heavy lines: `[[[word, time], ...], ...]` |
| `in` | `stamp` lands a little large. The default rises from its own baseline |
| `layer` | `behind` puts the words between a cut-out person and the background |
| `colour`, `y`, `tallest`, `bed` | Colour name, baseline (0.844), tallest letter (0.197), dark bed under the words |

- One small line, then one heavy word. Same left edge and same baseline each time.
- Give a word a negative time when it must already be there.
- The bottom sixth of a phone screen belongs to the app. Keep words above it.
- Letter the lines that carry the turn, not every line.

## Transitions

Take each one from what is already in the picture:

- **Travel through it.** Zoom into an eye, and come out in the next scene. Use `blur`.
- **Follow the drawn lines.** `open` cuts the last picture along lines you trace,
  and opens it onto the next shot. `lines` holds points from 0 to 1.
- **Match the body.** Same place, same size, new room. Use `body` and `lock`.
- **Match the state.** Head down to head down, then both rise.

A hard cut on the drum beats a weak effect. Use at most three special
transitions in two minutes.

## Cut a person out

```bash
swiftc -O "$em/vision.swift" -o vision        # macOS 14 or later
./vision people raw/people frames/walk/*.jpg
./vision body raw/body frames/walk/*.jpg
uv run "$em/masks.py" frames/walk -o masks/walk --people raw/people --body raw/body --look look.jpg
```

Then add `cut` to the shot: `{"masks": "masks/walk", "back": {"src": "sky", "look": "heat"}}`.
Light from the background wraps the edge by itself.

| Problem | Fix |
|---|---|
| A second person joins the cut-out | Keep only the largest person. Often the crop hides the other one |
| An arm or a glove is missing | Try `vision object`. If it is still missing, trace the line of the arm at a few frames, and run GrabCut inside a band around it |
| Pieces of rope or crowd stay | In that small area, keep only skin colour. Take the middle value of the legs over many frames, after you line up the body |
| Hair sticks to a bright screen | Limit the head with an oval from the face box |
| A caption cuts a hole | Carry the mask down past the caption |
| Drawn characters | `vision object`, then add a colour key |

Check every cut-out on bright orange, at full size, on several frames.

## Pictures that belong to somebody

Inpaint or crop a station logo only in a private film. Do not hide where a
picture came from. Do not change a real person's face, body or actions.

## Speed

Draw at 720 by 1280 for previews. A film of two minutes takes about half a
minute on ten cores. For a phone, make a second copy at 608 by 1080 and about
1500 kbit/s, which stays under 30 MB.

## Traps

- Files in a cloud folder may be empty placeholders. Open each one before a long run.
- Some phone clips carry a rotation flag. Read the size after rotation.
- Screen recordings can have black bars. Crop them before you measure levels.
- Write a new file, then rename it, in a folder that syncs.
